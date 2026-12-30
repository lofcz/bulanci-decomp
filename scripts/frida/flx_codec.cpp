// x86 FLX comparison. Game and rebuilt instances have independent stream
// positions, decoded buffers, subscriber lists and rendering destinations.
#include "CDSFlxFile.h"
#include "CDSEasyMemStream.h"
#include "ODSImage.h"
#include "image_probe.h"
#include <stdio.h>

namespace {
    struct Stats {
        uint decoded, dirty, moves, regions, hints, seeks, current;
    };

    // Both executables are checked against the same DLL in process. Retain the
    // game side of every frame for a separate, direct comparison between PEs.
    struct Recording {
        FILE* file;
        Recording() : file(fopen("playback.bin", "ab")) {
            if (!file) throw 3;
        }
        ~Recording() { fclose(file); }
        void Write(const void* bytes, uint size) {
            if (fwrite(bytes, 1, size, file) != size) throw 4;
        }
    };

    struct SwitchTrace {
        IDSImage* from;
        IDSImage* to;
        int used;
        int calls[32];
    };

    struct SwitchObserver : ODSImage {
        SwitchTrace* trace;
        SwitchObserver* first;
        void OnDirty(IDSImage*, const RECT*, uint) { throw 1; }
        void OnTrackSwitch(IDSImage* image, IDSImage* replacement) {
            if (trace->from != image || trace->to != replacement || trace->used >= 32)
                throw 2;
            trace->calls[trace->used++] = this - first;
            if (trace->used == 1) {
                // Move this observer to the replacement. Remove another pending
                // observer and grow the old list past its original capacity.
                image->Unsubscribe(this);
                replacement->Subscribe(this);
                image->Unsubscribe(first);
                for (int i = 8; i < 18; ++i)
                    image->Subscribe(first + i);
            }
        }
    };

    void Switch(bool original, IDSImage* from, IDSImage* to, SwitchTrace& trace) {
        trace.from = from;
        trace.to = to;
        if (original) {
            typedef void (__thiscall *Notify)(IDSImage*, IDSImage*);
            Original<Notify>(0x4370b0)(from, to);
        } else {
            from->NotifySubscribersOnTrackSwitch(to);
        }
    }

    void TrackSwitches(bool original, SwitchTrace& trace) {
        SwitchObserver listeners[18];
        CDSImage from(IDSImage::Point(1, 1), CDSRasterBlit::RGB565, false);
        CDSImage to(IDSImage::Point(2, 1), CDSRasterBlit::RGB565, false);
        trace.used = 0;
        Switch(original, &from, &to, trace);
        for (int i = 0; i < 18; ++i) {
            listeners[i].first = listeners;
            listeners[i].trace = &trace;
            if (i < 8)
                from.Subscribe(listeners + i);
        }
        Switch(original, &from, &to, trace);
        Switch(original, &from, &to, trace);
        Switch(original, &to, &from, trace);
    }

    // Compare the order and complete arguments of every subscriber call.
    struct Observer : ODSImage {
        Stats* stats;
        IDSVideoSource::CursorHandle* cursor;
        IDSVideoSource::CursorHandle seek;
        uint used;
        int values[512];

        explicit Observer(Stats* totals) : stats(totals), cursor(0), seek(0), used(0) {}
        void Record(int value) {
            if (used == sizeof(values) / sizeof(values[0])) throw 1;
            values[used++] = value;
        }
        void OnDirty(IDSImage*, const RECT* area, uint flags) {
            if (stats) ++stats->dirty;
            Record(1);
            Record(area->left); Record(area->top); Record(area->right); Record(area->bottom);
            Record(flags);
            if (cursor) {
                if (stats) ++stats->seeks;
                *cursor = seek;
            }
        }
        void OnMove(IDSImage*, const IDSImage::Point* movement) {
            if (stats) ++stats->moves;
            Record(2);
            Record(movement->x); Record(movement->y);
        }
        void OnTrackSwitch(IDSImage*, IDSImage*) { throw 2; }
        void OnRegions(IDSImage*, int count, const IDSImage::Region* regions) {
            if (stats) ++stats->regions;
            Record(3);
            Record(count);
            for (int i = 0; i < count; ++i) {
                Record(regions[i].id);
                Record(regions[i].position.x);
                Record(regions[i].position.y);
            }
        }
        void OnFrameMarker(IDSImage*, ushort marker) {
            if (stats) ++stats->hints;
            Record(4);
            Record(marker);
        }
        bool Same(const Observer& other) const {
            return used == other.used && !memcmp(values, other.values, used * sizeof(int));
        }
    };

