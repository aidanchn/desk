var cacheName = 'desk-po1y-com-pwa';
var filesToCache = [
  './',
  './index.html',
  './desk_po1y_com.js',
  './desk_po1y_com_bg.wasm',
];

self.addEventListener('install', function (e) {
  e.waitUntil(
    caches.open(cacheName).then(function (cache) {
      return cache.addAll(filesToCache);
    })
  );
});

self.addEventListener('fetch', function (e) {
  e.respondWith(
    caches.match(e.request).then(function (response) {
      return response || fetch(e.request);
    })
  );
});
