#!/usr/bin/env node
// webgpu-demo-browser.js <site dir> [--frames DIR] [--size WxH] [--mobile-only]: the staged web demo's modes, Colosseum, PWA, phones and offline reload in headless Chrome. See docs/testing.md#the-web-demo-in-a-browser
'use strict';

const fs = require('node:fs');
const path = require('node:path');

const hubScripts = path.join(process.env.ANTFRASTRUCTURE_DIR || path.join(__dirname, '../../third_party/ANTfrastructure'), 'linux/scripts');
const { findChrome, launch, serve, sleep } = require(path.join(hubScripts, 'check-docs-sidebars.js'));
const { install, WEBGPU_FLAGS } = require(path.join(hubScripts, 'webgpu-canvas-readback.js'));

// SwiftShader compiles the path-tracing kernel in about two minutes before its first sample.
const STEP_TIMEOUT_MS = 10 * 60 * 1000;
const READY_TIMEOUT_MS = 3 * 60 * 1000;
const FRAME_TIMEOUT_MS = 5 * 60 * 1000;
// One traced frame on SwiftShader can hold the page's main thread past the hub's default 30 s per DevTools call.
const CALL_TIMEOUT_MS = 3 * 60 * 1000;

// Clouds must change `minChanged` of deferred; a traced mode must draw its own shadow (`signature`), as it changes only 2.6-3.2 % of forward.
const STEPS = [
  { name: 'forward', mode: 'raster', path: 'forward', clouds: false, fxaa: true },
  { name: 'deferred', mode: 'raster', path: 'deferred', clouds: false, fxaa: true },
  { name: 'clouds', mode: 'raster', path: 'deferred', clouds: true, differsFrom: 'deferred', minChanged: 0.01 },
  // What no default draws: the computed sky, fog and temporal AA, which runs in FXAA's place.
  { name: 'effects', mode: 'raster', path: 'forward', clouds: false, effects: true, fxaa: false, differsFrom: 'forward', minChanged: 0.2 },
  { name: 'ray traced', mode: 'ray', path: 'forward', clouds: false, differsFrom: 'forward', signature: 'ray' },
  { name: 'path traced', mode: 'path', path: 'forward', clouds: false, differsFrom: 'forward', signature: 'path', samples: 2 },
];
const CAMERA = { yaw: 45, pitch: 5 };
// A scene has thousands of colours where a cleared target has one; a pixel changed when a channel moved by more than this.
const MIN_COLOURS = 256;
const MAX_DOMINANT = 0.9;
// The cascades keep 35 % of the sun at strength 0.65, the shadow ray none: the ray tracer's sun shadow is this much darker than forward.
const RAY_SHADOW_RATIO = 0.75;
// That shadow's share of the viewport and its mean brightest channel, lit by the ambient term: 0.32 % and 105 on SwiftShader.
const MIN_RAY_SHADOW = 0.0005;
const MIN_RAY_SHADOW_LIGHT = 48;
// In that shadow the path tracer gathers sky and the cube's red bounce: 165 bright, (r + b) / 2 - g 28 over the old black mask, forward 0.8.
const MIN_PATH_SHADOW_LIGHT = 80;
const MIN_PATH_SHADOW_TINT = 10;
// The demo's one warning when the sky folder is not served: a face that answered 404, or the service worker's 504 offline.
const SKYBOX_MISSING = /Keeping the procedural sky: \S*kloofendal_43d_clear_puresky\/\S+: HTTP (404|504)$/;
// The Colosseum row, after the five embedded scenes; its parse and upload on SwiftShader take minutes.
const COLOSSEUM_ROW = 5;
const COLOSSEUM_TIMEOUT_MS = 10 * 60 * 1000;
// The cube scene and the Colosseum share almost no pixel.
const COLOSSEUM_MIN_CHANGED = 0.2;
// A phone, as the item measured it: CSS pixels at three device pixels each, with touch.
const PHONES = [
  { name: 'phone-portrait', width: 390, height: 844, orientation: { type: 'portraitPrimary', angle: 0 } },
  { name: 'phone-landscape', width: 844, height: 390, orientation: { type: 'landscapePrimary', angle: 90 } },
];
const PHONE_DPR = 3;
// A phone opens the page on this scene by its link, then a file by the page's chooser: it has nothing to drop.
const LINKED_SCENE = 'cube_textured';
const OWN_FILE = path.join(__dirname, '../../crates/assets/tests/assets/cube_morph.gltf');
// The gestures in CSS pixels; the orbit turns 0.25 degrees per pixel, a pan moves the target about 0.0015 radii per pixel.
const SWIPE_PX = 60;
const MIN_SWIPE_YAW_DEG = 5;
const MIN_PAN_RADII = 0.02;
const MAX_PAN_RADIUS_CHANGE = 0.02;
const MAX_PINCH_RADIUS_RATIO = 0.9;
// A finger's target in CSS pixels, Apple's and the editor's TOUCH_TARGET; egui's points are CSS pixels at zoom 1.
const MIN_TARGET_PT = 44;

