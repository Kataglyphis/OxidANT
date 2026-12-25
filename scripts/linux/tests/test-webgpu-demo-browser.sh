#!/usr/bin/env bash
# The browser check's verdicts and console filter without a browser; the draw itself is web-browser.yml's.
set -u
# shellcheck source=scripts/linux/tests/lib-suite.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib-suite.sh"
t_skip_unless "node" node --version

check="${tests_dir}/../webgpu-demo-browser.js"
judge() {
    suite_run node -e "
const { verdicts, problemOf, STEPS } = require(process.argv[1]);
const step = STEPS.find((s) => s.name === process.argv[2]);
const signature = { shadow: 0.0017, rayLight: 90, pathLight: 165, pathTint: 28, forwardTint: 0.8 };
const given = JSON.parse(process.argv[3]);
const m = { colours: 1000, dominant: 0.4, changed: 0.05, sameSize: true, ...given, signature: { ...signature, ...given.signature } };
const after = { drawn: step.mode, fxaa: Boolean(step.fxaa), detail: '', ...JSON.parse(process.argv[4] || '{}') };
for (const v of verdicts({ step, frame: { format: 'rgba8unorm' }, after, m })) console.log('VERDICT ' + v);
console.log('DONE');
" "${check}" "$@"
}

judge 'path traced' '{}'
t_case 'a drawn, changed path-traced frame passes'
t_assert_no_grep "${work}/out" '^VERDICT'
t_assert_grep "${work}/out" '^DONE$'

judge 'forward' '{"colours": 1, "dominant": 1}'
t_case 'a cleared target fails on its colours and its dominant colour'
t_assert_grep "${work}/out" '^VERDICT 1 colours in the scene viewport'
t_assert_grep "${work}/out" '^VERDICT one colour covers 100.0 %'

judge 'clouds' '{"changed": 0.001}'
t_case 'clouds that change nothing against deferred fail'
t_assert_grep "${work}/out" '^VERDICT 0.10 % of pixels differ from deferred'

judge 'effects' '{"changed": 0.05}'
t_case 'effects that leave the forward frame nearly as it was fail'
t_assert_grep "${work}/out" '^VERDICT 5.00 % of pixels differ from forward, under 20 %: the effects pass drew nothing of its own$'

judge 'effects' '{"changed": 0.6}' '{"fxaa": true}'
t_case 'effects whose temporal mean leaves FXAA running fail'
t_assert_grep "${work}/out" '^VERDICT FXAA ran, expected it off$'

judge 'path traced' '{"changed": 0.001}'
t_case 'a traced frame is judged by its shadow, not by a share of changed pixels'
t_assert_no_grep "${work}/out" '^VERDICT'

judge 'ray traced' '{"signature": {"shadow": 0.0001}}'
t_case 'a ray-traced frame without a shadow darker than forward fails'
t_assert_grep "${work}/out" "^VERDICT the ray tracer's sun shadow covers 0.010 % of the viewport, under 0.050 %: no ray-traced signature$"

judge 'ray traced' '{"signature": {"rayLight": 12}}'
t_case 'a black ray-traced shadow fails: the ambient term lights it'
t_assert_grep "${work}/out" "^VERDICT the ray tracer's shadow is 12.0 bright, under 48: no ambient term lit it$"

judge 'path traced' '{"signature": {"pathLight": 32, "pathTint": 1}}'
t_case 'a path-traced shadow without sky light or bounce fails on both'
t_assert_grep "${work}/out" "^VERDICT the path tracer's shadow is 32.0 bright, under 80: no sky light reached it$"
t_assert_grep "${work}/out" "^VERDICT the path tracer's shadow is tinted 1.0, under 10: no bounce from the cube$"

judge 'deferred' '{}' '{"fxaa": false}'
t_case 'a deferred frame without FXAA fails'
t_assert_grep "${work}/out" '^VERDICT FXAA did not run, expected it on$'

