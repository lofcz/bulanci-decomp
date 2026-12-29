#include "CGunMouse.h"
#include "CDSClassRegistry.h"
#include "CDSAllocator.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include <stdlib.h>
#include <new>

uint gunMouseTracks[3] = { 0x1010b, 0x1010a, 0x10109 };
enum { DotTrackCount = sizeof(gunMouseTracks) / sizeof(gunMouseTracks[0]) };

void CGunMouse::Deactivate() {
    active = false;
    player.TM_PauseAndStampClock();
}

void CGunMouse::OnMove(CDSImage::Raster*, const CDSImage::Point* delta) {
    if (hasPendingMove) {
        pendingOffset.x += delta->x;
        pendingOffset.y += delta->y;
    } else {
        pendingOffset.x = dotOffset.x + delta->x;
        pendingOffset.y = dotOffset.y + delta->y;
    }
    hasPendingMove = true;
}

void CGunMouseCoordQueue::Clear() {
    count = 0;
}

void CGunMouse::Activate() {
    dotOffset.Set(OriginX, OriginY);
    pendingOffset = dotOffset;
    lastSampleMs = elapsedMilliseconds;
    player.SetCurrentTrack(0, true);
    player.TM_Play(false);
    active = true;
    dotReady = false;
    trail.Clear();
}

void CGunMouse::OnFrameTime(CDSImage::Raster*, ushort time) {
    if (time == ODSImage::EndOfTrack) {
        player.SetCurrentTrack((rand() * DotTrackCount * TrackScale / (RAND_MAX + 1)) >> TrackFractionBits, true);
        if (active)
            player.TM_Play(false);
    }
}

bool CGunMouseCoordQueue::Push(const CDSImage::Point& point) {
    if (count < capacity) {
        int tail = head + count;
        if (tail >= capacity)
            tail -= capacity;
        points[tail] = point;
        ++count;
        return true;
    }
    return false;
}

bool CGunMouseCoordQueue::Pop(CDSImage::Point& point) {
    if (count) {
        const int index = head++;
        point = points[index];
        if (head == capacity)
            head = 0;
        --count;
        return true;
    }
    return false;
}

void CDSPointArray::Construct(CDSImage::Point* first, int size) {
    while (size--) {
        new (first) CDSImage::Point;
        ++first;
    }
}

void CGunMouse::Draw() {
    CDSApp* app = dsApp;
    cursor.Set(app->GetMousePosition());
    const IDSImage::Point screen(app->GetBounds().right, app->GetBounds().bottom);
    const IDSImage::Point& size = crosshair->dimensions;
    IDSImage* surface = app->GetBackBuffer();
    CDSRect crosshairArea;
    CDSRect row(0, cursor.y, screen.x, cursor.y + 1);
    CDSRect column(cursor.x, 0, cursor.x + 1, screen.y);
    SetCrosshairBounds(crosshairArea, size);

    if (!savedRow.GetColorPlane()) {
        savedRow.CDSImage_Allocate(screen.x, 1, app->GetDisplayFormat(), false, IDSImage::DefaultColorCount);
        savedColumn.CDSImage_Allocate(1, screen.y, app->GetDisplayFormat(), false, IDSImage::DefaultColorCount);
        savedCrosshair.CDSImage_Allocate(size.x, size.y, app->GetDisplayFormat(), false, IDSImage::DefaultColorCount);
    }

    if (lastSampleMs + SamplePeriodMs <= elapsedMilliseconds) {
        lastSampleMs += SamplePeriodMs;
        trail.Push(cursor);
    }
    if (trail.GetCount() == TrailLength) {
        if (!savedDot.GetColorPlane()) {
            const IDSImage::Point& frame = dotAnimation->dimensions;
            savedDot.CDSImage_Allocate(frame.x, frame.y, app->GetDisplayFormat(), false, IDSImage::DefaultColorCount);
        }
        trail.Pop(dotPosition);
        dotReady = true;
    }
    if (dotReady) {
        const IDSImage::Point& frame = dotAnimation->dimensions;
        CDSRect area(0, 0, 0, 0);
        SetDotOrigin(area, frame);
        const CDSRect::Corner& origin = area.TopLeft();
        area.SetCorner(origin.x + savedDot.dimensions.x, origin.y + savedDot.dimensions.y);
        savedDot.BlitDispatch(NULL, app->GetBackBuffer(), &area, NULL);
        app->GetBackBuffer()->BlitDispatch(&area, dotAnimation, NULL, NULL);
        app->CDSApp_AddDirtyRect(&area);
    }

    savedRow.BlitDispatch(NULL, app->GetBackBuffer(), &row, NULL);
    savedColumn.BlitDispatch(NULL, app->GetBackBuffer(), &column, NULL);
    savedCrosshair.BlitDispatch(NULL, app->GetBackBuffer(), &crosshairArea, NULL);
    surface->DrawHorizontalLine(row.left, row.top, crosshairArea.left, SightColor, SightOpacity);
    surface->DrawHorizontalLine(crosshairArea.right, row.top, row.right, SightColor, SightOpacity);
    surface->DrawVerticalLine(column.left, column.top, crosshairArea.top, SightColor, SightOpacity);
    surface->DrawVerticalLine(column.left, crosshairArea.bottom, column.bottom, SightColor, SightOpacity);
    surface->BlitDispatch(&crosshairArea, crosshair, NULL, NULL);
    app->CDSApp_AddDirtyRect(&row);
    app->CDSApp_AddDirtyRect(&column);
    app->CDSApp_AddDirtyRect(&crosshairArea);
}

