const root = self.registration.scope
const prefix = 'open-bulanci:' + root + '#'
const store = prefix + version
const page = new URL('index.html', root).href
const urls = new Map(Object.entries(files).map(([name, digest]) => [new URL(name, root).href, digest]))

async function install() {
    const cache = await caches.open(store)
    const requests = Array.from(urls, ([url, integrity]) =>
        new Request(url, { integrity, cache: 'no-cache', mode: 'same-origin' }))
    try {
        await cache.addAll(requests)
    } catch (error) {
        if (!await stored()) await caches.delete(store)
        throw error
    }
}

async function stored() {
    if (!await caches.has(store)) return false
    const requests = await (await caches.open(store)).keys()
    return requests.length === urls.size && requests.every(request => urls.has(request.url))
}

async function activate() {
    for (const key of await caches.keys()) {
        if (key.startsWith(prefix) && key !== store) await caches.delete(key)
    }
    await self.clients.claim()
}

self.addEventListener('install', event => event.waitUntil(install()))
self.addEventListener('activate', event => event.waitUntil(activate()))
self.addEventListener('message', event => {
    const reply = event.ports[0]
    if (!reply || !['save', 'check'].includes(event.data)) return
    const ready = event.data === 'save' ? install().then(() => true) : stored()
    event.waitUntil(ready.then(result => reply.postMessage(result), () => reply.postMessage(false)))
})
self.addEventListener('fetch', event => {
    const request = event.request
    if (request.method !== 'GET' || request.headers.has('Range')) return
    const url = new URL(request.url)
    if (request.mode === 'navigate' && (url.origin + url.pathname === root || url.origin + url.pathname === page)) {
        url.search = ''
    }
    const key = url.href === root ? page : url.href
    if (!urls.has(key)) return
    event.respondWith(caches.match(key, { cacheName: store }).then(response =>
        response || fetch(key, { integrity: urls.get(key) })))
})
