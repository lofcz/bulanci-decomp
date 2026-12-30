const DATABASE = 'Open Bulanci'
const STORE = 'matches'
const LAST = 'last'
const ARENA = 'arena'

function open() {
    return new Promise((resolve, reject) => {
        const request = indexedDB.open(DATABASE, 1)
        request.onupgradeneeded = () => request.result.createObjectStore(STORE)
        request.onblocked = () => {
            request.onsuccess = () => request.result.close()
            reject(new Error('Replay storage is busy'))
        }
        request.onerror = () => reject(request.error)
        request.onsuccess = () => resolve(request.result)
    })
}

async function transaction(mode, action) {
    const db = await open()
    try {
        return await new Promise((resolve, reject) => {
            const tx = db.transaction(STORE, mode)
            const request = action(tx.objectStore(STORE))
            tx.oncomplete = () => resolve(request.result)
            tx.onabort = () => reject(tx.error)
        })
    } finally {
        db.close()
    }
}

export async function readLastMatch(arena = false) {
    try {
        const bytes = await transaction('readonly', store => store.get(arena ? ARENA : LAST))
        return bytes instanceof Uint8Array ? bytes : undefined
    } catch {
        return undefined
    }
}

export function saveLastMatch(bytes) {
    const key = String.fromCharCode(...bytes.subarray(0, 4)) === 'OBRA' ? ARENA : LAST
    return transaction('readwrite', store => store.put(bytes, key))
}
