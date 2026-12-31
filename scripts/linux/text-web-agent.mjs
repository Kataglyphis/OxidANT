#!/usr/bin/env node
// text-web-agent.mjs <pkg dir> <tiny model dir> <ort-web-generate.mjs>: the browser's chat turn and agent loop in node, kataglyphis_text_web's wasm with llguidance over the hub's generation loop and a fake decoder of the hub's tiny model. See docs/testing.md#the-tokenizer-in-the-browser
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const [pkgDir, tiny, generatorPath] = process.argv.slice(2);
if (!generatorPath) {
  console.error('usage: text-web-agent.mjs <pkg dir> <tiny model dir> <ort-web-generate.mjs>');
  process.exit(2);
}
const here = dirname(fileURLToPath(import.meta.url));
const wasm = await import(pathToFileURL(resolve(pkgDir, 'kataglyphis_text_web.js')).href);
wasm.initSync({ module: readFileSync(resolve(pkgDir, 'kataglyphis_text_web_bg.wasm')) });
const gen = await import(pathToFileURL(resolve(generatorPath)).href);
// The hub keeps its endpoint generate beside the decode loop, which it imports.
const { endpointGen } = await import(pathToFileURL(resolve(dirname(generatorPath), 'endpoint-generate.mjs')).href);
const thinkSplit = JSON.parse(readFileSync(resolve(dirname(generatorPath), '../../contracts/think-split.json'), 'utf8'));
const { loadChat, chatGenerate, agentRun } = await import(pathToFileURL(resolve(here, '../../crates/text_web/js/text-web-agent.mjs')).href);
const fixture = JSON.parse(readFileSync(resolve(tiny, 'fixture.json'), 'utf8'));
const spec = gen.decoderSpec(JSON.parse(readFileSync(resolve(tiny, 'genai_config.json'), 'utf8')));
const fromDisk = async (url) => {
  const file = resolve(tiny, url.slice('model/'.length));
  try { const body = readFileSync(file); return { ok: true, json: async () => JSON.parse(body), text: async () => body.toString('utf8'), arrayBuffer: async () => body }; }
  catch { return { ok: false }; }
};
const chat = await loadChat(wasm, 'model/', fromDisk);

// Only what the loop calls of ORT, and the tiny model's rule: each token's logits peak at its successor.
const Tensor = function Tensor(type, data, dims) { Object.assign(this, { type, data, dims }); };
const ort = { Tensor };
const vocab = 257;
const session = { inputNames: ['input_ids', 'attention_mask', 'past_key_values.0.key', 'past_key_values.0.value'],
  async run(f) {
    const ids = Array.from(f.input_ids.data, Number);
    const logits = new Float32Array(ids.length * vocab);
    ids.forEach((t, row) => { logits[row * vocab + Math.min(t + 1, spec.eos[0])] = 10; });
    const grow = (past) => new Tensor('float32', new Float32Array(0), [1, 1, past.dims[2] + ids.length, 4]);
    return { logits: new Tensor('float32', logits, [1, ids.length, vocab]), 'present.0.key': grow(f['past_key_values.0.key']), 'present.0.value': grow(f['past_key_values.0.value']) };
  } };
const loop = { gen, ort, session, spec, chat };
const user = [{ role: 'user', content: fixture.prompt }];
const pick = fixture.tool_cases[0].tools[0];
const act = { type: 'function', acts: true, function: { name: 'act', description: 'Changes something.', parameters: { type: 'object', properties: {}, additionalProperties: false } } };