judge 'forward' '{}' '{"fxaa": false}'
t_case 'a forward frame without FXAA fails: the default, Always, filters it too'
t_assert_grep "${work}/out" '^VERDICT FXAA did not run, expected it on$'

suite_run node -e "
const { shadowSignature } = require(process.argv[1]);
// 6x6 frames, one pixel of the 4x4 inside the 2 % inset darker than forward in the ray-traced frame only.
const frame = (rgb) => ({ w: 6, h: 6, data: Uint8ClampedArray.from({ length: 144 }, (_, i) => (i % 4 === 3 ? 255 : rgb[i % 4])) });
const ray = frame([180, 180, 180]);
ray.data.set([60, 70, 80], (2 * 6 + 2) * 4);
const path = frame([150, 100, 130]);
global.window = { __demoFrames: { forward: frame([190, 190, 190]), 'ray traced': ray, 'path traced': path } };
console.log('SIGNATURE ' + JSON.stringify(shadowSignature([0, 0, 1, 1], 0.75)));
" "${check}"
t_case 'the signature reads the ray-traced shadow and what the path tracer drew there'
t_assert_grep "${work}/out" '^SIGNATURE {"shadow":0.0625,"rayLight":80,"pathLight":150,"pathTint":40,"forwardTint":0}$'

judge 'ray traced' '{}' '{"drawn": "raster", "detail": "accumulation does not fit"}'
t_case 'a traced pick that rastered fails and says why'
t_assert_grep "${work}/out" '^VERDICT drew raster after the read-back, asked ray .accumulation does not fit.$'

judge 'ray traced' '{"sameSize": false, "changed": null}'
t_case 'a canvas that changed size cannot be compared'
t_assert_grep "${work}/out" '^VERDICT the canvas changed size since forward$'

suite_run node -e "
const { problemOf } = require(process.argv[1]);
const events = [
  { method: 'Runtime.consoleAPICalled', params: { type: 'error', args: [{ type: 'string', value: 'panicked at render' }] } },
  { method: 'Runtime.consoleAPICalled', params: { type: 'log', args: [{ type: 'string', value: 'fine' }] } },
  { method: 'Log.entryAdded', params: { entry: { source: 'rendering', level: 'warning', text: 'Invalid ComputePipeline' } } },
  { method: 'Log.entryAdded', params: { entry: { source: 'network', level: 'error', text: '404', url: 'http://127.0.0.1:1/favicon.ico' } } },
  { method: 'Runtime.consoleAPICalled', params: { type: 'warning', args: [{ type: 'string', value: 'Keeping the procedural sky: kloofendal_43d_clear_puresky/RT.png: HTTP 404' }] } },
  { method: 'Log.entryAdded', params: { entry: { source: 'network', level: 'error', text: '404', url: 'http://127.0.0.1:1/kloofendal_43d_clear_puresky/RT.png' } } },
  { method: 'Runtime.exceptionThrown', params: { exceptionDetails: { text: 'Uncaught', exception: { description: 'RuntimeError: unreachable' } } } },
];
for (const e of events) console.log('PROBLEM ' + problemOf(e));
" "${check}"
t_case 'console errors, WebGPU warnings, exceptions and a missing sky count; a log line and the favicon do not'
t_assert_grep "${work}/out" '^PROBLEM console.error: panicked at render$'
t_assert_grep "${work}/out" '^PROBLEM rendering warning: Invalid ComputePipeline$'
t_assert_grep "${work}/out" '^PROBLEM exception: RuntimeError: unreachable$'
t_assert_grep "${work}/out" '^PROBLEM console.warning: Keeping the procedural sky: kloofendal_43d_clear_puresky/RT.png: HTTP 404$'
t_assert_grep "${work}/out" '^PROBLEM network error: 404 .http://127.0.0.1:1/kloofendal_43d_clear_puresky/RT.png.$'
t_assert_eq "$(grep -c '^PROBLEM null$' "${work}/out")" 2