    typedef void* (__cdecl *Factory)();

    // Use real game memory streams for both readers. Include a prefix so
    // seeking relative to the body is distinguishable from absolute seeking.
    IDSStream* CreateStream(const uchar* bytes, uint size) {
        typedef void (__thiscall *Init)(CDSEasyMemStream*, int, int);
        CDSEasyMemStream* memory = static_cast<CDSEasyMemStream*>(Original<Factory>(0x430c50)());
        Original<Init>(0x430d60)(memory, size + 7, 0);
        IDSStream* stream = memory;
        stream->WriteBytes(bytes, 7);
        stream->WriteBytes(bytes, size);
        stream->Seek(7, IDSStream::SeekFromStart);
        return stream;
    }

    struct Playback {
        CDSStreamRef stream;
        CDSReference<IDSVideoSource> source;
        Observer observer;
        CDSImage::RasterRef image;
        IDSVideoSource::CursorHandle cursor;

        Playback(const uchar* bytes, uint size, bool original, Stats* stats)
            : stream(CreateStream(bytes, size)), observer(stats) {
            CDSFlxFile* file = static_cast<CDSFlxFile*>(original
                ? Original<Factory>(0x432a50)() : CDSFlxFile::CreateObject());
            source = file;
            IDSStreamable* resource = file;
            resource->Deserialize(stream);
            image = source->CreateFrameImage();
            cursor = source->CreateCursor();
            memset(image->pixels.get(), 0x31, image->ComputeBufferSize(false));
            if (original) {
                typedef int (__thiscall *Insert)(CDynPtrArray*, void*, CDynPtrArray::Compare, bool);
                Original<Insert>(0x407e20)(&image->subscribers, &observer, 0, true);
            } else {
                image->Subscribe(&observer);
            }
        }
        ~Playback() { source->ReleaseCursor(cursor); }
        void Decode(uint index, uint frames, IDSVideoSource::CursorHandle second) {
            observer.used = 0;
            if (index == frames + 1) {
                source->ResetCursor(cursor, image);
                if (second) {
                    observer.cursor = &cursor;
                    observer.seek = second;
                }
            }
            source->DecodeFrame(cursor, image);
        }
    };

    bool BordersUntouched(CDSImage& image, const RECT& area) {
        const uchar* row = image.pixels.get();
        for (int y = 0; y < image.dimensions.y; ++y, row += image.stride) {
            const int end = y >= area.top && y < area.bottom ? area.left * 2 : image.stride;
            for (int i = 0; i < end; ++i)
                if (row[i] != 0x39) return false;
            for (int i = area.right * 2; i < image.stride; ++i)
                if (row[i] != 0x39) return false;
        }
        return true;
    }

