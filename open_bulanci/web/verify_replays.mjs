import assert from 'node:assert/strict'
import { readFileSync, readdirSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const site = resolve(process.argv[2] ?? '../build/rust/wasm/site')
const folder = process.env.BULANCI_CROSSPLAY_REPLAYS
const touch = process.env.BULANCI_TOUCH_CAPTURE_DIR
assert.ok(folder, 'Set BULANCI_CROSSPLAY_REPLAYS to the directory written by the crossplay test')
const { default: init, simulation_id, verify_replay } =
    await import(pathToFileURL(join(site, 'bulanci_client.js')))
await init({ module_or_path: readFileSync(join(site, 'bulanci_client_bg.wasm')) })

function recordings(dir) {
    const files = readdirSync(dir).filter(name => name.endsWith('.obr')).sort()
    assert.ok(files.length, 'No replay files in ' + dir)
    return files
}

function verify(dir, name, hash, magic) {
    const replay = readFileSync(join(dir, name))
    assert.equal(replay.toString('ascii', 0, 4), magic, name)
    assert.equal(Buffer.from(verify_replay(replay)).toString('hex'), hash, name)
    assert.throws(() => verify_replay(replay.subarray(0, -1)), name)
    const other = Buffer.from(replay)
    other[6] ^= 1
    assert.throws(() => verify_replay(other), name)
}

const maps = new Set()
const arenas = new Set(['tdm', 'ctf', 'competitive', 'lives', 'royale', 'economy'])
for (const name of recordings(folder)) {
    const match = /^([a-z]+|\d+)-([0-9a-f]{64})\.obr$/.exec(name)
    assert.ok(match, 'Unexpected crossplay recording ' + name)
    const [, map, hash] = match
    if (!/^\d+$/.test(map)) {
        assert.ok(arenas.delete(map), 'Duplicate or unexpected mode ' + map)
        verify(folder, name, hash, 'OBRA')
        console.log('Verified every tick in ' + map)
        continue
    }
    assert.ok(!maps.has(map), 'Multiple recordings for map ' + map)
    verify(folder, name, hash, 'OBRP')
    maps.add(map)
    console.log('Verified every tick on map ' + map)
}
assert.equal(maps.size, 6, 'Expected one recording per built-in map')
assert.equal(arenas.size, 0, 'Missing modes ' + [...arenas].join(', '))
if (touch) {
    const captures = recordings(touch)
    for (const name of captures) {
        const match = /^([0-9a-f]{64})\.obr$/.exec(name)
        assert.ok(match, 'Unexpected touch recording ' + name)
        verify(touch, name, match[1], 'OBRA')
    }
    const label = captures.length === 1 ? 'recording' : 'recordings'
    console.log(`Verified every tick in ${captures.length} native touch ${label}`)
}
const id = Buffer.from(simulation_id()).toString('hex')
const trace = process.env.BULANCI_CROSSPLAY_TRACE
if (trace) assert.equal(id, readFileSync(trace, 'utf8').trim().split(':')[0])
console.log('Simulation ' + id)
