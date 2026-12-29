// Compare retail and rebuilt IDSImage::BlitDispatch on the same live image.
// The game keeps ownership of both images and their clipped rectangles.
function run(actors) {
    const base = Process.mainModule.base;
    const counts = {}, changed = {};
    let buttons = 0, capture = null, thread = null, rendered = false;
    const training = scenario === 'training';
    const dll = scenario === 'original' ? null : Module.load(dllPath);
    let active = false;
    if (dll) {
        const dispatch = new NativeFunction(dll.getExportByName('BlitImage'), 'void',
            ['pointer','pointer','pointer','pointer','pointer'], 'mscdecl');
        // Compare whole planes, including untouched rows, row padding and the palette.
        const compare = new NativeFunction(Process.getModuleByName('msvcrt.dll')
            .getExportByName('memcmp'), 'int', ['pointer','pointer','uint'], 'mscdecl');
        Interceptor.attach(base.add(0x368d0), {
            onEnter(args) {
                if (!active || this.threadId !== thread) return;
                const image = this.context.ecx;
                const height = image.add(8).readS32();
                const stride = image.add(16).readS32();
                const data = image.add(28).readPointer();
                const entries = image.add(52).readS32();
                const palette = entries > 0 && entries <= 256 ? entries * 4 : 0;
                if (data.isNull() || height <= 0 || !stride || (stride < 0 && palette))
                    throw Error('Unexpected image layout');
                this.size = Math.abs(stride) * height + palette;
                this.start = data.add(Math.min(0, (height - 1) * stride));
                this.before = Memory.alloc(this.size);
                Memory.copy(this.before, this.start, this.size);
                this.caller = this.returnAddress.sub(base).toString();
                this.params = [image, args[0], args[1], args[2], args[3]];
            },
            onLeave() {
                if (!this.params) return;
                const expected = Memory.alloc(this.size);
                Memory.copy(expected, this.start, this.size);
                if (compare(expected, this.before, this.size))
                    changed[this.caller] = (changed[this.caller] || 0) + 1;
                Memory.copy(this.start, this.before, this.size);
                try {
                    dispatch(...this.params);
                    if (compare(this.start, expected, this.size))
                        throw Error('Image differs at caller ' + this.caller);
                    counts[this.caller] = (counts[this.caller] || 0) + 1;
                } catch (error) {
                    Memory.copy(this.start, expected, this.size);
                    send({type:'failure', error:String(error)});
                }
            }
        });
        Interceptor.attach(base.add(0x2bc00), {
            onEnter() {
                if (!capture) {
                    thread = this.threadId;
                    active = true;
                }
            }
        });
        if (training) {
            Interceptor.attach(base.add(0x17640), {
                onEnter() { if (active) rendered = true; }
            });
        }
    }

    if (!training) Interceptor.attach(base.add(0x56b0), { onLeave() { ++buttons; } });
    Interceptor.attach(base.add(0x29930), {
        onEnter() {
            if (capture || !this.returnAddress.equals(base.add(0x2bd0a))) return;
            if (training ? !rendered : !buttons) return;
            const buffer = this.context.ecx;
            const menu = buffer.sub(0x7c).add(0x280).readPointer();
            if (!training && (menu.isNull() || !menu.readPointer().equals(base.add(0x836b4)))) return;
            if (buffer.add(8).readS32() !== 800 || buffer.add(12).readS32() !== 600 ||
                buffer.add(16).readS32() !== 4 || buffer.add(20).readS32() !== 1600)
                throw Error('Expected 800 by 600 RGB565');
            active = false;
            capture = buffer.add(32).readPointer().readByteArray(960000);
            thread = this.threadId;
        }
    });
    // HRESULT just after the DirectDraw blit in the windowed presentation path.
    Interceptor.attach(base.add(0x2bb58), {
        onEnter() {
            if (!capture || thread !== this.threadId) return;
            const hr = this.context.eax.toInt32();
            // Return offsets in CBulanek::Render and CButton::Render.
            const calls = training ? ['0x177d0', '0x17817', '0x17866', '0x178bc'] : ['0x5732'];
            if (hr < 0 || (dll && !calls.some(site => changed[site])))
                throw Error('Frame comparison or presentation failed');
            send({type:'result', buttons, actors, counts, changed, hr}, capture);
            capture = null;
            thread = null;
        }
    });
}
// Defer the DLL and comparison hooks until the arena is actually rendering.
if (scenario === 'training') {
    let ready = false, actors = 0;
    Interceptor.attach(Process.mainModule.base.add(0x24610), {
        onEnter() {
            if (!ready) send({type:'menu'});
            ready = true;
        }
    });
    const enterArena = Interceptor.attach(Process.mainModule.base.add(0x17640), {
        onEnter() {
            if (actors === 0) send({type:"progress", step:"Actor rendered"});
            if (++actors === 20) {
                enterArena.detach();
                setImmediate(() => run(actors));
            }
        }
    });
    Interceptor.flush();
}
