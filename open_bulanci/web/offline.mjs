function request(worker, action) {
    return new Promise(resolve => {
        const { port1, port2 } = new MessageChannel()
        const finish = ready => {
            clearTimeout(timeout)
            port1.close()
            resolve(ready)
        }
        const timeout = setTimeout(() => finish(false), action === 'save' ? 120000 : 5000)
        port1.onmessage = event => finish(event.data)
        worker.postMessage(action, [port2])
    })
}

export async function offerOfflineCopy(panel) {
    if (!window.isSecureContext || !navigator.serviceWorker || !window.caches) return
    const scope = new URL('./', location.href).href
    const script = new URL('offline-worker.js', scope).href
    const prefix = 'open-bulanci:' + scope + '#'
    const button = panel.querySelector('button')
    const status = panel.querySelector('output')
    const service = navigator.serviceWorker
    let registration = await service.getRegistration(scope)
    if (registration?.scope !== scope) registration = undefined
    if (registration && [registration.active, registration.waiting, registration.installing]
        .some(worker => worker && worker.scriptURL !== script)) return
    let saved = registration?.active && await request(registration.active, 'check')

    function display(message) {
        button.disabled = Boolean(registration?.installing)
        button.textContent = saved ? 'Remove download' : 'Save offline'
        status.textContent = message || (saved ? 'Available offline' : 'Play without a connection')
    }

    function track() {
        const worker = registration?.installing || registration?.waiting
        if (!worker) return display()
        function refresh() {
            if (worker.state === 'redundant') {
                display(saved ? 'Update failed. Kept the previous version.' : 'Download failed. Try again online.')
            } else if (worker.state === 'activated') {
                saved = true
                display()
            } else if (worker.state === 'installed' && registration?.active) {
                display('Update ready. Close all game tabs to use it.')
            } else {
                button.disabled = true
                status.textContent = saved ? 'Updating…' : 'Downloading…'
            }
        }
        worker.addEventListener('statechange', refresh)
        refresh()
    }

    function watch() {
        registration?.addEventListener('updatefound', track)
        track()
    }

    button.addEventListener('click', async () => {
        button.disabled = true
        try {
            if (saved) {
                await registration.unregister()
                registration = undefined
                for (const key of await caches.keys()) {
                    if (key.startsWith(prefix)) await caches.delete(key)
                }
                saved = false
                display()
            } else {
                status.textContent = 'Downloading…'
                registration = await service.register(script, { scope, updateViaCache: 'none' })
                if (!registration.installing && !registration.waiting && registration.active) {
                    const active = registration.active
                    saved = await request(active, 'check') || await request(active, 'save')
                    if (!saved) return display('Download failed. Try again online.')
                }
                watch()
            }
        } catch {
            display('Could not change offline storage.')
        }
    })
    watch()
    panel.hidden = false
}
