#!/usr/bin/env node
// text-web-contract.mjs <pkg dir> <text-generation-v1.json> <models dir> <native report> <GenAI fixture dir>: the browser tokenizer's prompt ids and decode against native and GenAI. See docs/testing.md#the-tokenizer-in-the-browser
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const [pkgDir, contractPath, modelsDir, nativePath, genaiDir] = process.argv.slice(2);
if (!genaiDir) {
  console.error('usage: text-web-contract.mjs <pkg dir> <text-generation-v1.json> <models dir> <native report> <GenAI fixture dir>');
  process.exit(2);
}
const wasm = await import(pathToFileURL(resolve(pkgDir, 'kataglyphis_text_web.js')).href);
wasm.initSync({ module: readFileSync(resolve(pkgDir, 'kataglyphis_text_web_bg.wasm')) });
const contract = JSON.parse(readFileSync(contractPath, 'utf8'));
const native = JSON.parse(readFileSync(nativePath, 'utf8'));
const failures = [];
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

for (const skipped of native.skipped) console.log(`skipped ${skipped.name}: ${skipped.model} is not in this repository's llm.lock`);
for (const mine of native.cases) {
  const c = contract.cases.find((x) => x.name === mine.name && x.model === mine.model);
  const dir = resolve(modelsDir, mine.model);
  const tok = new wasm.ChatTokenizer(readFileSync(resolve(dir, 'tokenizer.json')), readFileSync(resolve(dir, 'chat_template.jinja'), 'utf8'));
  try {
    const ids = Array.from(tok.chatIds(JSON.stringify(c.messages), true));
    const text = tok.decode(Uint32Array.from(c.expected_ids), true);
    // GenAI is the reference the native engine runs; its fixture holds the ids its own template and tokenizer give.
    const genai = JSON.parse(readFileSync(resolve(genaiDir, `${mine.model}.json`), 'utf8')).prompt_ids;
    if (!same(ids, genai)) failures.push(`${c.name}: wasm ids ${JSON.stringify(ids)}, GenAI's ${JSON.stringify(genai)}`);
    if (!same(ids, mine.prompt_ids)) failures.push(`${c.name}: wasm ids differ from native`);
    if (text !== mine.decoded) failures.push(`${c.name}: wasm decode ${JSON.stringify(text)}, native ${JSON.stringify(mine.decoded)}`);
    if (!text.includes(c.must_contain)) failures.push(`${c.name}: ${JSON.stringify(text)} lacks ${JSON.stringify(c.must_contain)}`);
    console.log(`${c.name} on ${mine.model}: ${ids.length} prompt ids equal GenAI's and native; the expected ids decode to ${JSON.stringify(text)}`);
  } finally {
    tok.free();
  }
}
if (!native.cases.length) failures.push('no case ran: no model of the contract is present');
for (const f of failures) console.error(`FAIL ${f}`);
process.exit(failures.length ? 1 : 0);
