// CADCraft's service worker: keeps the app's own files so the installed app ("Add to Home
// Screen") starts without a network. It caches GET requests for this site's files only; it
// never reads or writes the user's drawings, IndexedDB or the origin private file system.
//
// - The page (index.html): network first, so a new deploy shows up at the next start; the cached
//   copy when offline.
// - Everything else of this site (the hashed .wasm and .js, icons, manifest): cache first, as the
//   build names each version's files after their contents.
// - When a fresh page arrives, files no longer named in it (an older build's .wasm and .js) are
//   dropped from the cache, so only one build is kept.
//
// Handwritten JavaScript is an exception to the Rust-only rule: a service worker must be a script.
const CACHE = "cadcraft-app-v1";

self.addEventListener("install", () => self.skipWaiting());

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches.keys()
      .then((names) => Promise.all(names.filter((n) => n.startsWith("cadcraft-app-") && n !== CACHE).map((n) => caches.delete(n))))
      .then(() => self.clients.claim()),
  );
});

// Drop cached build files (.wasm, .js) that the page `html` no longer names.
async function prune(html) {
  const cache = await caches.open(CACHE);
  const named = new Set();
  for (const m of html.matchAll(/(?:src|href)="([^"]+)"/g)) {
    named.add(new URL(m[1], self.registration.scope).pathname);
  }
  for (const request of await cache.keys()) {
    const path = new URL(request.url).pathname;
    if (/\.(wasm|js)$/.test(path) && !path.endsWith("/sw.js") && !named.has(path)) {
      await cache.delete(request);
    }
  }
}

async function page(request) {
  const cache = await caches.open(CACHE);
  try {
    const response = await fetch(request);
    if (response.ok) {
      await cache.put(new URL(self.registration.scope).href, response.clone());
      prune(await response.clone().text()).catch(() => {});
    }
    return response;
  } catch (error) {
    const cached = await cache.match(new URL(self.registration.scope).href);
    if (cached) return cached;
    throw error;
  }
}

async function file(request) {
  const cache = await caches.open(CACHE);
  const cached = await cache.match(request);
  if (cached) return cached;
  const response = await fetch(request);
  if (response.ok && response.type === "basic") {
    await cache.put(request, response.clone());
  }
  return response;
}

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET") return;
  const url = new URL(request.url);
  if (url.origin !== self.location.origin || !url.href.startsWith(self.registration.scope)) return;
  if (url.pathname.endsWith("/sw.js")) return;
  if (request.mode === "navigate") {
    // Only the app's own page; other pages of the site (HOSTING.md) go to the network as usual.
    const scope = new URL(self.registration.scope).pathname;
    if (url.pathname === scope || url.pathname === scope + "index.html") event.respondWith(page(request));
  } else {
    event.respondWith(file(request));
  }
});
