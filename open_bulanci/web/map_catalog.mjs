const fileStamp = file => JSON.stringify([file.webkitRelativePath || file.name, file.size, file.lastModified])

export function updateMapCache(storage, file, entry) {
    const saved = JSON.parse(storage.getItem('bulanci.maps'))
    const stamp = fileStamp(file)
    const index = saved?.entries?.findIndex(([key]) => key === stamp)
    if (index == null || index < 0) return
    if (entry) saved.entries[index][1] = entry
    else saved.entries.splice(index, 1)
    storage.setItem('bulanci.maps', JSON.stringify(saved))
}

const MAX_WORKERS = 4
const FILE_BUDGET = 32 * 1024 * 1024

function readMap(worker, file, module) {
    return new Promise((resolve, reject) => {
        worker.onmessage = event => resolve(event.data)
        worker.onerror = event => {
            event.preventDefault()
            reject(event.error ?? event.message)
        }
        worker.onmessageerror = reject
        worker.postMessage({ file, module })
    })
}

async function scanMaps(jobs, compiled, progress) {
    const pending = jobs.filter(job => !job.error && typeof job.entry !== 'string')
    if (!compiled || !globalThis.Worker || pending.length < 2) return 0
    const largest = pending.reduce((size, job) => Math.max(size, job.file.size), 1)
    const cores = Math.max(1, (navigator.hardwareConcurrency || 2) - 1)
    const parallel = Math.min(MAX_WORKERS, pending.length, cores, Math.max(1, Math.floor(FILE_BUDGET / largest)))
    let next = 0
    let completed = 0
    async function run() {
        let worker
        try {
            worker = new Worker(new URL('./map_worker.mjs', import.meta.url), { type: 'module' })
            let module = compiled
            while (next < pending.length) {
                const job = pending[next++]
                const result = await readMap(worker, job.file, module)
                module = undefined
                job.entry = result.entry
                job.error = result.error
                job.scanned = true
                progress(completed++, job.file)
            }
        } catch (error) {
            console.warn('Using the main thread for remaining maps', error)
        } finally {
            worker?.terminate()
        }
    }
    await Promise.all(Array.from({length: parallel}, run))
    return completed
}

export async function indexMaps(catalog, files, previous, requested, progress, compiled) {
    const maxFileSize = catalog.max_file_size?.() ?? Infinity
    const counts = new Map()
    const stamps = files.map(file => {
        const stamp = fileStamp(file)
        counts.set(stamp, (counts.get(stamp) || 0) + 1)
        return stamp
    })
    const jobs = files.map((file, index) => {
        const stamp = stamps[index]
        const unique = counts.get(stamp) === 1
        const explicit = requested?.toLowerCase() === file.name.toLowerCase()
        if (file.size > maxFileSize) return { file, explicit, error:'Archive too large' }
        const entry = unique && !explicit ? previous.get(stamp) : null
        return { file, stamp, unique, explicit, entry }
    })
    let completed = await scanMaps(jobs, compiled, progress)
    const entries = []
    for (const job of jobs) {
        const { file, stamp, unique, explicit } = job
        if (!job.scanned) progress(completed++, file)
        try {
            if (job.error) throw new Error(job.error)
            let entry = job.entry
            if (typeof entry !== 'string' || !catalog.restore(file, entry)) {
                entry = catalog.add(file, new Uint8Array(await file.arrayBuffer()))
            }
            if (unique) entries.push([stamp, entry])
        } catch (error) {
            if (explicit) throw new Error(`${file.name} could not be loaded. ${error}`)
            console.warn('Skipped map', file.name, error)
        }
    }
    return entries
}
