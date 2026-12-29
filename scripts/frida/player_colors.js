{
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
