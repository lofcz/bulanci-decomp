{
const actions = new Map(config.clicks.map(([frame, message]) => [frame, message]));
Interceptor.attach(at("connect"), {
    onEnter() {
        send({failure: "offline color replay unexpectedly reached DirectPlay"});
        recv("stop", () => {}).wait();
    }
});
Interceptor.attach(at("body"), {
    onLeave() {
        if (!actions.has(frames)) return;
        const message = actions.get(frames);
        actions.delete(frames);
        const [x, y] = config.positions[frames - 1];
        deliver(at("window").readPointer(), message, message === 0x201 ? 1 : 0, (y << 16) | x);
    }
});
Interceptor.attach(at("palette"), {
    onEnter(args) {
        this.pixels = args[0];
        this.index = args[1].toInt32();
    },
    onLeave() {
        const entries = Array.from(new Uint32Array(this.pixels.readByteArray(256 * 4)));
        send({event: "palette", frame: frames, index: this.index, entries});
    }
});
Interceptor.flush();
}
