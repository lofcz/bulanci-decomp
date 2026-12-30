import test from 'node:test'
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { runInNewContext } from 'node:vm'
import { offerOfflineCopy } from './offline.mjs'

const source = await readFile(new URL('offline-worker.js', import.meta.url), 'utf8')
const scope = 'https://games.test/play/'
const files = { 'index.html': 'sha256-YQ==', 'bulanci.dat': 'sha256-Yg==' }

function browser() {
    const stores = new Map([['unrelated', new Map()]])
    const caches = {
        keys: () => [...stores.keys()],
        delete: key => stores.delete(key),
        has: key => stores.has(key),
        match: async (key, options) => stores.get(options.cacheName)?.get(key),
        open(key) {
            if (!stores.has(key)) stores.set(key, new Map())
            const entries = stores.get(key)
            return {
                keys: () => Array.from(entries.keys(), url => new Request(url)),
                addAll(requests) {
                    for (const request of requests) {
                        assert.equal(request.integrity, files[request.url.slice(scope.length)])
                        entries.set(request.url, request.url)
                    }
                }
            }
        }
    }
    const events = {}
    const worker = {
        scriptURL: scope + 'offline-worker.js',
        postMessage(data, ports) { events.message({ data, ports, waitUntil() {} }) },
    }
    const registration = { scope, active: worker, addEventListener() {}, unregister() {} }
    const self = { registration, addEventListener(name, callback) { events[name] = callback } }
    runInNewContext(source, { self, URL, Request, caches, files, version: 'v1' })
    return { events, registration, caches }
}

test('re-registering an active worker after removal downloads the files again', async t => {
    const { registration, caches } = browser()
    const serviceWorker = { getRegistration: () => undefined, register: () => registration }
    const button = { addEventListener(_, handler) { this.click = handler } }
    const output = {}
    const panel = { querySelector: name => name === 'button' ? button : output }
    const globals = { window: { isSecureContext: true, caches }, location: { href: scope }, navigator: { serviceWorker }, caches }
    for (const [name, value] of Object.entries(globals)) {
        const previous = Object.getOwnPropertyDescriptor(globalThis, name)
        Object.defineProperty(globalThis, name, { value, configurable: true })
        t.after(() => previous ? Object.defineProperty(globalThis, name, previous) : delete globalThis[name])
    }
    await offerOfflineCopy(panel)
    await button.click()
    assert.equal(output.textContent, 'Available offline')
    await button.click()
    assert.deepEqual(caches.keys(), ['unrelated'])
    await button.click()
    assert.equal(output.textContent, 'Available offline')
    assert.ok(caches.has('open-bulanci:' + scope + '#v1'))
})

test('offline navigation keeps launch options and never intercepts other pages or requests', async () => {
    const { events } = browser()
    await new Promise((resolve, reject) => events.install({ waitUntil(task) { task.then(resolve, reject) } }))
    function load(path, method = 'GET') {
        let response
        const request = { url: new URL(path, scope).href, mode: 'navigate', method, headers: new Headers() }
        events.fetch({ request, respondWith(promise) { response = promise } })
        return response
    }
    assert.equal(await load('./?skip-intro'), scope + 'index.html')
    assert.equal(await load('index.html?rgb565'), scope + 'index.html')
    assert.equal(load('index.html', 'POST'), undefined)
    assert.equal(load('/'), undefined)
    assert.equal(load('other.html'), undefined)
    assert.equal(load('bulanci.dat?variant=other'), undefined)
    assert.equal(load('https://other.test/play/'), undefined)
})
