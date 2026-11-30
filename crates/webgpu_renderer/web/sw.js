// The demo's service worker: the build precached under its content hash, a scene cached when it loads, the page offline.
// webgpu-demo-stage.sh stamps the hash; a new release is a new sw.js, so the browser installs it and the old cache goes.
'use strict';

const VERSION = '__DEMO_VERSION__';
const CACHE = `webgpu-demo-${VERSION}`;
const BUILD = [
  './index.html',
  './manifest.json',
  './icons/icon-192.png',
  './icons/icon-512.png',
  './icons/icon.svg',
  `./pkg/kataglyphis_webgpu_renderer.js?v=${VERSION}`,
  `./pkg/kataglyphis_webgpu_renderer_bg.wasm?v=${VERSION}`,
];
// The C++ engine's sky, which only BeschleunigerBallett's docs build stages beside the page: kept when it is there.
const SKY = ['RT', 'LF', 'UP', 'DN', 'FT', 'BK'].map((face) => `./kloofendal_43d_clear_puresky/${face}.png`);
// Scenes, 25 MB for the Colosseum: cached on their first load, never ahead of it.
const ON_LOAD = /\.glb$/;

self.addEventListener('install', (event) => {
  event.waitUntil((async () => {
    const cache = await caches.open(CACHE);
    await cache.addAll(BUILD);
    await Promise.allSettled(SKY.map((url) => cache.add(url)));
    await self.skipWaiting();
  })());
});

self.addEventListener('activate', (event) => {
  event.waitUntil((async () => {
    for (const name of await caches.keys()) {
      if (name.startsWith('webgpu-demo-') && name !== CACHE) await caches.delete(name);
    }
    await self.clients.claim();
  })());
});

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET' || !request.url.startsWith(self.registration.scope)) return;
  event.respondWith(respond(event, request));
});

// Offline, what the cache does not hold answers 504, which the page reports like any failed fetch.
const offline = () => new Response('', { status: 504, statusText: 'offline' });

async function respond(event, request) {
  const cache = await caches.open(CACHE);
  // The page from the network first, so a release shows at once; offline, the cached one.
  if (request.mode === 'navigate') {
    try {
      return await fetch(request);
    } catch {
      return (await cache.match('./index.html')) || offline();
    }
  }
  const hit = await cache.match(request);
  if (hit) return hit;
  try {
    const response = await fetch(request);
    // Stored beside the answer, so the page's progress bar streams the first load.
    if (response.ok && ON_LOAD.test(new URL(request.url).pathname)) event.waitUntil(cache.put(request, response.clone()));
    return response;
  } catch {
    return offline();
  }
}
