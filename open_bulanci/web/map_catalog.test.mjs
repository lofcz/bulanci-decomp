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