function fail(message, code = 2) {
  process.stderr.write(`webgpu-demo-browser: ${message}\n`);
  process.exit(code);
}

function parseArgs(argv) {
  const opts = { frames: '', size: '960x600', mobileOnly: false };
  const rest = [];
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === '--mobile-only') { opts.mobileOnly = true; continue; }
    const flag = { '--frames': 'frames', '--size': 'size' }[argv[i]];
    if (!flag) { rest.push(argv[i]); continue; }
    if (i + 1 >= argv.length) fail(`${argv[i]} needs a value`);
    opts[flag] = argv[++i];
  }
  const size = /^(\d+)x(\d+)$/.exec(opts.size);
  if (rest.length !== 1 || !size) fail('usage: webgpu-demo-browser.js <site dir> [--frames DIR] [--size WxH] [--mobile-only]');
  if (!fs.existsSync(path.join(rest[0], 'index.html')) || !fs.existsSync(path.join(rest[0], 'pkg'))) {
    fail(`${rest[0]} holds no index.html and pkg/: stage the demo first (scripts/linux/webgpu-demo-stage.sh)`);
  }
  return { dir: path.resolve(rest[0]), frames: opts.frames, width: Number(size[1]), height: Number(size[2]), mobileOnly: opts.mobileOnly };
}

// Every console error or warning, uncaught exception and browser log entry the page produced: none is expected, but offline the browser's update check of sw.js.
function problemOf(m, { offline = false } = {}) {
  const p = m.params || {};
  if (offline && m.method === 'Log.entryAdded' && p.entry.source === 'network' && /\/sw\.js(\?|$)/.test(p.entry.url || '')) return null;
  // The cube sky comes from BeschleunigerBallett, which only its docs build stages beside the page; the procedural sky stays.
  if (m.method === 'Runtime.consoleAPICalled' && p.type === 'warning' && SKYBOX_MISSING.test(p.args.map((a) => a.value ?? '').join(' '))) return null;
  if (m.method === 'Runtime.consoleAPICalled' && ['error', 'warning', 'assert'].includes(p.type)) {
    return `console.${p.type}: ${p.args.map((a) => a.value ?? a.description ?? a.type).join(' ')}`;
  }
  // Chrome asks every page for a favicon the demo does not ship.
  if (m.method === 'Log.entryAdded' && /\/favicon\.ico$/.test(p.entry.url || '')) return null;
  if (m.method === 'Log.entryAdded' && /\/kloofendal_43d_clear_puresky\//.test(p.entry.url || '')) return null;
  if (m.method === 'Log.entryAdded' && ['error', 'warning'].includes(p.entry.level)) return `${p.entry.source} ${p.entry.level}: ${p.entry.text}${p.entry.url ? ` (${p.entry.url})` : ''}`;
  if (m.method === 'Runtime.exceptionThrown') return `exception: ${p.exceptionDetails.exception?.description ?? p.exceptionDetails.text}`;
  return null;
}

async function evaluate(browser, expression) {
  const answer = await browser.send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }, CALL_TIMEOUT_MS);
  const { result, exceptionDetails } = answer.result || {};
  if (exceptionDetails) throw new Error(`${expression.slice(0, 60)}: ${exceptionDetails.exception?.description ?? exceptionDetails.text}`);
  return result && result.value;
}

// A page busy compiling a kernel answers no call for a while; a probe that got no answer is tried again.
async function waitFor(what, timeoutMs, probe) {
  const start = Date.now();
  let last;
  while (Date.now() - start < timeoutMs) {
    try {
      last = await probe();
    } catch (e) {
      if (!/got no answer/.test(e.message)) throw e;
      last = { busy: e.message };
    }
    if (last.done) return last;
    if (last.error) throw new Error(`${what}: ${last.error}`);
    await sleep(500);
  }
  throw new Error(`${what}: not within ${timeoutMs / 1000} s, last ${JSON.stringify(last)}`);
}

// Runs in the page: the read-back's 2D copy of the frame, measured inside the scene viewport, kept for later diffs, then removed.
function measure(name, viewport, against, keepPng) {
  const overlay = document.body.lastElementChild;
  if (!(overlay instanceof HTMLCanvasElement)) return { error: 'the read-back left no frame copy' };
  const { width: w, height: h } = overlay;
  const data = overlay.getContext('2d').getImageData(0, 0, w, h).data;
  const png = keepPng ? overlay.toDataURL('image/png') : '';
  overlay.remove();
  const frames = (window.__demoFrames = window.__demoFrames || {});
  frames[name] = { w, h, data };
  // Two percent in from each edge keeps the dock borders out.
  const [x0, y0, x1, y1] = viewport.map((f, i) => Math.round(f * (i % 2 ? h : w)));
  const [ix, iy] = [Math.ceil((x1 - x0) * 0.02), Math.ceil((y1 - y0) * 0.02)];
  const base = against && frames[against];
  const seen = new Map();
  let changed = 0;
  let pixels = 0;
  for (let y = y0 + iy; y < y1 - iy; y++) {
    for (let x = x0 + ix; x < x1 - ix; x++) {
      const i = (y * w + x) * 4;
      const key = (data[i] << 16) | (data[i + 1] << 8) | data[i + 2];
      seen.set(key, (seen.get(key) || 0) + 1);
      if (base && base.w === w && base.h === h && [0, 1, 2].some((c) => Math.abs(data[i + c] - base.data[i + c]) > 8)) changed++;
      pixels++;
    }
  }
  const dominant = Math.max(0, ...seen.values()) / Math.max(1, pixels);
  const sameSize = !base || (base.w === w && base.h === h);
  return { width: w, height: h, pixels, colours: seen.size, dominant, changed: base && sameSize ? changed / pixels : null, sameSize, png };
}