const run = (tools, options, extra = {}) => {
  const events = [];
  const handle = agentRun({ ...loop, wasm, messages: user, tools, options, onEvent: (e) => { events.push(e); if (extra.onEvent) extra.onEvent(e, handle); }, readTool: extra.readTool });
  return { events, handle, kinds: () => events.map((e) => e.kind) };
};
// A run on a server that answers each request with the next of `replies`, one line every 50 ms of the run's own clock.
const served = async (replies, { messages = user, tools = [], options = {} } = {}) => {
  let clock = 0;
  const now = () => clock;
  const [bodies, events] = [[], []];
  const fetch = async (url, init) => {
    const { deltas, finish, usage } = replies[bodies.push(JSON.parse(init.body)) - 1];
    const chunks = [...deltas.map((delta) => ({ choices: [{ delta }] })), { choices: [{ delta: {}, finish_reason: finish }], usage }];
    const lines = [...chunks.map((c) => JSON.stringify(c)), '[DONE]'].map((data) => new TextEncoder().encode(`data: ${data}\n\n`));
    // Without a high water mark the stream would send a line, and move the clock, before it is read.
    const body = new ReadableStream({ pull(c) { clock += 50; c.enqueue(lines.shift()); if (!lines.length) c.close(); } }, { highWaterMark: 0 });
    return { ok: true, status: 200, body };
  };
  const reply = await agentRun({ gen: endpointGen({ url: 'http://server.test', model: 'm' }, { fetch, now }), wasm, messages, tools, options, now,
    readTool: () => '{"n":7}', onEvent: (e) => events.push(e) }).done;
  return { bodies, events, reply, shown: events.filter((e) => e.kind === 'piece').map((e) => e.text).join('') };
};
const forced = (steps, extra = {}) => ({ max_steps: steps, ...extra, generation: { max_new_tokens: 48, tool_choice: 'required', ...(extra.generation || {}) } });

