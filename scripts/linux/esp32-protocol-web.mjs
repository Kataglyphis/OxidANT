#!/usr/bin/env node
// esp32-protocol-web.mjs <pkg dir> <native report>: the native replay cases through the wasm module, every frame byte and decoded frame the same. See docs/testing.md#the-esp32-protocol-in-the-browser
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const [pkgDir, nativePath] = process.argv.slice(2);
if (!nativePath) {
  console.error('usage: esp32-protocol-web.mjs <pkg dir> <native report>');
  process.exit(2);
}

const wasm = await import(pathToFileURL(resolve(pkgDir, 'kataglyphis_esp32_proto_web.js')).href);
wasm.initSync({ module: readFileSync(resolve(pkgDir, 'kataglyphis_esp32_proto_web_bg.wasm')) });
const native = JSON.parse(readFileSync(nativePath, 'utf8'));
const failures = [];
const fail = (message) => failures.push(message);
const hex = (bytes) => Buffer.from(bytes).toString('hex');
const bytes = (text) => Uint8Array.from(Buffer.from(text, 'hex'));

for (const item of native.encode) {
  const got = hex(wasm.encode(item.sequence, item.message));
  if (got !== item.frame) fail(`encode ${item.message} #${item.sequence}: ${got}, native ${item.frame}`);
}

for (const [i, item] of native.decode.entries()) {
  const decoder = new wasm.Decoder();
  const got = [];
  try {
    for (const chunk of item.chunks) {
      decoder.push(bytes(chunk));
      for (let frame = decoder.nextFrame(); frame !== undefined; frame = decoder.nextFrame()) got.push(frame);
    }
  } finally {
    decoder.free();
  }
  if (got.length !== item.frames.length) fail(`decode stream ${i}: ${got.length} frame(s), native ${item.frames.length}`);
  const at = item.frames.findIndex((frame, n) => frame !== got[n]);
  if (at >= 0) fail(`decode stream ${i}, frame ${at}: ${got[at]}, native ${item.frames[at]}`);
}

for (const item of native.crc) {
  const got = wasm.crc16(bytes(item.bytes));
  if (got !== item.crc) fail(`crc16 ${item.bytes}: ${got}, native ${item.crc}`);
}

for (const item of native.refusals) {
  try {
    wasm.encode(0, item.message);
    fail(`encode ${item.message}: no refusal, native ${item.kind}`);
  } catch (error) {
    if (error.name !== item.kind) fail(`encode ${item.message}: ${error.name}, native ${item.kind}`);
  }
}

if (wasm.linkRules() !== native.link_rules) fail(`link rules ${wasm.linkRules()}, native ${native.link_rules}`);
const ended = wasm.disconnected('the port closed');
if (ended !== native.disconnected) fail(`disconnected ${ended}, native ${native.disconnected}`);
if (wasm.protocolVersion() !== 1) fail(`protocol version ${wasm.protocolVersion()}`);
const frames = native.decode.reduce((n, item) => n + item.frames.length, 0);
if (failures.length) {
  for (const message of failures) console.error(`FAIL ${message}`);
  process.exit(1);
}
console.log(`esp32 protocol in wasm: ${native.encode.length} frames, ${native.decode.length} split streams `
  + `(${frames} frames with their events), ${native.crc.length} CRCs, ${native.refusals.length} refusals and the link rules as native`);
