const CACHE = 'planty-open-garden';
const FILES = [
    './',
    './index.html',
    './planty-open-garden.js',
    './planty-open-garden_bg.wasm',
];

self.addEventListener('install', function(e) {
    self.skipWaiting();
    e.waitUntil(
        caches.open(CACHE).then(function(cache) {
            return cache.addAll(FILES);
        })
    );
});

self.addEventListener('activate', function(e) {
    e.waitUntil(self.clients.claim())
});

self.addEventListener('fetch', function(e) {
    if (e.request.method !== 'GET') return;
    e.respondWith(
        fetch(e.request)
            .then(res => {
                if (res.status === 200) {
                    const copy = res.clone();
                    caches.open(CACHE).then(function(c) {
                        c.put(e.request, copy)
                    });
                }
                return res;
            })
            .catch(() => caches.match(e.request).then(r => r ?? Response.error()))
    );
});
