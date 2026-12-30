{
let page = null;
Interceptor.attach(at("loadHistory"), {
    onEnter(args) {
        page = {event: "page", index: args[0].toInt32(), frame: frames, exports: [], children: 0,
            labels: 0, boxes: 0, images: 0, movies: 0, colors: 0};
    },
    onLeave() {
        send(page);
        page = null;
    }
});
Interceptor.attach(at("callExport"), {
    onEnter(args) {
        if (!page) return;
        const count = args[1].toInt32();
        page.exports.push([args[0].toInt32(), count, count === 1 ? args[2].readS32() : null]);
    }
});
for (const name of ["children", "labels", "boxes", "images", "movies", "colors"]) {
    Interceptor.attach(at(name), {
        onEnter() { if (page) page[name]++; }
    });
}
Interceptor.flush();
}