// Runs in the page over the kept frames: the ray tracer's sun shadow, and what the path tracer and forward draw in it.
function shadowSignature(viewport, ratio) {
  const frames = window.__demoFrames || {};
  const [ray, path, forward] = [frames['ray traced'], frames['path traced'], frames.forward];
  if (!ray || !forward || ray.w !== forward.w || ray.h !== forward.h) return { error: 'no ray-traced and forward frames of one size' };
  const { w, h } = ray;
  const [x0, y0, x1, y1] = viewport.map((f, i) => Math.round(f * (i % 2 ? h : w)));
  const [ix, iy] = [Math.ceil((x1 - x0) * 0.02), Math.ceil((y1 - y0) * 0.02)];
  const peak = (data, i) => Math.max(data[i], data[i + 1], data[i + 2]);
  let [pixels, shadow, rayLight, light, tint, forwardTint] = [0, 0, 0, 0, 0, 0];
  for (let y = y0 + iy; y < y1 - iy; y++) {
    for (let x = x0 + ix; x < x1 - ix; x++) {
      const i = (y * w + x) * 4;
      pixels++;
      if (!(peak(ray.data, i) < peak(forward.data, i) * ratio)) continue;
      shadow++;
      rayLight += peak(ray.data, i);
      const f = forward.data;
      forwardTint += (f[i] + f[i + 2]) / 2 - f[i + 1];
      if (!path || path.w !== w || path.h !== h) continue;
      const p = path.data;
      light += Math.max(p[i], p[i + 1], p[i + 2]);
      tint += (p[i] + p[i + 2]) / 2 - p[i + 1];
    }
  }
  const mean = (sum) => (shadow ? sum / shadow : 0);
  return { shadow: shadow / pixels, rayLight: mean(rayLight), pathLight: path ? mean(light) : null, pathTint: path ? mean(tint) : null, forwardTint: mean(forwardTint) };
}

// The next frame's read-back, polled: one traced frame on SwiftShader can outlast a single DevTools call.
async function readFrame(browser) {
  await evaluate(browser, 'window.__demoFrame = null; window.__webgpuReadback().then((f) => { window.__demoFrame = f; }); true');
  const { frame } = await waitFor('the read-back', FRAME_TIMEOUT_MS, async () => {
    const f = await evaluate(browser, 'window.__demoFrame');
    return f && f.error ? { error: f.error } : { done: Boolean(f), frame: f };
  });
  return frame;
}

async function demoState(browser) {
  return evaluate(browser, 'window.__demo.demo_view()');
}

// The step's frame once the demo draws what it asked: one frame to settle, the next measured.
async function runStep(browser, step, opts) {
  await evaluate(browser, `window.__demo.set_demo_view(${JSON.stringify(step.mode)}, ${JSON.stringify(step.path)}, ${step.clouds})`);
  await evaluate(browser, `window.__demo.set_demo_effects(${Boolean(step.effects)})`);
  const state = await waitFor(`${step.name} drawn`, STEP_TIMEOUT_MS, async () => {
    const s = await demoState(browser);
    if (s.trace === 'failed') return { error: `the tracer failed: ${s.detail}` };
    const done = s.drawn === step.mode && s.path === step.path && s.clouds === step.clouds && s.effects === Boolean(step.effects) && s.samples >= (step.samples || 0);
    return { ...s, done };
  });
  await readFrame(browser);
  await evaluate(browser, 'document.body.lastElementChild.remove()');
  const frame = await readFrame(browser);
  const after = await waitFor(`${step.name} state`, FRAME_TIMEOUT_MS, async () => ({ ...(await demoState(browser)), done: true }));
  const m = await evaluate(browser, `(${measure})(${JSON.stringify(step.name)}, ${JSON.stringify(state.viewport)}, ${JSON.stringify(step.differsFrom || null)}, ${Boolean(opts.frames)})`);
  if (m.error) throw new Error(`${step.name}: ${m.error}`);
  if (step.signature) {
    m.signature = await evaluate(browser, `(${shadowSignature})(${JSON.stringify(state.viewport)}, ${RAY_SHADOW_RATIO})`);
    if (m.signature.error) throw new Error(`${step.name}: ${m.signature.error}`);
  }
  if (opts.frames) fs.writeFileSync(path.join(opts.frames, `${step.name.replace(/ /g, '-')}.png`), Buffer.from(m.png.split(',')[1], 'base64'));
  return { step, frame, after, m };
}

