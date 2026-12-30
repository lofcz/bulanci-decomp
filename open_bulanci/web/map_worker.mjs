import { initSync, MapCatalog } from './bulanci_client.js'

self.onmessage = ({ data: { module, file } }) => {
    if (module) initSync({ module })
    index(file)
}

async function index(file) {
    const catalog = new MapCatalog()
    try {
        const bytes = new Uint8Array(await file.arrayBuffer())
        self.postMessage({ entry: catalog.add(file, bytes) })
    } catch (error) {
        self.postMessage({ error: String(error) })
    } finally {
        catalog.free()
    }
}
