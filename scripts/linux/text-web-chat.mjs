// text-web-chat.mjs: the hub's ort-web-loader-check.js --chat module, kataglyphis_text_web's chat turn with llguidance, staged under the site's text-web/. See docs/testing.md#the-tokenizer-in-the-browser
import init, * as wasm from './site/text-web/kataglyphis_text_web.js';
import { chatGenerate, loadChat } from './site/text-web/text-web-agent.mjs';

export async function load({ base, gen, ort, session, spec }) {
  await init();
  const chat = await loadChat(wasm, base);
  return { generate: ({ messages, tools, options }) => chatGenerate({ gen, ort, session, spec, chat, messages, tools, options }) };
}