// The verdicts on one step: empty when it passes.
function verdicts({ step, frame, after, m }) {
  const out = [];
  if (after.drawn !== step.mode) out.push(`drew ${after.drawn} after the read-back, asked ${step.mode} (${after.detail})`);
  if (m.colours < MIN_COLOURS) out.push(`${m.colours} colours in the scene viewport, fewer than ${MIN_COLOURS}: nothing drawn`);
  if (m.dominant > MAX_DOMINANT) out.push(`one colour covers ${(m.dominant * 100).toFixed(1)} % of the scene viewport: a cleared target`);
  if (step.differsFrom && !m.sameSize) out.push(`the canvas changed size since ${step.differsFrom}`);
  if (step.minChanged && m.changed !== null && m.changed < step.minChanged) {
    out.push(`${(m.changed * 100).toFixed(2)} % of pixels differ from ${step.differsFrom}, under ${step.minChanged * 100} %: the ${step.name} pass drew nothing of its own`);
  }
  if (step.fxaa !== undefined && after.fxaa !== step.fxaa) out.push(`FXAA ${after.fxaa ? 'ran' : 'did not run'}, expected it ${step.fxaa ? 'on' : 'off'}`);
  out.push(...signatureVerdicts(step, m.signature));
  if (frame.format && !/^(rgba|bgra)8unorm/.test(frame.format)) out.push(`canvas format ${frame.format}`);
  return out;
}

// Each traced mode's own shadow: darker than forward's yet sky-lit for the ray tracer, sky-lit and red-tinted for the path tracer.
function signatureVerdicts(step, sig) {
  if (!step.signature) return [];
  if (!sig) return ['no shadow signature measured'];
  const out = [];
  const pct = (f) => `${(f * 100).toFixed(3)} %`;
  if (sig.shadow < MIN_RAY_SHADOW) out.push(`the ray tracer's sun shadow covers ${pct(sig.shadow)} of the viewport, under ${pct(MIN_RAY_SHADOW)}: no ray-traced signature`);
  else if (!(sig.rayLight >= MIN_RAY_SHADOW_LIGHT)) out.push(`the ray tracer's shadow is ${sig.rayLight?.toFixed(1)} bright, under ${MIN_RAY_SHADOW_LIGHT}: no ambient term lit it`);
  if (step.signature !== 'path') return out;
  if (!(sig.pathLight >= MIN_PATH_SHADOW_LIGHT)) out.push(`the path tracer's shadow is ${sig.pathLight?.toFixed(1)} bright, under ${MIN_PATH_SHADOW_LIGHT}: no sky light reached it`);
  if (!(sig.pathTint >= MIN_PATH_SHADOW_TINT)) out.push(`the path tracer's shadow is tinted ${sig.pathTint?.toFixed(1)}, under ${MIN_PATH_SHADOW_TINT}: no bounce from the cube`);
  return out;
}

function report({ step, frame, after, m }) {
  const changed = m.changed === null ? '' : `, ${(m.changed * 100).toFixed(1)} % changed against ${step.differsFrom}`;
  const samples = after.samples ? `, ${after.samples} spp` : '';
  const sig = m.signature;
  const shadow = sig ? `; shadow ${(sig.shadow * 100).toFixed(3)} %, ${sig.rayLight.toFixed(1)} bright${sig.pathLight === null ? '' : `, path-traced light ${sig.pathLight.toFixed(1)} tint ${sig.pathTint.toFixed(1)} (forward tint ${sig.forwardTint.toFixed(1)})`}` : '';
  return `${step.name}: drew ${after.drawn}/${after.path}${after.clouds ? '+clouds' : ''}${after.effects ? '+effects' : ''}${after.fxaa ? '+fxaa' : ''}${samples}, ${m.width}x${m.height} ${frame.format}, ${m.colours} colours, dominant ${(m.dominant * 100).toFixed(1)} %${changed}${shadow}`;
}

// Once per browser: the read-back hook goes into every page it opens.
async function prepare(browser) {
  await browser.send('Log.enable');
  await browser.send('Page.addScriptToEvaluateOnNewDocument', { source: `(${install})()` });
}

// Loads (or reloads) the page and waits until its start screen uncovers the demo; `window.__demo` is the page's own module, so its exports reach the running demo.
async function loadDemo(browser, url) {
  await browser.send('Page.navigate', { url });
  await waitFor('the demo ready', READY_TIMEOUT_MS, async () => {
    // A page still being parsed has none of these yet.
    const s = await evaluate(browser, "document.readyState === 'loading' ? {} : ({ ready: !document.getElementById('scene').disabled && document.getElementById('start').classList.contains('fade-out'), unsupported: !document.getElementById('unsupported').hidden, status: document.getElementById('status').textContent })");
    return s.unsupported ? { error: `the page fell back: ${s.status}` } : { ...s, done: s.ready };
  });
  // The page imports the versioned URL its meta names; the same URL is the same module instance.
  await evaluate(browser, "(() => { const v = document.querySelector('meta[name=\"demo-version\"]')?.content || ''; const q = v && !v.startsWith('__') ? `?v=${v}` : ''; return import(`./pkg/kataglyphis_webgpu_renderer.js${q}`).then((m) => { window.__demo = m; return true; }); })()");
}

