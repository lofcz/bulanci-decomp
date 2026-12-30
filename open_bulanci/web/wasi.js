const BADF = 8;
const INVAL = 28;
const NOTSUP = 58;
const SPIPE = 70;
const CHARACTER_DEVICE = 2;
const FD_WRITE = 1n << 6n;

export function createWasi(memory) {
    const view = () => new DataView(memory().buffer);
    const outputs = new Map([
        [1, { decoder: new TextDecoder(), log: console.log }],
        [2, { decoder: new TextDecoder(), log: console.error }],
    ]);

    return {
        environ_sizes_get(count, size) {
            const data = view();
            data.setUint32(count, 0, true);
            data.setUint32(size, 0, true);
            return 0;
        },

        environ_get() {
            return 0;
        },

        clock_time_get(clock, precision, result) {
            if (clock !== 0 && clock !== 1) return INVAL;
            const ns = clock === 0
                ? BigInt(Date.now()) * 1_000_000n
                : BigInt(Math.floor(performance.now() * 1_000_000));
            view().setBigUint64(result, ns, true);
            return 0;
        },

        fd_fdstat_get(fd, result) {
            if (!outputs.has(fd)) return BADF;
            const data = view();
            data.setUint8(result, CHARACTER_DEVICE);
            data.setUint16(result + 2, 0, true);
            data.setBigUint64(result + 8, FD_WRITE, true);
            data.setBigUint64(result + 16, 0n, true);
            return 0;
        },

        fd_write(fd, vectors, count, written) {
            const output = outputs.get(fd);
            if (!output) return BADF;
            const data = view();
            let text = "";
            let bytes = 0;
            for (let i = 0; i < count; i++) {
                const offset = data.getUint32(vectors + i * 8, true);
                const length = data.getUint32(vectors + i * 8 + 4, true);
                text += output.decoder.decode(new Uint8Array(data.buffer, offset, length), {stream: true});
                bytes += length;
            }
            data.setUint32(written, bytes, true);
            if (text) output.log(text.replace(/\n$/, ""));
            return 0;
        },

        fd_close(fd) {
            const output = outputs.get(fd);
            if (!output) return BADF;
            const tail = output.decoder.decode();
            if (tail) output.log(tail);
            outputs.delete(fd);
            return 0;
        },

        fd_seek(fd) {
            return outputs.has(fd) ? SPIPE : BADF;
        },

        poll_oneoff() {
            return NOTSUP;
        },

        proc_exit(code) {
            throw new WebAssembly.RuntimeError("WASI process exited with status " + code);
        }
    };
}
