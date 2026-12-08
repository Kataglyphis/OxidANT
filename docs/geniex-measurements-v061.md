# GenieX v0.6.1 measurements

These measurements were taken on GenieX v0.6.1 (llama.cpp `0eadefe`) on 2026-09-05, on the
Snapdragon host. They moved here from the ANTfrastructure page
[GenieX on Snapdragon](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/geniex-local-ai-setup.md), by the owner's decision. The v0.5.0
measurements were removed from that page. Each row was re-measured on the host after the update, not read from a changelog.

<a id="tool-calls"></a>

## Tool calls: the lane parses `<tool_call>` (v0.6.1)

**Parses it.** `Qwen3.8-9B-Distill` on the CPU lane returns a populated `tool_calls` array with `finish_reason: "tool_calls"`, in 16 s.

<a id="max-tokens"></a>

## `max_tokens` is honoured (v0.6.1)

**Honours it exactly.** A request with `max_tokens` 50 returns 50 completion tokens, and one with 400 returns 400, both with `finish_reason: "length"`.

<a id="temperature"></a>

## `temperature: 0` still samples (v0.6.1)

Two identical requests with `temperature: 0` returned two different answers, so the parameter is not honoured on v0.6.1.
