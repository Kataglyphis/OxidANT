// text-web-agent.mjs: one chat turn and the agent loop in a browser worker, over kataglyphis_text_web's WebChat and WebAgent and the hub's ort-web-generate.mjs. See docs/text.md#the-browser

// The contract's sampling keys go to the loop as given, so a NaN that JSON would turn into null is still refused there.
const SAMPLING = ['max_new_tokens', 'temperature', 'top_p', 'top_k', 'seed'];

/** A model directory's chat parts from `base`: tokenizer.json, the chat template and genai_config.json. */
export async function loadChat(wasm, base, fetchImpl = fetch) {
  const bytes = new Uint8Array(await (await fetchImpl(`${base}tokenizer.json`)).arrayBuffer());
  // GenAI exports write chat_template.jinja; an older directory keeps the template in tokenizer_config.json.
  const jinja = await fetchImpl(`${base}chat_template.jinja`);
  const template = jinja.ok ? await jinja.text() : (await (await fetchImpl(`${base}tokenizer_config.json`)).json()).chat_template;
  const config = await (await fetchImpl(`${base}genai_config.json`)).text();
  return new wasm.WebChat(bytes, template, config);
}

function loopOptions(turnOptions, options) {
  const given = Object.fromEntries(SAMPLING.filter((k) => options[k] !== undefined).map((k) => [k, options[k]]));
  return { ...turnOptions, ...given };
}

/** One turn: OpenAI messages and tools and the contract's options through the template, llguidance and the loop.
 * The answer streams to `onText`; the result is the loop's, with `text`, `tool_calls` and the turn's `finish_reason`. */
export async function chatGenerate({ gen, ort, session, spec, chat, messages, tools = null, options = {}, onText = () => {}, signal = null, now }) {
  const turn = chat.begin(JSON.stringify(messages), tools ? JSON.stringify(tools) : undefined, JSON.stringify(options));
  const stop = new AbortController();
  const forward = () => stop.abort();
  if (signal) signal.addEventListener('abort', forward);
  try {
    const result = await gen.generate({ ort, session, spec, promptIds: Array.from(turn.promptIds), options: loopOptions(JSON.parse(turn.loopOptions()), options),
      guide: (schema) => chat.constraint(schema), signal: stop.signal, ...(now ? { now } : {}),
      onToken: (id) => { const text = turn.token(chat, id); if (text) onText(text); if (turn.stopped) stop.abort(); } });
    const reply = JSON.parse(turn.finish(result.finish_reason));
    if (reply.tail) onText(reply.tail);
    return { ...result, text: reply.text, tool_calls: reply.tool_calls, finish_reason: reply.finish_reason, thinking: reply.thinking, thinking_chars: reply.thinking_chars };
  } finally {
    if (signal) signal.removeEventListener('abort', forward);
    turn.free();
  }
}

const sleep = (ms) => new Promise((resolve) => { setTimeout(resolve, ms); });
// An approval is awaited in short waits, so the run's time budget ends a wait no one answers, as natively.
const POLL_MILLIS = 100;

/** The family's agent loop (kataglyphis_text::agent) in the worker. Events go to `onEvent` in the native bridge's
 * shape; `readTool(call)` answers the read tools it knows (a promise of JSON text) and leaves the rest to the host,
 * which answers with `toolResult` (an act only after `approve`). A `gen` of kind `endpoint` (the hub's
 * `endpoint-generate.mjs`) takes the turn's messages instead of token ids and needs no `ort`, `session`, `spec` or `chat`.
 * `done` resolves to the last reply as `chatGenerate` names its fields, or null when a generation failed or none ran. */
export function agentRun({ gen, ort, session, spec, chat, wasm, messages, tools = [], options = {}, readTool = () => undefined,
  onEvent = () => {}, now = () => performance.now() }) {
  const agent = new wasm.WebAgent(JSON.stringify(messages), JSON.stringify(tools), JSON.stringify(options));
  const remote = gen.kind === 'endpoint';
  const waiting = new Map();
  const early = new Map();
  // Answers wait for the next move: an event handler that answers runs inside the agent's own call.
  const decisions = [];
  let wake = () => {};
  let generation = null;
  const decide = (apply) => { decisions.push(apply); wake(); };
  const handle = {
    approve(callId) { decide(() => agent.approve(callId)); },
    deny(callId, reason) { decide(() => agent.deny(callId, reason ?? undefined)); },
    cancel() {
      decide(() => agent.cancel());
      if (generation) generation.abort();
      for (const answer of waiting.values()) answer({ ok: false, content: 'cancelled' });
    },
    // The host may answer an approved act before the loop asks for it.
    toolResult(callId, ok, contentJson) { const answer = waiting.get(callId); if (answer) answer({ ok, content: contentJson }); else early.set(callId, { ok, content: contentJson }); },
  };
  const step = async (move) => {
    if (move.kind === 'approval') {
      if (!decisions.length) await Promise.race([new Promise((resolve) => { wake = resolve; }), sleep(POLL_MILLIS)]);
    } else if (move.kind === 'generate' && remote) {
      generation = new AbortController();
      let result;
      try {
        result = await gen.generate({ messages: move.messages, tools: move.tools, tool_choice: move.tool_choice, options: move.options,
          signal: generation.signal, onText: (text) => agent.piece(text, now(), onEvent) });
      } catch (error) {
        result = { error: { code: (error && error.code) || 'generation_failed', message: String((error && error.message) || error), status: error && error.status } };
      }
      generation = null;
      agent.replied(JSON.stringify(result), now(), onEvent);
    } else if (move.kind === 'generate') {
      generation = new AbortController();
      let result;
      try {
        result = await gen.generate({ ort, session, spec, promptIds: move.prompt_ids, options: move.options, guide: (schema) => chat.constraint(schema),
          signal: generation.signal, onToken: (id) => { if (agent.token(chat, id, now(), onEvent)) generation.abort(); } });
      } catch (error) {
        result = { error: { code: (error && error.code) || 'generation_failed', message: String((error && error.message) || error) } };
      }
      generation = null;
      agent.generated(JSON.stringify(result), now(), onEvent);
    } else if (move.kind === 'tool') {
      const call = { call_id: move.call_id, name: move.name, arguments_json: move.arguments_json, acts: move.acts };
      const local = move.acts ? undefined : readTool(call);
      const answered = local !== undefined
        ? Promise.resolve(local).then((content) => ({ ok: true, content }), (error) => ({ ok: false, content: String((error && error.message) || error) }))
        : early.has(move.call_id) ? Promise.resolve(early.get(move.call_id)) : new Promise((resolve) => { waiting.set(move.call_id, resolve); });
      const late = sleep(move.timeout_millis).then(() => ({ ok: false, content: `${move.name} timed out after ${move.timeout_millis} ms` }));
      const outcome = await Promise.race([answered, late]);
      waiting.delete(move.call_id);
      early.delete(move.call_id);
      agent.toolResult(move.call_id, outcome.ok, outcome.content, now(), onEvent);
    } else if (move.kind === 'busy') {
      await sleep(POLL_MILLIS);
    }
  };
  const advance = () => {
    for (const apply of decisions.splice(0)) apply();
    return JSON.parse(remote ? agent.advanceMessages(now(), onEvent) : agent.advance(chat, now(), onEvent));
  };
  handle.done = (async () => {
    try {
      for (let move = advance(); move.kind !== 'finished'; move = advance()) await step(move);
      return JSON.parse(agent.lastReply());
    } finally {
      agent.free();
    }
  })();
  return handle;
}
