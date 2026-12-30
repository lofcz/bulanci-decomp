export async function indexMaps(catalog, files, previous, requested, progress) {
    const counts = new Map()
    const stamps = files.map(file => {
        const stamp = JSON.stringify([file.webkitRelativePath || file.name, file.size, file.lastModified])
        counts.set(stamp, (counts.get(stamp) || 0) + 1)
        return stamp
    })
    const entries = []
    for (const [index, file] of files.entries()) {
        progress(index, file)
        const stamp = stamps[index]
        const unique = counts.get(stamp) === 1
        const explicit = requested?.toLowerCase() === file.name.toLowerCase()
        try {
            let entry = unique && !explicit ? previous.get(stamp) : null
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