async function openDemo(browser, url, opts) {
  await browser.send('Emulation.setDeviceMetricsOverride', { width: opts.width, height: opts.height, deviceScaleFactor: 1, mobile: false });
  await loadDemo(browser, url);
  // Low enough that the upper half of the scene is sky, where the clouds draw.
  await evaluate(browser, `window.__demo.set_demo_camera(${CAMERA.yaw}, ${CAMERA.pitch})`);
  // The browser presets steer the scale down on SwiftShader, which shrank the ray tracer's shadow under its floor.
  await evaluate(browser, 'window.__demo.set_demo_render_scale(1)');
}

// The Colosseum row in the raster forward path: loaded from Colosseum-web.glb beside the page, drawn, unlike the cube.
async function colosseumStep(browser, opts) {
  await evaluate(browser, "window.__demo.set_demo_view('raster', 'forward', false)");
  await evaluate(browser, `window.__demo.select_demo_scene(${COLOSSEUM_ROW})`);
  const state = await waitFor('the Colosseum loaded', COLOSSEUM_TIMEOUT_MS, async () => {
    const s = await demoState(browser);
    if (s.notice) return { error: s.notice };
    return { ...s, done: s.model === 'Colosseum' && !s.loading && s.drawn === 'raster' };
  });
  await readFrame(browser);
  await evaluate(browser, 'document.body.lastElementChild.remove()');
  const frame = await readFrame(browser);
  const m = await evaluate(browser, `(${measure})('colosseum', ${JSON.stringify(state.viewport)}, 'forward', ${Boolean(opts.frames)})`);
  if (m.error) throw new Error(`colosseum: ${m.error}`);
  if (opts.frames) fs.writeFileSync(path.join(opts.frames, 'colosseum.png'), Buffer.from(m.png.split(',')[1], 'base64'));
  return { state, frame, m, picker: await pickerShows(browser) };
}

// The scene the page's picker names, which must be the one on screen.
async function pickerShows(browser) {
  return evaluate(browser, "document.getElementById('scene').value");
}

// The verdicts on the Colosseum: a drawn scene of its own, empty when it passes.
function colosseumVerdicts({ state, m, picker }) {
  const out = [];
  if (state.model !== 'Colosseum') out.push(`the loaded model is ${state.model}, not the Colosseum`);
  if (picker !== state.model) out.push(`the page's picker names ${picker || 'nothing'}, not ${state.model}`);
  if (m.colours < MIN_COLOURS) out.push(`${m.colours} colours in the scene viewport, fewer than ${MIN_COLOURS}: nothing drawn`);
  if (m.dominant > MAX_DOMINANT) out.push(`one colour covers ${(m.dominant * 100).toFixed(1)} % of the scene viewport: a cleared target`);
  if (m.changed !== null && m.changed < COLOSSEUM_MIN_CHANGED) out.push(`${(m.changed * 100).toFixed(1)} % of pixels differ from the cube's forward frame, under ${COLOSSEUM_MIN_CHANGED * 100} %: the cube is still drawn`);
  return out;
}

// Runs in the page: the manifest it links, its icons as the browser decodes them, the service worker and what its caches hold.
async function pwaProbe() {
  const link = document.querySelector('link[rel="manifest"]');
  if (!link) return { error: 'the page links no manifest' };
  const manifest = await (await fetch(link.href)).json();
  const icons = await Promise.all((manifest.icons || []).map((icon) => new Promise((resolve) => {
    const img = new Image();
    img.onload = () => resolve({ ...icon, natural: [img.naturalWidth, img.naturalHeight] });
    img.onerror = () => resolve({ ...icon, natural: null });
    img.src = new URL(icon.src, link.href).href;
  })));
  const registration = await Promise.race([navigator.serviceWorker.ready, new Promise((r) => setTimeout(() => r(null), 30000))]);
  const caches_ = {};
  for (const name of await caches.keys()) {
    const cache = await caches.open(name);
    caches_[name] = (await cache.keys()).map((r) => { const u = new URL(r.url); return u.pathname + u.search; });
  }
  return {
    manifest, manifestUrl: link.href, icons, page: location.href,
    version: document.querySelector('meta[name="demo-version"]')?.content || '',
    scope: registration ? registration.scope : null, active: Boolean(registration && registration.active),
    controlled: Boolean(navigator.serviceWorker.controller), caches: caches_,
  };
}