suite_run node -e "
const { evaluate, CALL_TIMEOUT_MS } = require(process.argv[1]);
const bounds = [];
const browser = { send: async (method, params, timeoutMs) => { bounds.push(timeoutMs); return { result: { result: { value: 7 } } }; } };
evaluate(browser, '7').then((v) => console.log('VALUE ' + v + (bounds[0] === CALL_TIMEOUT_MS && CALL_TIMEOUT_MS > 30000 ? ' OWN BOUND' : ' BOUND ' + bounds[0])));
" "${check}"
t_case "a page call waits out a traced frame: its bound is the driver's, longer than the hub's 30 s"
t_assert_grep "${work}/out" '^VALUE 7 OWN BOUND$'

suite_run node -e "
const { loadDemo } = require(process.argv[1]);
const skies = [false, true];
const browser = { send: async (method, { expression }) => {
  if (method !== 'Runtime.evaluate') return {};
  const value = expression.includes('demo_view()') ? { skybox: skies.shift() } : { ready: true };
  return { result: { result: { value } } };
} };
loadDemo(browser, 'http://127.0.0.1:1/').then(() => console.log('OPEN, ' + skies.length + ' SKIES LEFT'));
" "${check}"
t_case 'a page counts as open once the sky beside it is drawn, not while the procedural one fills in'
t_assert_grep "${work}/out" '^OPEN, 0 SKIES LEFT$'

suite_run node -e "
const { pwaVerdicts } = require(process.argv[1]);
const v = '0123456789abcdef';
const dir = 'http://127.0.0.1:1/';
const good = {
  page: dir + 'index.html', manifestUrl: dir + 'manifest.json', version: v, scope: dir, active: true, controlled: true,
  manifest: { display: 'standalone', start_url: './index.html', scope: './' },
  icons: [{ src: 'icons/icon-192.png', sizes: '192x192', type: 'image/png', natural: [192, 192] }],
  caches: { ['webgpu-demo-' + v]: ['/index.html', '/pkg/kataglyphis_webgpu_renderer.js?v=' + v, '/pkg/kataglyphis_webgpu_renderer_bg.wasm?v=' + v, '/Colosseum-web.glb'] },
};
const cases = {
  good: [good, []],
  error: [{ error: 'the page links no manifest' }, []],
  browser: [{ ...good, manifest: { ...good.manifest, display: 'browser' } }, [{ message: 'bad icon' }]],
  scope: [{ ...good, scope: 'http://127.0.0.1:1/other/', controlled: false }, []],
  icon: [{ ...good, icons: [{ src: 'icons/icon-192.png', sizes: '512x512', type: 'image/png', natural: [192, 192] }, { src: 'x.png', sizes: '1x1', natural: null }] }, []],
  unstaged: [{ ...good, version: '__DEMO_VERSION__' }, []],
  stale: [{ ...good, caches: { ['webgpu-demo-' + v]: ['/index.html'], 'webgpu-demo-1111111111111111': [] } }, []],
};
for (const [name, [probe, errors]] of Object.entries(cases)) for (const out of pwaVerdicts(probe, errors)) console.log(name.toUpperCase() + ' ' + out);
console.log('DONE');
" "${check}"
t_case 'a staged, installable, controlled demo with its build and the Colosseum cached passes'
t_assert_no_grep "${work}/out" '^GOOD '
t_assert_grep "${work}/out" '^DONE$'
t_case 'a page without a manifest says so'
t_assert_grep "${work}/out" '^ERROR the page links no manifest$'
t_case "Chrome's manifest errors and a display other than standalone fail"
t_assert_grep "${work}/out" '^BROWSER manifest: bad icon$'
t_assert_grep "${work}/out" '^BROWSER the manifest.s display is browser, not standalone$'
t_case 'a worker scoped elsewhere, or not controlling the page, fails'
t_assert_grep "${work}/out" "^SCOPE the service worker's scope is http://127.0.0.1:1/other/, not the demo's http://127.0.0.1:1/$"
t_assert_grep "${work}/out" '^SCOPE the service worker is active and does not control the page$'
t_case 'an icon that decodes at another size than it declares, or not at all, fails'
t_assert_grep "${work}/out" '^ICON no PNG icon of 192 px or more decodes at its declared size$'
t_assert_grep "${work}/out" '^ICON the icon x.png does not load$'
t_case 'an unstaged page has no content hash'
t_assert_grep "${work}/out" '^UNSTAGED the page.s version __DEMO_VERSION__ is no content hash: the demo was not staged$'
t_case "a cache without the build's module and wasm, an uncached Colosseum and an old release's cache fail"
t_assert_grep "${work}/out" '^STALE the cache holds no pkg/kataglyphis_webgpu_renderer_bg.wasm.v=0123456789abcdef$'
t_assert_no_grep "${work}/out" '^UNSTAGED older caches'
t_assert_grep "${work}/out" '^STALE the Colosseum was loaded but not cached$'
t_assert_grep "${work}/out" '^STALE older caches stay: webgpu-demo-1111111111111111$'