const cases = {
  async turns() {
    const refused = async (code, messages, options, tools) => assert.rejects(chatGenerate({ ...loop, messages, tools, options }), (e) => e.code === code, `${JSON.stringify(options)} is ${code}`);
    const schema = await chatGenerate({ ...loop, messages: user, options: { max_new_tokens: 8, json_schema: '{"enum":[7]}' } });
    assert.deepEqual([schema.text, schema.finish_reason, schema.ids], ['7', 'stop', [55, 256]], 'llguidance holds the answer to its one legal value');
    for (const c of fixture.tool_cases.filter((t) => !t.expect.error)) {
      const shown = [];
      const r = await chatGenerate({ ...loop, messages: c.messages, tools: c.tools, options: c.options, onText: (t) => shown.push(t) });
      assert.deepEqual([r.text, r.tool_calls.map((t) => [t.name, JSON.parse(t.arguments)]), r.finish_reason],
        [c.expect.text, c.expect.tool_calls.map((t) => [t.name, t.arguments]), c.expect.finish], c.name);
      assert.equal(shown.join(''), c.expect.text, `${c.name}: only the answer streams`);
    }
    await refused('invalid_options', fixture.tool_cases[3].messages, fixture.tool_cases[3].options, fixture.tool_cases[3].tools);
    await refused('generation_failed', user, { max_new_tokens: 1, json_schema: fixture.cases.find((c) => c.expect.error === 'generation_failed').options.json_schema });
    await refused('invalid_options', [{ role: 'robot', content: 'abc' }], { max_new_tokens: 1 });
    await refused('invalid_options', user, { max_new_tokens: 1, temperature: NaN });
    const cut = await chatGenerate({ ...loop, messages: user, options: { max_new_tokens: 8, stop: ['f'] } });
    assert.deepEqual([cut.text, cut.finish_reason, cut.ids], ['de', 'stop', [100, 101, 102]], 'a stop string ends the answer before it, and the loop there');
    // The tiny model's tokens are bytes, so a loop that gives these ids has thought aloud.
    const aloud = { generate: async ({ onToken }) => { Buffer.from('<think>hm</think>ok').forEach((id) => onToken(id)); return { finish_reason: 'stop' }; } };
    const thought = await chatGenerate({ ...loop, gen: aloud, messages: user, options: { max_new_tokens: 32 } });
    assert.deepEqual([thought.text, thought.thinking, thought.thinking_chars], ['ok', 'hm', 17], 'the reasoning comes beside the answer');
  },
  async opened() {
    // A template that opens the block in the prompt: neither a turn nor the agent shows the thinking on the way.
    const disk = (name) => readFileSync(resolve(tiny, name));
    const template = "{% for m in messages %}{{ m['content'] }}{% endfor %}{% if add_generation_prompt %}<think>\n{% endif %}";
    const opening = new wasm.WebChat(disk('tokenizer.json'), template, disk('genai_config.json').toString('utf8'));
    const closes = { generate: async ({ onToken }) => { Buffer.from('hm</think>\n\nok').forEach((id) => onToken(id)); return { finish_reason: 'stop' }; } };
    const shown = [];
    const turn = await chatGenerate({ ...loop, gen: closes, chat: opening, messages: user, onText: (t) => shown.push(t) });
    assert.deepEqual([shown.join(''), turn.text, turn.thinking, turn.thinking_chars], ['ok', 'ok', 'hm', 10]);
    const events = [];
    const reply = await agentRun({ ...loop, gen: closes, chat: opening, wasm, messages: user, onEvent: (e) => events.push(e) }).done;
    assert.deepEqual([events.filter((e) => e.kind === 'piece').map((e) => e.text).join(''), reply.text], ['ok', 'ok']);
  },
  async read() {
    const r = run([pick], forced(1), { readTool: (call) => (call.name === 'pick' ? Promise.resolve('{"n":7}') : undefined) });
    await r.handle.done;
    assert.deepEqual(r.kinds(), ['step', 'tool_call', 'tool_result', 'done']);
    const [step, call, result, done] = r.events;
    assert.deepEqual([step.step_index, step.steps_left, step.tokens_left > 0, step.millis_left > 0], [0, 1, true, true]);
    assert.deepEqual([call.name, JSON.parse(call.arguments_json), call.needs_approval], ['pick', { n: 7 }, false], 'a read tool needs no approval');
    assert.deepEqual([result.call_id, result.ok, result.content_json], [call.call_id, true, '{"n":7}']);
    assert.equal(done.finish, 'budget');
  },
  async approve() {
    // Under a forced choice the tiny model's tie-break picks "act" first; the first ask is approved and answered at once, before the loop asks, the second denied.
    const answers = [];
    const r = run([pick, act], forced(2), { onEvent: (e, h) => {
      if (e.kind === 'approval_needed') { answers.push(e.call_id); if (answers.length === 1) { h.approve(e.call_id); h.toolResult(e.call_id, true, '{"done":true}'); } else h.deny(e.call_id, 'not now'); }
    } });
    await r.handle.done;
    assert.deepEqual(r.kinds(), ['step', 'tool_call', 'approval_needed', 'tool_result', 'step', 'tool_call', 'approval_needed', 'tool_result', 'done']);
    const results = r.events.filter((e) => e.kind === 'tool_result');
    assert.deepEqual([results[0].ok, results[0].content_json], [true, '{"done":true}'], 'the host ran the approved act');
    assert.deepEqual([results[1].ok, results[1].error], [false, 'denied by the user: not now']);
    assert.ok(r.events.filter((e) => e.kind === 'tool_call').every((e) => e.name === 'act' && e.needs_approval));
  },
  async cancel() {
    const r = run([pick, act], forced(3), { onEvent: (e, h) => { if (e.kind === 'approval_needed') h.cancel(); } });
    await r.handle.done;
    assert.deepEqual(r.kinds(), ['step', 'tool_call', 'approval_needed', 'done']);
    assert.equal(r.events.at(-1).finish, 'cancelled');
  },
  async timeout() {
    const r = run([pick, act], forced(1, { tool_timeout_millis: 30 }), { onEvent: (e, h) => { if (e.kind === 'approval_needed') h.approve(e.call_id); } });
    await r.handle.done;
    const result = r.events.find((e) => e.kind === 'tool_result');
    assert.deepEqual([result.ok, result.error], [false, 'act timed out after 30 ms'], 'a host that never answers is a failure the model reads');
  },
  async words() {
    const r = run([pick], { max_steps: 2, generation: { max_new_tokens: 4 } });
    const reply = await r.handle.done;
    assert.deepEqual([reply.text, reply.finish_reason, reply.prompt_tokens, reply.completion_tokens], [fixture.continuation, 'length', 3, 4]);
    assert.deepEqual(r.kinds(), ['step', 'piece', 'piece', 'piece', 'piece', 'done']);
    assert.equal(r.events.filter((e) => e.kind === 'piece').map((e) => e.text).join(''), fixture.continuation);
    assert.equal(r.events.at(-1).finish, 'length');
  },
  async endpoint() {
    // A server that calls pick, then act, then answers; each act is approved and the host answers it.
    const replies = [
      { message: { content: null, tool_calls: [{ id: 'c1', type: 'function', function: { name: 'pick', arguments: '{"n":7}' } }] }, finish_reason: 'tool_calls' },
      { message: { content: '', tool_calls: [{ id: 'c2', type: 'function', function: { name: 'act', arguments: '{}' } }] }, finish_reason: 'tool_calls' },
      { message: { content: 'Seven.', reasoning_content: 'hm' }, finish_reason: 'stop' },
    ];
    const bodies = [];
    const fetch = async (url, init) => {
      bodies.push([url, JSON.parse(init.body)]);
      const choice = replies[bodies.length - 1];
      return { ok: true, status: 200, text: async () => JSON.stringify({ choices: [choice], usage: { prompt_tokens: 20, completion_tokens: 4 } }) };
    };
    const remote = endpointGen({ url: 'http://server.test/', model: 'm' }, { fetch, stream: false });
    const events = [];
    const handle = agentRun({ gen: remote, wasm, messages: user, tools: [pick, act], options: { max_steps: 4, generation: { max_new_tokens: 16 } },
      readTool: (call) => (call.name === 'pick' ? '{"n":7}' : undefined),
      onEvent: (e) => { events.push(e); if (e.kind === 'approval_needed') { handle.approve(e.call_id); handle.toolResult(e.call_id, true, '{"done":true}'); } } });
    await handle.done;
    assert.deepEqual(events.map((e) => e.kind), ['step', 'tool_call', 'tool_result', 'step', 'tool_call', 'approval_needed', 'tool_result', 'step', 'piece', 'done']);
    assert.deepEqual([events.at(-2).text, events.at(-1).finish], ['Seven.', 'stop']);
    assert.equal(bodies[0][0], 'http://server.test/v1/chat/completions');
    const [, first] = bodies[0];
    assert.deepEqual([first.model, first.max_tokens, first.tool_choice, first.tools.map((t) => [t.function.name, 'acts' in t])], ['m', 16, 'auto', [['pick', false], ['act', false]]]);
    const third = bodies[2][1].messages;
    assert.deepEqual(third.map((m) => m.role), ['user', 'assistant', 'tool', 'assistant', 'tool'], 'each call and its answer go back to the server');
    assert.deepEqual([third[1].tool_calls[0].function, third[2].tool_call_id, third[4].content], [{ name: 'pick', arguments: '{"n":7}' }, 'c1', '{"done":true}']);
    const down = [];
    const refused = endpointGen({ url: 'http://server.test', model: 'm' }, { fetch: async () => ({ ok: false, status: 503, text: async () => 'busy' }) });
    await agentRun({ gen: refused, wasm, messages: user, tools: [], onEvent: (e) => down.push(e) }).done;
    assert.deepEqual(down.map((e) => [e.kind, e.failure_kind]), [['step', undefined], ['failed', 'endpoint_status']]);
  },
  async chat() {
    // A chat page's turn: no tools asked for, the words as they come, then the figures under the answer.
    const messages = [...user, { role: 'assistant', content: 'Hi.' }, { role: 'user', content: 'And now?' }];
    const r = await served([{ deltas: [{ reasoning_content: 'hm' }, { content: 'Hello' }, { content: ' there' }], finish: 'length', usage: { prompt_tokens: 12, completion_tokens: 5 } }],
      { messages, options: { max_steps: 1, generation: { max_new_tokens: 5 } } });
    assert.deepEqual(r.bodies[0].messages, messages, 'a server gets the messages alone; a strict one refuses a null tool_calls');
    assert.deepEqual(r.events.map((e) => e.kind), ['step', 'piece', 'piece', 'done']);
    assert.deepEqual(['tools' in r.bodies[0], 'tool_choice' in r.bodies[0], r.events.at(-1).finish], [false, false, 'length']);
    assert.deepEqual(r.reply, { text: 'Hello there', tool_calls: [], finish_reason: 'length', thinking: 'hm', thinking_chars: 2,
      prompt_tokens: 12, completion_tokens: 5, time_to_first_token_ms: 50, decode_tokens_per_s: 20 });
    // A call that nobody offered is no answer, but words beside it are.
    const call = { tool_calls: [{ index: 0, id: 'c1', function: { name: 'pick', arguments: '{"n":7}' } }] };
    const asks = (deltas) => served([{ deltas, finish: 'tool_calls', usage: { prompt_tokens: 9, completion_tokens: 5 } }], { options: { max_steps: 1 } });
    const called = (await asks([{ reasoning_content: 'hm' }, call])).events.at(-1);
    assert.deepEqual([called.failure_kind, called.message], ['no_answer', 'the model gave no answer (finish_reason tool_calls): '
      + 'it only thought (2 characters of thinking, 5 tokens); switch thinking off']);
    const both = await asks([{ content: 'Seven.' }, call]);
    assert.deepEqual([both.shown, both.events.at(-1).kind], ['Seven.', 'done']);
  },
  async think_split() {
    // The hub's contract through an endpoint: the page gets `shown`, the reply and the next turn hold `answer`.
    assert.ok(thinkSplit.cases.length >= 11, `the file shrank: ${thinkSplit.cases.length}`);
    const call = { tool_calls: [{ index: 0, id: 'c1', function: { name: 'pick', arguments: '{"n":7}' } }] };
    for (const { name, pieces, expect } of thinkSplit.cases) {
      const deltas = pieces.map((content) => ({ content }));
      const alone = await served([{ deltas, finish: 'stop' }]);
      assert.deepEqual([alone.shown, alone.reply.text, alone.reply.thinking_chars], [expect.shown, expect.answer, expect.thinking], name);
      const asked = await served([{ deltas: [...deltas, call], finish: 'tool_calls' }, { deltas: [{ content: 'ok' }], finish: 'stop' }], { tools: [pick] });
      assert.deepEqual([asked.bodies[1].messages[1].content ?? '', asked.shown], [expect.answer, `${expect.shown}ok`], `${name}: the next turn`);
    }
  },
  async only_thought() {
    // The native client's sentences (GenerationResult::no_answer), whichever way the server sends its thinking.
    const ends = async (finish, deltas) => {
      const r = await served([{ deltas, finish, usage: { prompt_tokens: 9, completion_tokens: 5 } }]);
      assert.deepEqual([r.shown, r.events.at(-1).kind, r.events.at(-1).failure_kind], ['', 'failed', 'no_answer']);
      return r.events.at(-1).message;
    };
    assert.equal(await ends('stop', [{ content: '<think>hm' }, { content: '</think>\n' }]), 'the model gave no answer (finish_reason stop): '
      + 'it only thought (17 characters of thinking, 5 tokens); switch thinking off');
    assert.equal(await ends('length', [{ reasoning_content: 'hm' }]), 'the model gave no answer (finish_reason length): '
      + 'it spent its budget thinking (2 characters of thinking, 5 tokens); set a larger max_new_tokens or switch thinking off');
    assert.equal(await ends('stop', []), 'the model gave no answer (finish_reason stop)');
  },
  async failed() {
    const r = run([], { generation: { max_new_tokens: 4, json_schema: '[]' } });
    assert.equal(await r.handle.done, null, 'a refused generation leaves no reply');
    assert.deepEqual(r.kinds(), ['step', 'failed']);
    assert.equal(r.events[1].failure_kind, 'invalid_options');
  },
};
let failed = 0;
for (const [name, test] of Object.entries(cases)) {
  try { await test(); console.log(`ok ${name}`); } catch (error) { failed += 1; console.log(`FAIL ${name}: ${error.stack}`); }
}
process.exit(failed ? 1 : 0);