    int Compare(const uchar* bytes, uint size, uint frames, int mode, uchar* sample, uint pitch,
                Stats* stats, Recording& trace) {
        Playback game(bytes, size, true, 0), test(bytes, size, false, stats);
        IDSImage* a = game.image;
        IDSImage* b = test.image;
        if (a->dimensions != b->dimensions || a->format != b->format || a->stride != b->stride ||
                a->colorCount != b->colorCount || a->colorKey != b->colorKey ||
                game.source->format.durationMs != test.source->format.durationMs ||
                game.source->format.frameCount != test.source->format.frameCount ||
                test.source->format.frameCount + 1 != frames)
            return -1;
        int width = a->dimensions.x, height = a->dimensions.y;
        IDSImage::Point dimensions(width + 4, height + 4);
        CDSImage expected(dimensions, CDSRasterBlit::RGB565, false);
        CDSImage rebuilt(dimensions, CDSRasterBlit::RGB565, false);
        CDSRect bounds(2, 2, 2 + width, 2 + height);
        const int shape[] = {width, height, a->format, a->stride, a->colorCount, a->colorKey};
        trace.Write(shape, sizeof(shape));
        typedef void (__thiscall *Blit)(IDSImage*, const RECT*, IDSImage*, const RECT*, const IDSImage::BlitOptions*);
        IDSVideoSource::CursorHandle second = 0;
        for (uint i = 0; i < frames + 2; ++i) {
            stats->current = i;
            if ((mode == 1 && i == 0) || (mode == 2 && i == frames / 2)) {
                game.source->CloseStream();
                test.source->CloseStream();
            }
            if (i == 2 && frames > 2)
                second = game.cursor;
            game.Decode(i, frames, second);
            test.Decode(i, frames, second);
            const LONGLONG position = game.stream->TellPosition();
            if (game.cursor != test.cursor || position != test.stream->TellPosition())
                return -2;
            if (!game.observer.Same(test.observer)) return -3;
            if (a->opacity != b->opacity || memcmp(a->pixels.get(), b->pixels.get(), a->ComputeBufferSize(false)))
                return -4;
            if (!!a->mask.get() != !!b->mask.get() ||
                    (a->mask.get() && memcmp(a->mask.get(), b->mask.get(), a->GetMaskSize())))
                return -5;
            int length = expected.ComputeBufferSize(false);
            memset(expected.pixels.get(), 0x39, length);
            memset(rebuilt.pixels.get(), 0x39, length);
            Original<Blit>(0x4368d0)(&expected, &bounds, a, 0, 0);
            rebuilt.BlitDispatch(&bounds, b, 0, 0);
            if (memcmp(expected.pixels.get(), rebuilt.pixels.get(), length)) return -6;
            if (!BordersUntouched(expected, bounds)) return -10;
            const uint state[] = {game.source->format.durationMs, game.source->format.frameCount, game.cursor,
                a->opacity, game.observer.used, a->mask.get() ? a->GetMaskSize() : 0};
            trace.Write(state, sizeof(state));
            trace.Write(&position, sizeof(position));
            trace.Write(game.observer.values, game.observer.used * sizeof(int));
            trace.Write(a->pixels.get(), a->ComputeBufferSize(false));
            if (a->mask.get()) trace.Write(a->mask.get(), a->GetMaskSize());
            trace.Write(expected.pixels.get(), length);
            ++stats->decoded;
            if (!mode && i == frames / 2) {
                for (int y = 0; y < height; ++y)
                    memcpy(sample + y * pitch, expected.pixels.get() + (y + 2) * expected.stride + 4, width * 2);
            }
        }
        return 0;
    }
}

extern "C" __declspec(dllexport) int __cdecl CompareSwitches(uchar* base) {
    BindGame(base);
    try {
        SwitchTrace expected, actual;
        TrackSwitches(true, expected);
        TrackSwitches(false, actual);
        if (expected.used != actual.used || memcmp(expected.calls, actual.calls, expected.used * sizeof(int)))
            return -1;
        return actual.used;
    } catch (...) {
        return -2;
    }
}

extern "C" __declspec(dllexport) int __cdecl Replay(uchar* base, const uchar* bytes, uint size,
        uint frames, uchar* sample, uint pitch, Stats* stats) {
    BindGame(base);
    try {
        Recording trace;
        for (int mode = 0; mode < 3; ++mode) {
            int status = Compare(bytes, size, frames, mode, sample, pitch, stats, trace);
            if (status) return status;
        }
        return fflush(trace.file) ? -9 : 0;
    } catch (CDSException* error) {
        error->ReleaseObject();
        return -7;
    } catch (...) {
        return -8;
    }
}