void CGunMouse::Erase() {
    CDSApp* app = dsApp;
    const IDSImage::Point screen(app->GetBounds().right, app->GetBounds().bottom);
    const IDSImage::Point& size = crosshair->dimensions;
    CDSRect crosshairArea;
    CDSRect row(0, cursor.y, screen.x, cursor.y + 1);
    CDSRect column(cursor.x, 0, cursor.x + 1, screen.y);
    SetCrosshairBounds(crosshairArea, size);

    app->GetBackBuffer()->BlitDispatch(&row, &savedRow, NULL, NULL);
    app->GetBackBuffer()->BlitDispatch(&column, &savedColumn, NULL, NULL);
    app->GetBackBuffer()->BlitDispatch(&crosshairArea, &savedCrosshair, NULL, NULL);
    app->CDSApp_AddDirtyRect(&row);
    app->CDSApp_AddDirtyRect(&column);
    app->CDSApp_AddDirtyRect(&crosshairArea);

    if (dotReady) {
        const IDSImage::Point& frame = dotAnimation->dimensions;
        CDSRect area(0, 0, 0, 0);
        SetDotOrigin(area, frame);
        const CDSRect::Corner& origin = area.TopLeft();
        area.SetCorner(origin.x + savedDot.dimensions.x, origin.y + savedDot.dimensions.y);
        app->GetBackBuffer()->BlitDispatch(&area, &savedDot, NULL, NULL);
        app->CDSApp_AddDirtyRect(&area);
        dotOffset = pendingOffset;
        hasPendingMove = false;
    }
}

void CDSPointArray::Resize(int size) {
    if (size > capacity) {
        points = static_cast<CDSImage::Point*>(
            dsAllocator.Reallocate(points, size * sizeof(*points)));
        Construct(points + capacity, size - capacity);
        capacity = size;
    } else if (size < capacity) {
        points = static_cast<CDSImage::Point*>(
            dsAllocator.Reallocate(points, size * sizeof(*points)));
        capacity = size;
    }
}

bool CGunMouseCoordQueue::Reserve(int size) {
    if (count == 0) {
        Resize(size);
        head = 0;
        return true;
    }
    return false;
}

CGunMouse::~CGunMouse() {
    dotAnimation->Unsubscribe(this);
}

ClassRegEntry* CGunMouse::GetObjectClassTable() {
    return &gunMouseClass;
}

CGunMouse::CGunMouse() {
    trail.Reserve(TrailLength);
    lastSampleMs = elapsedMilliseconds;
    dotOffset.Set(OriginX, OriginY);
    pendingOffset = dotOffset;

    IDSStorage* resources = dsApp->resources;
    for (int i = 0; i < DotTrackCount; ++i) {
        CDSStreamReference<CDSFlxFile> track(
            static_cast<CDSFlxFile*>(resources->GetResource(gunMouseTracks[i], 0)));
        track->CloseStream();
        player.AddTrackSource(track);
    }

    player.SetStopFrame(1);
    player.SetCurrentTrack(0, true);
    dotAnimation = player.GetFrame();
    dotAnimation->AddRef();
    dotAnimation->Subscribe(this);
    hasPendingMove = false;
    active = false;

    crosshair.AssignResource(resources->GetResource(CrosshairImage, NULL));
}

void* __cdecl CGunMouse::CreateObject() {
    return new CGunMouse;
}

ClassRegEntry gunMouseClass(CGunMouse::ClassId, &mouseClass, CGunMouse::CreateObject);