suite_run node -e "
const { phoneVerdicts, ownFileVerdicts } = require(process.argv[1]);
const cam = (yaw, radius, target) => ({ yaw, pitch: 25, radius, target });
const good = {
  phone: { name: 'phone-portrait', width: 390 },
  state: { model: 'cube_textured', layout: 'compact', touch: true, menu_height: 44, auto_scale: true },
  m: { colours: 900 },
  page: { overflow: false, touchAction: 'none' },
  moves: { start: cam(45, 6, [0, 0, 0]), swipe: cam(60, 6, [0, 0, 0]), pan: cam(60, 6, [0, 0.5, 0]), pinch: cam(60, 2, [0, 0.5, 0]) },
};
const cases = {
  good,
  docked: { ...good, state: { ...good.state, layout: 'docked', touch: false, menu_height: 0, auto_scale: false }, page: { overflow: true, touchAction: 'auto' } },
  unlinked: { ...good, state: { ...good.state, model: 'cube_on_plane' } },
  shrunk: { ...good, state: { ...good.state, menu_height: 26 } },
  still: { ...good, moves: { start: good.moves.start, swipe: cam(46, 6, [0, 0, 0]), pan: cam(46, 7, [0, 0, 0]), pinch: cam(46, 7, [0, 0, 0]) } },
  blind: { ...good, moves: {} },
};
for (const [name, r] of Object.entries(cases)) for (const out of phoneVerdicts(r)) console.log(name.toUpperCase() + ' ' + out);
for (const [name, picker] of [['OWN', 'cube_morph.gltf'], ['UNNAMED', '']]) for (const out of ownFileVerdicts({ model: 'cube_morph.gltf', picker })) console.log(name + ' ' + out);
console.log('DONE');
" "${check}"
t_case 'a compact, finger-sized phone that orbits, pans and pinches passes'
t_assert_no_grep "${work}/out" '^GOOD '
t_case "a link that opened another scene and a picker that does not name the chosen file fail"
t_assert_grep "${work}/out" '^UNLINKED .scene=cube_textured opened cube_on_plane$'
t_assert_grep "${work}/out" "^UNNAMED the page's picker names nothing, not the opened cube_morph.gltf$"
t_case "a docked editor at mouse size, a fixed scale, a page that scrolls sideways and a canvas the browser's fingers take fail"
t_assert_grep "${work}/out" '^DOCKED the editor is docked, not compact$'
t_assert_grep "${work}/out" '^DOCKED the editor did not take the finger-sized style$'
t_assert_grep "${work}/out" '^DOCKED the Menu button is laid out 0 points high, under 44$'
t_case 'a finger-sized flag over rows a later style shrank fails'
t_assert_grep "${work}/out" '^SHRUNK the Menu button is laid out 26 points high, under 44$'
t_assert_no_grep "${work}/out" '^SHRUNK the editor did not take'
t_assert_grep "${work}/out" '^DOCKED the render scale is fixed on a three-times backing store$'
t_assert_grep "${work}/out" '^DOCKED the page scrolls sideways at 390 CSS pixels$'
t_assert_grep "${work}/out" "^DOCKED the canvas's touch-action is auto: the browser takes the fingers$"
t_case 'a swipe that barely turns, a two-finger drag that zooms instead of panning and a pinch that keeps the radius fail'
t_assert_grep "${work}/out" '^STILL a 60 px swipe turned the orbit 1.00 degrees, under 5$'
t_assert_grep "${work}/out" '^STILL a two-finger drag moved the target 0.0000 radii, under 0.02$'
t_assert_grep "${work}/out" '^STILL a two-finger drag zoomed: radius 6.000 -> 7.000$'
t_assert_grep "${work}/out" '^STILL spreading two fingers kept the radius at 1.000 of its start$'
t_case 'a demo that reports no camera cannot be judged'
t_assert_grep "${work}/out" '^BLIND the demo reports no camera$'

