// Lets the page start without a network once it has been opened. The build fills in its
// name and its files: each build has a cache of its own, stored whole or not at all, so
// that two versions are never mixed. A newer one takes over once every tab of the old one
// is closed.

const CACHE = "sonicthesia-__VERSION__";
const FILES = __FILES__;

self.addEventListener("install", (event) => {
  event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(FILES)));
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches.keys().then((names) =>
      Promise.all(
        names
          .filter((name) => name.startsWith("sonicthesia-") && name !== CACHE)
          .map((name) => caches.delete(name)),
      ),
    ),
  );
});

const stored = (request) =>
  caches.open(CACHE).then((cache) => cache.match(request, { ignoreVary: true }));

self.addEventListener("fetch", (event) => {
  const { request } = event;
  const url = new URL(request.url);
  const home = new URL("./", location.href).pathname;
  if (request.method !== "GET" || url.origin !== location.origin) return;
  if (request.mode === "navigate") {
    // The newest page while there is a network, the stored one without.
    if (url.pathname !== home && url.pathname !== `${home}index.html`) return;
    event.respondWith(fetch(request).catch(async () => (await stored("./")) ?? Response.error()));
  } else if (!url.pathname.startsWith("/v1/")) {
    // The other names change with their content.
    event.respondWith(stored(request).then((found) => found ?? fetch(request)));
  }
});
