// Loaded after display_training.js. Place and replace the pickups on the game
// thread and let the normal scheduler advance the animations between draws.
const method = (name, ...types) => new NativeFunction(at(name), 'void', ['pointer', ...types],
                                                     {abi: 'thiscall', traps: 'none'});
const remove = method('remove', 'uint8');
const place = method('place', 'uint8', 'uint8', 'pointer');
const bonus = method('bonus', 'pointer');
const point = Memory.alloc(8);
function xy(x, y) {
    point.writeS32(x);
    point.add(4).writeS32(y);
    return point;
}

let arena, ammo, stage = 0, until = 0;
Interceptor.attach(at('world'), {onEnter() { arena = this.context.ecx; }});
Interceptor.attach(at('counter'), {onEnter() {
    const p = this.context.ecx;
    if (p.add(0x79).readU8() === 5 && !p.add(0x7a).readU8())
        ammo = p.add(0x78).readU8();
}});
Interceptor.attach(at('body'), {onEnter() {
    if (!frames || stage === 3 || tick < until) return;
    until = tick + 400;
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
}});
Interceptor.attach(at('unlock'), {onEnter() {
    if (capture) capture.state.pickups = {stage, ammo};
}});
Interceptor.flush();