suite_run node -e "
const { colosseumVerdicts, offlineVerdicts, problemOf } = require(process.argv[1]);
const out = [
  ...colosseumVerdicts({ state: { model: 'Colosseum' }, picker: 'Colosseum', m: { colours: 3000, dominant: 0.3, changed: 0.8 } }).map((v) => 'GOODCOL ' + v),
  ...colosseumVerdicts({ state: { model: 'cube_on_plane' }, picker: 'Colosseum', m: { colours: 3000, dominant: 0.3, changed: 0.05 } }).map((v) => 'CUBE ' + v),
  ...offlineVerdicts({ m: { colours: 900 }, controlled: true }).map((v) => 'GOODOFF ' + v),
  ...offlineVerdicts({ m: { colours: 1 }, controlled: false }).map((v) => 'GONE ' + v),
];
out.forEach((line) => console.log(line));
const sw = { method: 'Log.entryAdded', params: { entry: { source: 'network', level: 'error', text: 'net::ERR_CONNECTION_REFUSED', url: 'http://127.0.0.1:1/sw.js' } } };
console.log('ONLINE ' + problemOf(sw));
console.log('OFFLINE ' + problemOf(sw, { offline: true }));
const sky = { method: 'Runtime.consoleAPICalled', params: { type: 'warning', args: [{ type: 'string', value: 'Keeping the procedural sky: kloofendal_43d_clear_puresky/RT.png: HTTP 504' }] } };
console.log('SKY ' + problemOf(sky, { offline: true }));
" "${check}"
t_case 'the Colosseum drawn passes; the cube still on screen fails on its name and its pixels'
t_assert_no_grep "${work}/out" '^GOODCOL '
t_assert_grep "${work}/out" '^CUBE the loaded model is cube_on_plane, not the Colosseum$'
t_assert_grep "${work}/out" "^CUBE the page's picker names Colosseum, not cube_on_plane$"
t_assert_grep "${work}/out" "^CUBE 5.0 % of pixels differ from the cube's forward frame, under 20 %: the cube is still drawn$"
t_case 'an offline reload that draws under its worker passes; one that has neither fails on both'
t_assert_no_grep "${work}/out" '^GOODOFF '
t_assert_grep "${work}/out" '^GONE the reloaded page has no service worker$'
t_assert_grep "${work}/out" '^GONE 1 colours offline, fewer than 256: nothing drawn$'
t_case "sw.js unreachable is a problem online and the browser's update check offline; a sky the worker did not keep is one"
t_assert_grep "${work}/out" '^ONLINE network error: net::ERR_CONNECTION_REFUSED .http://127.0.0.1:1/sw.js.$'
t_assert_grep "${work}/out" '^OFFLINE null$'
t_assert_grep "${work}/out" '^SKY console.warning: Keeping the procedural sky: kloofendal_43d_clear_puresky/RT.png: HTTP 504$'

t_summary