// The verdicts on the installable demo: Chrome's manifest errors, its fields and icons, the worker and its versioned cache.
function pwaVerdicts(probe, manifestErrors, { colosseum = true } = {}) {
  if (probe.error) return [probe.error];
  const out = manifestErrors.map((e) => `manifest: ${e.message}`);
  const dir = new URL('./', probe.page).href;
  const m = probe.manifest;
  if (m.display !== 'standalone') out.push(`the manifest's display is ${m.display}, not standalone`);
  for (const key of ['start_url', 'scope']) {
    if (!m[key] || !new URL(m[key], probe.manifestUrl).href.startsWith(dir)) out.push(`the manifest's ${key} ${m[key]} is not inside ${dir}`);
  }
  const fits = (icon) => icon.natural && icon.sizes === `${icon.natural[0]}x${icon.natural[1]}` && icon.natural[0] >= 192;
  if (!probe.icons.some((icon) => icon.type === 'image/png' && fits(icon))) out.push('no PNG icon of 192 px or more decodes at its declared size');
  for (const icon of probe.icons.filter((i) => !i.natural)) out.push(`the icon ${icon.src} does not load`);
  if (probe.scope !== dir) out.push(`the service worker's scope is ${probe.scope}, not the demo's ${dir}`);
  if (!probe.active || !probe.controlled) out.push(`the service worker is ${probe.active ? 'active' : 'not active'} and ${probe.controlled ? '' : 'does not '}control the page`);
  const name = `webgpu-demo-${probe.version}`;
  const cached = probe.caches[name];
  if (!/^[0-9a-f]{16}$/.test(probe.version)) out.push(`the page's version ${probe.version} is no content hash: the demo was not staged`);
  else if (!cached) out.push(`no cache ${name}, only ${Object.keys(probe.caches).join(', ') || 'none'}`);
  else {
    for (const file of ['index.html', `pkg/kataglyphis_webgpu_renderer.js?v=${probe.version}`, `pkg/kataglyphis_webgpu_renderer_bg.wasm?v=${probe.version}`]) {
      if (!cached.some((url) => url.endsWith(`/${file}`))) out.push(`the cache holds no ${file}`);
    }
    if (colosseum && !cached.some((url) => url.endsWith('/Colosseum-web.glb'))) out.push('the Colosseum was loaded but not cached');
    const stale = Object.keys(probe.caches).filter((n) => n.startsWith('webgpu-demo-') && n !== name);
    if (stale.length) out.push(`older caches stay: ${stale.join(', ')}`);
  }
  return out;
}

// Runs in the page: what a phone shows of the page around the canvas.
function pageProbe() {
  const canvas = document.querySelector('#demo canvas');
  const r = canvas.getBoundingClientRect();
  return {
    coarse: matchMedia('(pointer: coarse)').matches, dpr: devicePixelRatio,
    canvas: [r.left, r.top, r.width, r.height], backing: [canvas.width, canvas.height],
    overflow: document.documentElement.scrollWidth > innerWidth, touchAction: getComputedStyle(canvas).touchAction,
  };
}

// The editor reads its input once per frame, and SwiftShader on a loaded machine draws one in seconds: count frames, not time.
async function framesDrawn(browser) {
  await evaluate(browser, 'new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done(true))))');
}

// One touch gesture: every finger from its start by `delta`, in four moves; `fingers` are CSS pixels in the viewport.
async function gesture(browser, fingers, deltas) {
  const points = (t) => fingers.map(([x, y], i) => ({ x: x + deltas[i][0] * t, y: y + deltas[i][1] * t, id: i + 1 }));
  await browser.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: points(0) });
  await framesDrawn(browser);
  for (let step = 1; step <= 4; step++) await browser.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: points(step / 4) });
  await framesDrawn(browser);
  await browser.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
  await framesDrawn(browser);
  return (await demoState(browser)).camera;
}

// A swipe, a two-finger pan and a pinch at the scene's centre: the camera after each.
async function gestures(browser, page, viewport) {
  const [left, top, width, height] = page.canvas;
  const cx = left + ((viewport[0] + viewport[2]) / 2) * width;
  const cy = top + ((viewport[1] + viewport[3]) / 2) * height;
  const start = (await demoState(browser)).camera;
  const swipe = await gesture(browser, [[cx - SWIPE_PX / 2, cy]], [[SWIPE_PX, 0]]);
  const pan = await gesture(browser, [[cx - 40, cy - SWIPE_PX / 2], [cx + 40, cy - SWIPE_PX / 2]], [[0, SWIPE_PX], [0, SWIPE_PX]]);
  const pinch = await gesture(browser, [[cx - 30, cy], [cx + 30, cy]], [[-SWIPE_PX, 0], [SWIPE_PX, 0]]);
  return { start, swipe, pan, pinch };
}

// The page's file chooser, filled as a person would: the model and the picker's name once it is loaded. The last touch step: afterwards Chrome 157 hands no later page a finger, not even a plain one.
async function openOwnFile(browser) {
  const { root } = (await browser.send('DOM.getDocument')).result;
  const { nodeId } = (await browser.send('DOM.querySelector', { nodeId: root.nodeId, selector: '#file' })).result;
  await browser.send('DOM.setFileInputFiles', { nodeId, files: [OWN_FILE] });
  const name = path.basename(OWN_FILE);
  const { model } = await waitFor(`${name} loaded`, READY_TIMEOUT_MS, async () => {
    const s = await demoState(browser);
    return s.notice ? { error: s.notice } : { ...s, done: s.model === name && !s.loading };
  });
  return { model, picker: await pickerShows(browser) };
}

