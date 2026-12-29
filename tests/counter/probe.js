// Exercise the first real score counter drawn by the training panel.
const at = va => Process.mainModule.base.add(va - 0x400000);
const method = {abi: 'thiscall', traps: 'none'};
const setValue = new NativeFunction(at(0x427100), 'void', ['pointer', 'int', 'uint8'], method);
const invalidate = new NativeFunction(at(0x42ca30), 'void', ['pointer', 'pointer', 'uint8'], method);
const plan = [[123, 0], [-123, 0], [999, 0], [1000, 1], [999, 1], [0, 0]];
let menu = false, training = false, counter = null;
let phase = -1, advance = true, painted = false, previous = '';

// A late frame can run several 100 ms digit updates before one presentation.
// Give the scheduler identical inputs for every frame of the score sequence.
const clock = at(0x4b3bd8);
let tick;
Interceptor.attach(at(0x42e790), {
    onEnter() {
        if (phase >= 0 && tick === undefined) tick = clock.readU32();
    },
    onLeave() {
        if (tick !== undefined) clock.writeU32(tick += 20);
    }
});

Interceptor.attach(at(0x424610), {onEnter() {
    if (!menu) {
        menu = true;
        send('menu');
    }
}});
Interceptor.attach(at(0x41ff90), {onLeave() {
    training = true;
    send('arena');
}});
Interceptor.attach(at(0x427740), {onEnter() {
    if (!training) return;
    if (!counter) {
        counter = this.context.ecx;
        send('started');
    }
    if (counter.equals(this.context.ecx)) painted = true;
}});

// Change the score at FrameBody entry, before the retail scheduler and redraw.
Interceptor.attach(at(0x42bda0), {onEnter() {
    if (!advance || !counter) return;
    advance = painted = false;
    if (++phase === plan.length) {
        send('complete');
        return;
    }
    setValue(counter, ...plan[phase]);
    invalidate(counter, ptr(0), 0);
}});

// Only sample completed RenderFrame presentations following a counter repaint.
Interceptor.attach(at(0x429930), {onEnter() {
    if (!painted || phase < 0 || phase >= plan.length || !this.returnAddress.equals(at(0x42bd0a))) return;
    painted = false;
    const image = this.context.ecx.add(4);
    if (image.add(4).readS32() !== 800 || image.add(8).readS32() !== 600 || image.add(16).readS32() !== 1600)
        throw Error('Expected 800x600 RGB565 presentation');
    const box = [0x30, 0x34, 0x38, 0x3c].map(i => counter.add(i).readS32());
    const value = counter.add(0x8c).readS32();
    const offsets = [0x90, 0x94, 0x98].map(i => counter.add(i).readS32());
    if (value !== plan[phase][0]) throw Error('Score changed unexpectedly: ' + value);
    const key = [phase, ...offsets].join(',');
    if (key !== previous) {
        previous = key;
        send({box, value, offsets}, image.add(28).readPointer().readByteArray(960000));
    }
    advance = offsets.every((v, i) => v === counter.add(0x9c + 4*i).readS32());
}});
