# Language models

`crates/text` (`kataglyphis_text`) generates text through two backends that follow the family's
text contract,
[ANTfrastructure's `third_party/ANTfrastructure/docs/language-ai.md` § The text contract](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/language-ai.md#the-text-contract):
messages in, decoded text out as it is generated, a cancel from any thread, and speed figures.
The CLI and the flutter_rust_bridge surface use it; OmniAccelerANT's AI Playground calls the latter, and
[ObservANT's `/ask`](observant.md#questions-about-the-visits) calls it directly.

## The two backends

- **`genai::GenaiGenerator`** runs a GenAI model directory in process on the chain's
  ONNX Runtime GenAI, on Linux and Windows. It loads `libonnxruntime-genai.so` or
  `onnxruntime-genai.dll` at run time, so nothing links it. The library is looked for beside the
  executable, then beside the library this code runs from, then under `ONNX_GENAI_ROOT` (`bin`,
  then `lib`), then at the Linux image's `/usr/local/lib/onnxruntime-genai/lib`. The last place is the
  chain's `onnxruntime_genai` wheel. It counts in the same Python environment only. The second place
  serves a host such as Python: the interpreter's directory has no GenAI, but the package that
  loads OxidANT's code ships one beside its library (`genai::module_dir`, through the hub's
  `loaded_module.rs`). There is no bare-name fallback, which would take whatever copy the loader
  finds first.
  GenAI itself opens ORT by bare name, so before loading it the crate loads the verified chain ORT by
  path (`kataglyphis_core::ort_dylib::chain_ort_path`, the search `ort` uses); GenAI then takes that
  one. Without a chain ORT the load fails with `LibraryUnavailable`, never on a foreign copy.
  `migraphx` is AMD's plugin module, which GenAI appends by its registered name `MIGraphX` with `device_id` 0. The
  host registers `libmigraphx-ep.so` in the shared ORT environment first, through
  `genai::set_plugin_registrar(ort_plugin::register)`: the detector's path, HIP probe and registry, which takes a
  registration another library made. A missing module fails with `ProviderUnavailable` naming it; with no registrar
  and nothing registered, GenAI refuses the name. GenAI's KV cache stays on the CPU on this route.
- **`endpoint::Endpoint`** talks to an OpenAI-compatible server: `/v1/chat/completions` with a
  server-sent stream, and `/v1/embeddings`. `EndpointChoice` resolves it in the hub tools' order:
  a URL, `LLM_BASE_URL` or `OLLAMA_BASE_URL`, a backend named in
  [`backends.json`](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/linux/llm-stack/README.md#named-backends),
  then its `default` entry. The registry is the given path or `LLM_BACKENDS`. A backend's
  `api_key_env` names the variable that holds its key; its `request_extra` keys are sent first, so
  the caller's own win.

**The key never reaches a log, and a server cannot grow memory without bound.** `Endpoint`'s
`Debug` prints `api_key` as `Some("<redacted>")`; its implementation destructures the struct, so a
new field fails to compile until it is printed or redacted on purpose. The streamed reader
(`endpoint::read_stream_line`) reads at most `STREAM_LINE_LIMIT` (1 MiB) per line, its `\n` or
`\r\n` aside, and refuses a longer one with `TextError::StreamLineTooLong(limit)` instead of
buffering it. A chunk's JSON sits on one `data:` line, so the bound limits a single piece of text,
not the reply.

**Only the chain's GenAI loads.** As for ONNX Runtime, the loader reads the library and refuses
it unless it embeds the chain's build tree (`/opt/onnxruntime-genai/build/` on Linux,
`C:\temp\onnx-genai-src\build\` on Windows), which its bundled dependencies carry through
`__FILE__`. A pip, NuGet or downloaded copy fails with `LibraryUnavailable`.

## Generating

`TextBackend::generate(messages, options, cancel, on_text)` applies the model's own chat template,
then decodes at most `max_new_tokens` tokens. Temperature 0, the default, decodes greedily; the
endpoint then sends no `top_p` or `top_k`. Above 0 it sends each of the two only when the caller
moved it from its default (1.0 and 50), so a strict server is not handed a knob nobody set, and
OmniAccelerANT's web client sends the same body. `on_text` receives each piece on the generating thread.
In GenAI a token that ends inside a UTF-8 character yields no piece until the character completes.

The result holds the text, the token ids (GenAI only), the prompt and completion token counts,
the time to the first token and the decode rate after it. `finish_reason` is `Stop` at an end
token or the server's `stop`, `Length` when the budget ran out, and `Cancelled` after
`CancelToken::cancel`. A cancel ends the run after its current token. An endpoint's run ends within
20 ms even while the server is silent; its connection closes at the server's next line. Each run
clears the token as it starts. A stream that ends without a finish reason is an error, not an
answer. A server without usage reports leaves the completion count at the number of pieces.

**A caller without a callback pulls.** `GenaiGenerator::start(messages, options, cancel)` checks the
request and puts the prompt into a generator. Each `pull()` then decodes on the caller's thread up to
the answer's next text, and the last one carries the `GenerationResult` beside any text held back until
then. A cancel ends the generation at the next pull, before its next token, so a cancel sent after a
piece leaves exactly the tokens decoded so far. `generate` runs the same steps, so both give the same
tokens and text. A new `start` or `generate` drops a generation left unfinished. AccelerANTgine's
bridge (`crates/accel_bridge`) drives GenAI this way, since cxx cannot take a C++ callback.

**GenAI's own words stay apart.** Each failed GenAI call is logged at error level as
`ONNX Runtime GenAI: <step>: <message>`, and its words wait on the calling thread for
`genai::take_genai_failure()`. A refusal of OxidANT's own, such as a NUL byte in a stop string,
leaves them empty. For a GenAI failure the `TextError` text holds the kind's sentence and those words.

**A greedy GenAI turn continues the last generator.** Without sampling and without `json_schema`,
`GenaiGenerator` keeps its GenAI generator and every token it holds. The next prompt rewinds it to
the start the two share (`OgaGenerator_RewindTo`) and appends only the rest
(`OgaGenerator_AppendTokens`), so a chat turn no longer runs the whole conversation through the
model; its tokens are those of a fresh generator, which `a_continued_generator_gives_the_tokens_of_a_fresh_one`
asserts on the tiny model. The kept generator has room for the prompt, the budget and 1024 more
tokens, capped at `genai_config.json`'s `context_length`, and costs that much KV cache (about 45 KB
a token for SmolLM2-135M). A turn that does not fit, sampling, a schema, a prompt that shares nothing
or a GenAI without those symbols starts a fresh one.

**A thinking model's reasoning is not the answer.** It arrives in one of three ways, and
`answer::Answer` handles all of them for both backends:

| Where the thinking is | Who sends it so | What happens |
| --- | --- | --- |
| `delta.reasoning_content` | llama-server, vLLM | `parse_stream_line` yields `StreamEvent::Thinking`, never `Text` |
| `delta.reasoning` | Ollama | the same |
| `<think>...</think>` inside the text | a model in process, a server that does not split it | the block and its tags are cut out of the text |

`on_text` and `result.text` hold the answer only, and the white space a model writes directly
after `</think>` is dropped, so the answer starts with its first word. `result.thinking_chars`
counts the characters that were thinking, the tags the model wrote included; 0 means the reply had none. A
block that never closes
is thinking to its end, so a reply cut inside it has an empty `text` and a count above 0: the
caller can say that the budget went into thinking instead of showing nothing. Text that may begin
a tag (`<thi`) is held back from `on_text` until the next piece decides it, as for a stop string,
and is shown at the end of the reply when it was no tag. A thinking delta counts as a piece: the
first one ends the time to the first token, and without a usage report it is in the completion
count. Thinking still costs tokens and time. `GenerationOptions::enable_thinking` sets the chat
template's variable of that name (Qwen3's switch) for a local model and in the browser; unset, the
template's default holds. GenAI's C API takes no template arguments, so a model whose template reads
`enable_thinking` gets that template with `{%- set enable_thinking = ... %}` before it. The agent
loop sets it to `false` unless its host chose. An endpoint ignores it: whatever its server does, the
thinking is split off here. Only a backend's `request_extra` can switch it off, for example
`{"chat_template_kwargs": {"enable_thinking": false}}` on a Qwen server.

Some chat templates, such as QwQ's, open the block in the prompt. The reply then holds only its end.
GenAI and the browser's engine render the prompt themselves (`ReplyStream::to_prompt`). There such a reply starts inside
the block, and `on_text` gets nothing before `</think>`:

- Only the template's own tag counts. White space may follow it. Where a message holds a `<` or `>`, the prompt is
  rendered once more without them. No message can then supply the tag.
- Qwen3's template closes the block again with `enable_thinking` false. Such a reply is an answer.
- A reply held to a schema or to a forced call is an answer too: guidance allows only the JSON.
- A call written before `</think>` is thinking. It does not run.
- `thinking_chars` leaves out the opening tag, because the model did not write it. A tag that the model repeats
  at the start counts. `result.thinking` leaves it out.

**A `</think>` without its `<think>`** (owner, 2026-11-12) still comes from an endpoint, which does not show its prompt.
A local model writes one where its template adds no opening tag. DeepSeek-R1's adds none after a tool's answer.
Everything before that tag
is thinking, as OrchestrANT's `answers.py` reads it. `result.text` is the text after it. `on_text`
has shown the earlier text by then, since nothing could tell it was thinking, and a stop string in
it ends the reply; a caller that must not show thinking reads `result.text`.

Not handled: tags other than `<think>` pass through as text, and an answer that itself writes
`<think>` or `</think>` loses what follows or what came before.

`GenerationOptions` also carries three optional controls, on both backends:

| Option | GenAI | Endpoint |
| --- | --- | --- |
| `seed` | the `random_seed` search option; one seed, model and provider repeat their tokens | `seed` |
| `json_schema` | `OgaGeneratorParamsSetGuidance("json_schema", ...)`, which needs a GenAI built with llguidance | `response_format` with `type: json_schema` and `strict: true` |
| `stop` | the decode loop ends before the first stop string, which the text leaves out; `finish_reason` is `Stop` | `stop` |

`genai::configure` decides every search option and the guidance through the `SearchParams` trait,
so the unit tests record what GenAI would receive without loading it. Text that may begin a stop
string is held back from `on_text` until it is decided; a stop string is looked for in the answer,
not in the thinking. The Linux and the Windows chain both
build GenAI with llguidance; a GenAI built without it refuses a schema with
`TextError::JsonSchemaUnsupported` rather than answering unconstrained.

Each failure has its own `TextError`: the library, the model directory, the provider, the
tokenizer, the chat template, the encoding, invalid options (no messages, a zero budget, a NUL
byte, a seed above `i32::MAX`, an empty stop string, a `json_schema` that is not a JSON object),
generation, an unreachable endpoint, an endpoint too slow, an endpoint HTTP status with its body, a streamed
line over the 1 MiB bound, a `json_schema` this lane cannot hold, a model that cannot embed
(`EmbeddingsUnsupported`), and a prompt whose tokens and budget pass the model's context
(`ContextLengthExceeded`, kind `context_length_exceeded`). `GenaiGenerator` refuses the last before it
makes a generator, greedy or sampled, as AccelerANTgine's engine does.

To add an error kind:

1. `crates/text/src/lib.rs`: the `TextError` variant, its `kind()` word, its `Display` sentence, and the
   variant in the test `every_error_names_its_kind`.
2. `src/api/text.rs`: the `TextFailureKind` variant and its arm in `failure()`. Then regenerate the
   bindings ([testing.md](testing.md#the-bridge-bindings)).
3. `crates/observant/src/ask.rs`: an arm in `status_of`, or the kind answers 502.
4. OmniAccelerANT: its sentence in [`text_failure.dart`](https://github.com/Kataglyphis/OmniAccelerANT/blob/develop/lib/Pages/AiPlaygroundPage/text_failure.dart) and in
   [`app_en.arb`](https://github.com/Kataglyphis/OmniAccelerANT/blob/develop/lib/l10n/app_en.arb) and [`app_de.arb`](https://github.com/Kataglyphis/OmniAccelerANT/blob/develop/lib/l10n/app_de.arb). The app's build fails until the switch has it.
5. If the hub's fixture `cases` use the kind: its arm in the replay in `crates/text/tests/genai.rs`, and in
   `crates/accel_bridge/tests/text.rs`.
6. `crates/accel_bridge/src/text.rs`: its C ABI status in `status()`. The match lists every kind, so the
   bridge does not build until it has one.

An `Endpoint` waits 5 s for the connection (`connect_timeout`), 120 s for any one read, the response head
included (`read_timeout`), and 300 s for the whole request with its stream (`timeout`). Running past one is
`TextError::EndpointTimedOut` (kind `endpoint_timed_out`), so a caller tells a slow server from a refused port,
which stays `EndpointUnreachable`.

## Embedding

`GenaiGenerator::embed(texts)` and `Endpoint::embed(texts)` return one L2-normalised vector per
text, in order. An endpoint answers `/v1/embeddings`. GenAI has no embedding call: the generator
encodes each text without the chat template, appends its tokens, which runs the model over all of
them, reads the `hidden_states` output through `OgaGenerator_GetOutput` and takes its mean over the
tokens (`genai::pool_hidden_states`). No token is decoded, and the same generator still answers
`generate`.

The model must be a decoder exported with `--extra_options include_hidden_states=true`. Without that
output `embed` fails with `TextError::EmbeddingsUnsupported`, naming the option. **No released
model has it yet**, SmolLM2-135M-Instruct included, and GenAI 0.17's model builder does not export
BERT, so the hub's multilingual-e5-small and bge-m3 reach OxidANT through an endpoint only. Other
failures: no texts, a NUL byte and a text that encodes to no tokens are `InvalidOptions`, a text at
the model's `context_length` is `GenerationFailed`, and a `hidden_states` output that is not 32-bit
float (a `fp16` export) is `EmbeddingsUnsupported`.

## The CLI

```bash
kataglyphis_cli chat --model-dir <genai-model-dir> --prompt "What is the capital of France?"
kataglyphis_cli chat --backend ollama --model qwen3:4b --prompt "Hallo" --system "Answer in German."
kataglyphis_cli embed --base-url http://localhost:11434 --model nomic-embed-text "first" "second"
kataglyphis_cli embed --model-dir <genai-model-dir> "first" "second"
```

`chat` streams the answer to stdout, without a thinking model's reasoning, and prints the token
count, the time to the first token, the decode rate and the finish reason to stderr. A second line
there says why a reply has no words. `--seed N`, `--json-schema '<schema JSON>'` and a
repeatable `--stop TEXT` set the three options above, and a repeatable `--then TEXT` asks each text
as one more turn of the same conversation, which `perf-host.sh text-turns` times. `--provider cuda` or `dml` selects GenAI's execution
provider, on `embed --model-dir` too. `embed` prints one L2-normalised vector per text, one JSON array per line.

## The Flutter bridge

`src/api/text.rs` flattens the same calls for Dart:

| Function | What it does |
| --- | --- |
| `text_generate(source, messages, options, sink)` | Streams `TextEvent`s: `piece` with its text, then one `done` with the finish reason and the figures, or one `failed` |
| `text_cancel()` | Cancels the running generation, also one whose local model is still loading |
| `text_embed(source, texts)` | The vectors of the model directory or endpoint the source names |
| `text_local_available()` | Whether this build loads the chain's GenAI |
| `text_providers()` | The `provider` names whose device passes `inference_devices()`' probe (`directml` as `dml`), for a picker; the default card's only |
| `text_default_options()` | The contract's defaults |

`TextOptions` carries `seed`, `json_schema` and `stop` as above. `TextEvent.kind` and
`finish_reason` are enums (`TextEventKind`, `TextFinishReason`). Every failure of a turn ends the
stream with a `failed` event whose `TextFailure` holds a `TextFailureKind` (one variant per
`TextError::kind`, plus `no_answer` for a reply without words), the English message and, for
`endpoint_status`, the HTTP status; a schema on a lane without llguidance is
`json_schema_unsupported` with `json_schema is unsupported on this lane`. Dart switches over the
kind, so a new kind fails the app's build until it has a sentence. `text_embed` still returns a
plain `kind: text` error. A `piece` holds answer text only; `done` carries the thinking count
(`thinking_chars`). The generated Dart code mirrors these types, so a new field needs the bindings
regenerated.
`TextSource` names either a `model_dir` with a `provider` (`cpu`, `cuda`, `dml`, `migraphx`) or the endpoint
fields, plus an `api_key` for platforms without the key's variable. One generation runs at a time,
and the last local model stays loaded for the next turn. Android and macOS reach endpoints only;
the web build reaches language models from Dart, not through this bridge.

## Tool calls and the agent loop

`GenerationOptions.tools` offers functions (`ToolSpec`: name, description, JSON Schema parameters, and `acts`, the
family's consent flag that never leaves the process); `tool_choice` is `auto`, `none`, `required` or one function.
A reply that calls ends with `FinishReason::ToolCalls`, its calls in `GenerationResult.tool_calls`. The hub's
`third_party/ANTfrastructure/shared/contracts/openai-tool-calls.json` holds the cases, which `crates/text/tests/tool_calls.rs` replays.

- The endpoint sends `tools` and `tool_choice`, joins streamed call deltas by index and fails a call without a name.
- GenAI passes the tools to the chat template. A forced choice is held to one call's JSON by llguidance, compact,
  since the default white space lets a small model pad until its budget ends. Under `auto` it reads Qwen's
  `<tool_call>` blocks from the text and shows the reader nothing from the first tag on.

`kataglyphis_text::agent` is the loop the app, ObservANT and the browser share. The host advances an `Agent` state
machine with a model, a `ToolRegistry` and a `Clock`; natively `run_blocking` does it, and an async host takes
`Agent::next` and answers it ([The browser](#the-browser)). Read tools run at once, a tool
that acts waits for `AgentControl::approve` or `deny`, and `cancel` works from any thread. Budgets: steps, completion
tokens over the run, wall time. The last turn after a tool's answer offers no tools, so a model that keeps calling
has to answer; a forced `tool_choice` keeps them. A tool past its timeout is a failure the model reads. Events: `piece`, `tool_call`,
`approval_needed`, `tool_result`, `step`, `done` (`stop`, `length`, `budget`, `cancelled`) and `failed`; the run keeps
them as its trace. Each generation gets the time left as `GenerationOptions.max_millis`. GenAI, the endpoint and the
hub's `ort-web-generate.mjs` end there with `length`. Natively a timer also cancels a generation past it. Either way
the run ends with `budget`. `Agent::ran_out_of_time` says it was time.

A last reply without words fails the run as `no_answer`, with the sentence of `GenerationResult::no_answer`, when the
host names its budget setting in `AgentOptions::budget_knob`. The bridge and the browser name `max_new_tokens`. That
sentence gives a server's own finish reason, such as `content_filter`.
A call is no answer in the last turn of a run without tools, nor in a chat that offers none (`GenerationResult::no_words`).
ObservANT's `/ask` names none and words such a reply itself. A `budget` end stays one.

The bridge, `src/api/agent.rs`: `agent_run(source, messages, tools, options, sink)` streams `AgentEventItem`s;
`agent_approve`, `agent_deny` and `agent_cancel` answer it. Every run offers the read tools of `agent_read_tools()`,
which Rust answers (`src/agent_tools.rs`): `detection_history`, `webcam_status`, `image_detection_status` and
`esp32_status`. Each target lists all four. One without the data answers `{"available": false, "reason": ...}`.
The detection history lives in memory for one app run, up to 1 h.
Dart adds only its acts. It answers each with `agent_tool_result(call_id, ok, content_json)` once the user approved
it. `agent_clear_detection_history_tool()` is one: Dart runs `clear_detection_history()`. A host tool with a read
tool's name fails the run as `invalid_options`. `crates/text/tests/agent.rs` runs in wasm32 too (`wasm_test` in `text-web.sh`).
ObservANT's `/ask` runs the same loop over its own read tools ([observant.md](observant.md#questions-about-the-visits)).
Both registries read arguments with `tools::call_arguments` and `tools::whole_number`, whose errors the model reads.

## The browser

`kataglyphis_text_web` runs a turn and the agent loop in a web worker, over the hub's `ort-web-generate.mjs`
(TP-W6.7). `crates/text_web/js/text-web-agent.mjs` drives it:

```js
import init, * as wasm from './kataglyphis_text_web.js';
import { generate } from './ort-web-generate.mjs';
import { agentRun, chatGenerate, loadChat } from './text-web-agent.mjs';

await init();
const chat = await loadChat(wasm, modelBase);          // tokenizer.json, the chat template, genai_config.json
const loop = { gen: { generate }, ort, session, spec, chat };
const reply = await chatGenerate({ ...loop, messages, tools, options, onText, signal });
// reply: the loop's result plus text, tool_calls [{ id, name, arguments }], thinking and finish_reason, or a thrown
// TextGenerationError whose code is the contract's error name
const run = agentRun({ ...loop, wasm, messages, tools, options, readTool, onEvent });
run.approve(callId); run.deny(callId, reason); run.cancel(); run.toolResult(callId, ok, contentJson);
const last = await run.done;                           // the last reply, with its figures
// The same loop on an OpenAI-compatible endpoint: the hub's endpoint-generate.mjs, no model in the browser.
agentRun({ gen: endpointGen({ url, model, apiKey }), wasm, messages, tools, options, readTool, onEvent });
```

- `WebChat` builds llguidance as GenAI does. The token bytes come from `tokenizer.json`, the vocabulary size and the
  end token from `genai_config.json`. The model's tokenizer encodes a grammar's text. Its `constraint(schema)` is the
  hub's `guide`, and a schema it cannot compile is `generation_failed`. The browser has no `json_schema_unsupported`.
- A turn checks the request as every backend does (`check_request`). The template gets the tools, and a forced choice
  is held to one call's JSON (`forced_call_schema`). The reply streams through `ReplyStream`, as GenAI's does:
  thinking split off, also where the template opened the block, stop strings, then the calls. Stop strings stay in
  Rust, so the loop gets none.
- `agentRun` runs `kataglyphis_text::agent` through `Agent::next`, `generated` and `tool_done`. The loop and the
  tool round trips are async here. `onEvent` gets the native `AgentEventItem` fields, `kind` in snake case. The
  kinds: `piece`, `tool_call`, `approval_needed`, `tool_result`, `step`, `done` and `failed`. A `step` holds
  `step_index`, `steps_left`, `tokens_left` and `millis_left`.
- A `gen` of kind `endpoint` is the hub's `endpointGen`. It gets the turn as messages, not prompt ids.
  `WebAgent.advanceMessages` gives `messages`, `tools`, `tool_choice` and `options`. A call is
  `{id, name, arguments}`. `piece` takes the words as they come, and `replied` the reply. A refusal keeps its name,
  such as `endpoint_status`.
- An endpoint's words go through `ReplyStream` too, so a `<think>` block that its server leaves in them reaches neither
  the page nor the next turn. `endpointGen`'s `requestExtra` can ask the server not to think.
- `run.done` gives the last reply: `text`, `tool_calls`, `finish_reason`, `thinking`, `thinking_chars`,
  `prompt_tokens`, `completion_tokens`, `time_to_first_token_ms` and `decode_tokens_per_s`. It is `null` when the last
  generation failed.
- A run without `tools` is a plain chat turn, and its request names no tools. The run's budgets hold there too, so a host
  that allows a long answer raises `max_tokens` and `max_millis`.
- `options` holds the budgets `max_steps`, `max_tokens`, `max_millis` and `tool_timeout_millis`. Its `generation`
  holds the contract's options. Tools are OpenAI's with the family's `acts` flag.
- `readTool(call)` answers the read tools the worker knows, as a promise of JSON text. Every other call goes to the
  host. It answers with `toolResult`, an act only after `approve`, even before the loop asks. A call unanswered by its
  timeout is `<name> timed out after <ms> ms`.
- llguidance builds for wasm32 only, at GenAI's version (1.2.0). Its `wasm` feature reads the browser's clock through
  a web-time shim for `instant` (`third_party/instant`).

## Downloading a model

`kataglyphis_text::download` (Linux and Windows) fetches the archive rows of `resources/models/llm.lock`, which
is compiled in, into a directory the app names. The lock rules and the `.assetant-sha256` stamp are those of the
hub's `fetch-data-lock.py`, so either fetcher reuses a directory the other unpacked.

- The body is hashed while it is written to `.<file>.part`; a SHA-256 other than the lock's deletes it and fails as
  `HashMismatch` before anything is unpacked. A body shorter than its `Content-Length` is `Truncated`.
- `.tar.xz` (liblzma, built static), `.tar.gz` and `.tgz` unpack into a scratch directory beside the target, which
  one rename makes `<root>/<name>`. Only files and directories below `<name>/` are taken: `..`, an absolute path,
  another top directory or a link fails as `Archive`, and nothing stays.
- A directory whose stamp names the lock's hash and its file count is reused without a request.
- `https`, `http` and `file` URLs; 30 s to connect, 60 s per read.

`src/api/text_models.rs` is its bridge: `text_model_catalog()`, `text_model_installed(entry, root)`,
`text_model_size(entry)` (a HEAD request), `text_model_download(entry, root, sink)`, which streams `progress`
events per MiB and ends with `done` (the directory) or `failed` (`TextModelFailureKind`), and
`text_model_cancel()`. One download runs at a time. Other targets list no model and fail as `unsupported`.
`src/api/speech.rs` fetches the plain files of `speech.lock` with `ensure_files` and tells the same events. The model of
`meaning.lock` goes through the functions above; `knowledge_meaning_catalog()` lists it, `text_model_catalog()` does not.
A `-dml` model needs DirectML, so only Windows lists it. `scripts/linux/fetch-models.sh --llm` skips it too.
On Windows `Get-Models.ps1 -IncludeDirectML` fetches the 526 MB `-dml` archive. The Windows lane fetches it too, since
the text contract replays that export on the CPU.

## Tests

Only the contract suite loads a released model. The GenAI suites write
[the hub's tiny GenAI model](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/language-ai.md#the-test-model)
with its generator, `third_party/ANTfrastructure/linux/scripts/lib/tiny-genai-model.py`, and read
its `fixture.json` oracle. Greedy decoding of `abc` yields `defg`, and from the byte `0xBF` the
model runs to its end token. Its `--hidden-states` form has the output `embed` reads and the oracle's
vector. Where no GenAI loads they print `SKIP`; CI sets
`KATAGLYPHIS_REQUIRE_GENAI=1`, which turns that into a failure.

`crates/text/tests/contract.rs` replays ModelANT's `text-generation-v1` contract, compiled in from
`third_party/ModelANT/contracts/text-generation-v1.json` at the recorded gitlink, on
SmolLM2-135M-Instruct: greedy decoding of capital-of-france must yield exactly
`[504, 3575, 282, 4649, 314, 7042, 30, 2]` and contain `Paris`. No lane stages the file: the
test binary carries it. `resources/models/llm.lock` pins SmolLM2 with OrchestrANT's row, and
Qwen3-0.6B, the tool-calling baseline, as ModelANT's int4 CPU and DirectML archives;
`scripts/linux/fetch-models.sh --llm` runs the hub's `fetch-data-lock.py --lock
resources/models/llm.lock --extract` in the Linux test and coverage steps, and with
`KATAGLYPHIS_REQUIRE_MODEL=1` a missing model fails. The riscv64 lane runs this suite on scalar
MLAS, because ONNX Runtime's RVV path crashes on this model
([the riscv64 lane](ci.md#the-riscv64-lane)). Windows CI unpacks it into
`target\llm-models` and names that through `KATAGLYPHIS_LLM_MODELS`, because `Build-Windows.ps1`
bundles `resources\`. No installer carries the model. The endpoint suites run against a
local server that plays back one recorded answer and ends within 30 s on its own.

| Suite | What it covers |
| --- | --- |
| `crates/text/src/*.rs` | Option checks, the request body, stream lines and their 1 MiB bound, thinking deltas under both names, `<think>` blocks (whole, split over pieces, unclosed, beside a stop string, opened by the template), the redacted key, embeddings, endpoint resolution, the loader's search and its chain check |
| `crates/text/tests/genai.rs` | The tiny model: the oracle's tokens and text, the end token, a cancel from another thread, invalid requests, a repeated seed's identical ids, at least two different 24-token answers across seeds 1 to 4 at temperature 1, a schema answer that parses and validates on Linux and `JsonSchemaUnsupported` on Windows, a stop string ending with `Stop`, the oracle's embedding, several texts in order, generation after embedding, a model without the output, texts that cannot be embedded, templates that open a `<think>` block, `migraphx` with no module registered refused by GenAI |
| `crates/text/tests/contract.rs` | ModelANT's text-generation-v1 on SmolLM2-135M: exact ids and `must_contain`; Qwen3-0.6B answers with `enable_thinking` false and thinks without it |
| `crates/accel_bridge/tests/text.rs` | The tiny model through AccelerANTgine's bridge: pulls that give the oracle, a cancel between pulls after one token, every fixture case with the C ABI's status, a NUL byte in a stop string as OxidANT's own refusal, and a missing model directory with GenAI's words, their log record and the model loaded before kept |
| `crates/text/tests/endpoint.rs` | Streaming, cancel, both finish reasons, the three thinking dialects giving one answer, a reply cut inside its thinking, HTTP errors, an over-long stream line, an unreachable port, a connection that never opens, a server silent before its head, after it and after a piece, a stream that ends only at the cap, embeddings, `seed`, `stop` and `response_format` in the request body |
| `crates/cli/tests/text.rs` | `chat` and `embed` on both backends, a named backend, the missing-endpoint error, the `--seed`, `--json-schema` and `--stop` request body |
| `src/api/text.rs` | The bridge's mapping; `migraphx` without its module refused by name before GenAI |

Eight mutation recipes in `scripts/linux/tests/ort-license-mutations.json` run in the image
and need no GenAI model: dropping the seed or the guidance in `genai::configure`, switching
greedy decoding to sampling, dropping the endpoint's `seed` or `response_format`, and in embedding a
last-row vector, an unchecked hidden-states shape and a lost export hint. They do not
cover the FFI calls that apply `configure`'s choices or read `hidden_states`, which only the GenAI suites reach.