// One phone: the page opened on a linked scene with touch at three device pixels per CSS pixel, a screenshot over the read-back, then the gestures.
async function phoneStep(browser, url, phone, opts) {
  await browser.send('Emulation.setDeviceMetricsOverride', { width: phone.width, height: phone.height, deviceScaleFactor: PHONE_DPR, mobile: true, screenOrientation: phone.orientation });
  await browser.send('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 5 });
  await loadDemo(browser, `${url}?scene=${LINKED_SCENE}`);
  await evaluate(browser, `window.__demo.set_demo_camera(${CAMERA.yaw}, 25)`);
  const frame = await readFrame(browser);
  if (opts.frames) {
    const shot = await browser.send('Page.captureScreenshot', { format: 'png' });
    fs.writeFileSync(path.join(opts.frames, `${phone.name}.png`), Buffer.from(shot.result.data, 'base64'));
  }
  const state = await demoState(browser);
  const m = await evaluate(browser, `(${measure})(${JSON.stringify(phone.name)}, ${JSON.stringify(state.viewport)}, null, false)`);
  const page = await evaluate(browser, `(${pageProbe})()`);
  const moves = await gestures(browser, page, state.viewport);
  return { phone, frame, state, m, page, moves };
}

// The verdicts on one phone: the linked scene, the compact editor at touch size, a drawn frame, no sideways scroll and every gesture.
function phoneVerdicts({ phone, state, m, page, moves }) {
  const out = [];
  if (state.model !== LINKED_SCENE) out.push(`?scene=${LINKED_SCENE} opened ${state.model}`);
  if (state.layout !== 'compact') out.push(`the editor is ${state.layout}, not compact`);
  if (!state.touch) out.push('the editor did not take the finger-sized style');
  if (!(state.menu_height >= MIN_TARGET_PT)) out.push(`the Menu button is laid out ${state.menu_height} points high, under ${MIN_TARGET_PT}`);
  if (!state.auto_scale) out.push('the render scale is fixed on a three-times backing store');
  if (m.colours < MIN_COLOURS) out.push(`${m.colours} colours in the scene viewport, fewer than ${MIN_COLOURS}: nothing drawn`);
  if (page.overflow) out.push(`the page scrolls sideways at ${phone.width} CSS pixels`);
  if (page.touchAction !== 'none') out.push(`the canvas's touch-action is ${page.touchAction}: the browser takes the fingers`);
  const { start, swipe, pan, pinch } = moves;
  if (!start || !swipe || !pan || !pinch) return [...out, 'the demo reports no camera'];
  if (Math.abs(swipe.yaw - start.yaw) < MIN_SWIPE_YAW_DEG) out.push(`a ${SWIPE_PX} px swipe turned the orbit ${(swipe.yaw - start.yaw).toFixed(2)} degrees, under ${MIN_SWIPE_YAW_DEG}`);
  const moved = Math.hypot(...pan.target.map((v, i) => v - swipe.target[i])) / swipe.radius;
  if (moved < MIN_PAN_RADII) out.push(`a two-finger drag moved the target ${moved.toFixed(4)} radii, under ${MIN_PAN_RADII}`);
  if (Math.abs(pan.radius / swipe.radius - 1) > MAX_PAN_RADIUS_CHANGE) out.push(`a two-finger drag zoomed: radius ${swipe.radius.toFixed(3)} -> ${pan.radius.toFixed(3)}`);
  if (pinch.radius / pan.radius > MAX_PINCH_RADIUS_RATIO) out.push(`spreading two fingers kept the radius at ${(pinch.radius / pan.radius).toFixed(3)} of its start`);
  return out;
}

// The verdict on the chosen file: the picker names what is on screen.
function ownFileVerdicts({ model, picker }) {
  return picker === model ? [] : [`the page's picker names ${picker || 'nothing'}, not the opened ${model}`];
}

function phoneReport({ phone, frame, state, m, page, moves }) {
  const cam = (c) => (c ? `yaw ${c.yaw.toFixed(1)} radius ${c.radius.toFixed(2)} target ${c.target.map((v) => v.toFixed(2)).join(',')}` : 'no camera');
  return `${phone.name}: ${state.layout} editor, touch ${state.touch}, menu ${state.menu_height} pt, scale ${state.scale ?? '?'}${state.auto_scale ? ' (auto)' : ''}, canvas ${page.canvas[2]}x${page.canvas[3]} CSS, backing ${frame.width}x${frame.height}, coarse pointer ${page.coarse}, ${m.colours} colours, viewport ${state.viewport.map((v) => v.toFixed(2)).join(',')}; start ${cam(moves.start)}; swipe ${cam(moves.swipe)}; pan ${cam(moves.pan)}; pinch ${cam(moves.pinch)}`;
}

// Offline: the server gone, the page reloads from the service worker's cache and draws.
async function offlineStep(browser, server, url, opts) {
  await browser.send('Emulation.setTouchEmulationEnabled', { enabled: false });
  await browser.send('Emulation.setDeviceMetricsOverride', { width: opts.width, height: opts.height, deviceScaleFactor: 1, mobile: false });
  server.closeAllConnections();
  await new Promise((resolve) => server.close(resolve));
  await loadDemo(browser, url);
  const frame = await readFrame(browser);
  const state = await demoState(browser);
  const m = await evaluate(browser, `(${measure})('offline', ${JSON.stringify(state.viewport)}, null, false)`);
  const controlled = await evaluate(browser, 'Boolean(navigator.serviceWorker.controller)');
  return { frame, m, controlled };
}

function offlineVerdicts({ m, controlled }) {
  const out = [];
  if (!controlled) out.push('the reloaded page has no service worker');
  if (m.colours < MIN_COLOURS) out.push(`${m.colours} colours offline, fewer than ${MIN_COLOURS}: nothing drawn`);
  return out;
}

async function desktopChecks(browser, url, opts, failures) {
  await openDemo(browser, url, opts);
  for (const step of STEPS) {
    const started = Date.now();
    const result = await runStep(browser, step, opts);
    process.stdout.write(`  ${report(result)} (${((Date.now() - started) / 1000).toFixed(0)} s)\n`);
    failures.push(...verdicts(result).map((v) => `${step.name}: ${v}`));
  }
  const started = Date.now();
  const colosseum = await colosseumStep(browser, opts);
  const { m } = colosseum;
  process.stdout.write(`  colosseum: ${m.width}x${m.height}, ${m.colours} colours, dominant ${(m.dominant * 100).toFixed(1)} %, ${((m.changed ?? 0) * 100).toFixed(1)} % changed against forward (${((Date.now() - started) / 1000).toFixed(0)} s)\n`);
  failures.push(...colosseumVerdicts(colosseum).map((v) => `colosseum: ${v}`));
  const probe = await evaluate(browser, `(${pwaProbe})()`);
  const manifest = (await browser.send('Page.getAppManifest')).result || {};
  process.stdout.write(`  pwa: version ${probe.version}, scope ${probe.scope}, controlled ${probe.controlled}, caches ${JSON.stringify(Object.fromEntries(Object.entries(probe.caches || {}).map(([k, v]) => [k, v.length])))}, manifest errors ${(manifest.errors || []).length}\n`);
  failures.push(...pwaVerdicts(probe, manifest.errors || []).map((v) => `pwa: ${v}`));
}

async function run(opts) {
  const chrome = findChrome();
  if (!chrome) fail('no Chrome (CHROME_EXECUTABLE, chrome, chromium): the family image carries Chrome for Testing');
  if (opts.frames) fs.mkdirSync(opts.frames, { recursive: true });
  const problems = [];
  const phase = { offline: false };
  const server = await serve(opts.dir);
  const browser = await launch(chrome, WEBGPU_FLAGS, (m) => { const p = problemOf(m, phase); if (p) problems.push(p); });
  const failures = [];
  const url = `http://127.0.0.1:${server.address().port}/index.html`;
  try {
    process.stdout.write(`webgpu-demo-browser: ${browser.product}, ${opts.width}x${opts.height}\n`);
    await prepare(browser);
    if (!opts.mobileOnly) await desktopChecks(browser, url, opts, failures);
    for (const phone of PHONES) {
      const result = await phoneStep(browser, url, phone, opts);
      process.stdout.write(`  ${phoneReport(result)}\n`);
      failures.push(...phoneVerdicts(result).map((v) => `${phone.name}: ${v}`));
    }
    const opened = await openOwnFile(browser);
    process.stdout.write(`  own file: ${opened.model} on screen, the picker names ${opened.picker || 'nothing'}\n`);
    failures.push(...ownFileVerdicts(opened).map((v) => `own file: ${v}`));
    if (!opts.mobileOnly) {
      phase.offline = true;
      const offline = await offlineStep(browser, server, url, opts);
      process.stdout.write(`  offline reload: ${offline.m.colours} colours, controlled ${offline.controlled}\n`);
      failures.push(...offlineVerdicts(offline).map((v) => `offline: ${v}`));
    }
  } catch (e) {
    failures.push(e.message);
  } finally {
    try { await browser.close(); } finally { if (server.listening) server.close(); }
  }
  failures.push(...problems);
  return failures;
}

async function main() {
  const failures = await run(parseArgs(process.argv.slice(2)));
  for (const f of failures) process.stderr.write(`webgpu-demo-browser: FAIL ${f}\n`);
  if (failures.length) process.exit(1);
  process.stdout.write('webgpu-demo-browser: every mode, the Colosseum, both phones and the offline reload drew, no WebGPU error\n');
}

if (require.main === module) main().catch((e) => fail(e.stack || String(e)));
else module.exports = { STEPS, problemOf, verdicts, shadowSignature, evaluate, CALL_TIMEOUT_MS, colosseumVerdicts, pwaVerdicts, phoneVerdicts, ownFileVerdicts, offlineVerdicts };
