import assert from 'node:assert/strict'
import test from 'node:test'
import { indexMaps, updateMapCache } from './map_catalog.mjs'

const file = (name, value) => ({ name, size: 1, lastModified: 1, arrayBuffer: async () => [value] })
const catalog = {
    add(_, bytes) {
        if (!bytes[0]) throw new Error('Invalid map')
        return String(bytes[0])
    },
    restore(_, entry) {
        return !!entry
    }
}

test('oversized maps never reach a reader or the cached picker', async () => {
    const limited = { ...catalog, max_file_size: () => 10 }
    let reads = 0
    const large = { ...file('large.eap', 2), size: 11, arrayBuffer() { reads++; return [2] } }
    const previous = new Map([[JSON.stringify([large.name, large.size, large.lastModified]), '2']])
    const entries = await indexMaps(limited, [large, file('ok.eap', 1)], previous, null, () => {})
    assert.deepEqual(entries.map(([, value]) => value), ['1'])
    await assert.rejects(indexMaps(limited, [large], previous, 'large.eap', () => {}), /Archive too large/)
    assert.equal(reads, 0)
})

test('one broken pack does not hide the rest of the map list', async () => {
    const files = [file('A.eap', 1), file('B.eap', 0), file('C.eap', 3)]
    const entries = await indexMaps(catalog, files, new Map(), null, () => {})
    assert.deepEqual(entries.map(([, value]) => value), ['1', '3'])
    const previous = new Map([[JSON.stringify(['B.eap', 1, 1]), '2']])
    await assert.rejects(indexMaps(catalog, files, previous, 'b.EAP', () => {}), /B\.eap.*Invalid map/)
})

test('identical file stamps cannot merge distinct maps in the cache', async () => {
    const files = [file('arena.eap', 1), file('arena.eap', 2)]
    const previous = new Map([[JSON.stringify(['arena.eap', 1, 1]), '9']])
    const seen = []
    const maps = { ...catalog, add: (file, bytes) => seen.push(catalog.add(file, bytes)) }
    const entries = await indexMaps(maps, files, previous, null, () => {})
    assert.deepEqual(seen, ['1', '2'])
    assert.deepEqual(entries, [])
})

test('warm catalog changes only the selected stale entry without rereading the archive collection', async () => {
    const files = Array.from({length:760}, (_, i) => file('map-' + i + '.eap', 1))
    const entries = await indexMaps(catalog, files, new Map(), null, () => {})
    let saved = JSON.stringify({simulation:'v1', entries})
    const storage = {
        getItem: () => saved,
        setItem: (_, value) => { saved = value }
    }
    let reads = 0
    for (const f of files) f.arrayBuffer = async () => { reads++; return [2] }
    const reopen = () => indexMaps(catalog, files, new Map(JSON.parse(saved).entries), null, () => {})
    updateMapCache(storage, files[345], '2')
    const refreshed = await reopen()
    assert.equal(reads, 0)
    assert.equal(refreshed.length, 760)
    assert.equal(refreshed[345][1], '2')
    assert.equal(refreshed[346][1], '1')
    assert.equal(JSON.parse(saved).simulation, 'v1')
    updateMapCache(storage, files[345], undefined)
    assert.equal(JSON.parse(saved).entries.length, 759)
    assert.equal((await reopen())[345][1], '2')
    assert.equal(reads, 1)
})

test('workers share the compiled game and return maps to the picker in file order', async t => {
    const original = globalThis.Worker
    t.after(() => { globalThis.Worker = original })
    const program = {}
    const seen = []
    const payloads = []
    let active = 0
    let peak = 0
    globalThis.Worker = class {
        constructor() {
            peak = Math.max(peak, ++active)
        }
        postMessage({file, module}) {
            payloads.push([file.name, module, this.initialized])
            this.initialized = true
            setTimeout(() => {
                if (file.name === 'broken.eap') this.onmessage({data: {error:'Unreadable'}})
                else this.onmessage({data: {entry:file.name}})
            }, file.name === 'first.eap' ? 8 : 0)
        }
        terminate() { active-- }
    }
    const names = ['first.eap', 'cached.eap', 'broken.eap', 'map.eap', 'last.eap', 'extra.eap']
    const files = names.map(name => file(name, 0))
    const previous = new Map([
        [JSON.stringify(['cached.eap', 1, 1]), 'cached.eap'],
        [JSON.stringify(['map.eap', 1, 1]), 'outdated.eap']
    ])
    const updates = []
    const entries = await indexMaps({
        restore: (_, value) => seen.push(value)
    }, files, previous, 'MAP.eap', i => updates.push(i), program)
    assert.deepEqual(seen, names.filter(name => name !== 'broken.eap'))
    assert.deepEqual(entries.map(row => row[1]), seen)
    assert.deepEqual(updates, files.map((_, i) => i))
    assert.ok(peak >= 1 && peak <= 4)
    assert.equal(active, 0)
    assert.equal(payloads.length, files.length - 1)
    for (const [name, module, initialized] of payloads) {
        assert.notEqual(name, 'cached.eap')
        assert.equal(module, initialized ? undefined : program)
    }
    await assert.rejects(indexMaps(catalog, files, previous, 'BROKEN.eap', () => {}, program),
        /broken.eap.*Unreadable/)
    assert.equal(active, 0)
})

test('failed worker startup retries pending files on the main thread', async t => {
    const original = globalThis.Worker
    t.after(() => { globalThis.Worker = original })
    let closed = 0
    globalThis.Worker = class {
        postMessage() {
            this.onerror({message:'Worker blocked', preventDefault() {}})
        }
        terminate() { closed++ }
    }
    const files = [file('A.eap', 1), file('B.eap', 2)]
    const entries = await indexMaps(catalog, files, new Map(), null, () => {}, {})
    assert.deepEqual(entries.map(row => row[1]), ['1','2'])
    assert.ok(closed > 0)
})
