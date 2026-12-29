// Drive placement on the game thread before rendering. Read pixels at presentation.
const at = va => Process.mainModule.base.add(address[va] - 0x400000);
const hook = (va, onEnter) => Interceptor.attach(at(va), {onEnter});
const method = (va, ...types) => new NativeFunction(at(va), 'void', ['pointer', ...types],
                                                   {abi: 'thiscall', traps: 'none'});
const remove = method(0x41a0c0, 'uint8');
const place = method(0x41d280, 'uint8', 'uint8', 'pointer');
const bonus = method(0x41d2c0, 'pointer');
const point = Memory.alloc(8);
function xy(x, y) {
    point.writeS32(x);
    point.add(4).writeS32(y);
    return point;
}

let seen, menu = false, arena, ammo, stage = 0, pending = false, until = 0;
hook(0x424610, function () {
    if (!menu) send('menu');
    menu = true;
});
hook(0x4477df, args => { args[0] = ptr(149); });
hook(0x41ff90, function () { arena = this.context.ecx; });
hook(0x426e10, function () {
    const p = this.context.ecx;
    if (p.add(0x79).readU8() === 5 && !p.add(0x7a).readU8())
        ammo = p.add(0x78).readU8();
});
hook(0x42bda0, function () {
    if (!pending) return;
    pending = false;
    until = Date.now() + 400;
    switch (++stage) {
    case 1:
        place(arena, 2, 101, xy(310, 220));
        bonus(arena, xy(180, 240));
        break;
    case 2:
        place(arena, 4, 101, xy(330, 320));
        bonus(arena, xy(140, 310));
        break;
    case 3:
        remove(arena, 100);
        remove(arena, 101);
        break;
    }
});
hook(0x429930, function () {
    if (!arena || ammo === undefined || !this.returnAddress.equals(at(0x42bc00).add(0x10a))) return;
    const pixels = this.context.ecx.add(32).readPointer();
    if (stage < 4 && !pending && Date.now() >= until) {
        send('world' + stage, pixels.readByteArray(800 * 600 * 2));
        pending = true;
    }
    if (ammo >= 3 && ammo <= 5 && (!seen || ammo !== seen)) {
        send('ammo' + ammo, pixels.readByteArray(800 * 600 * 2));
        seen = ammo;
    }
});
