#ifndef BULANCI_CANIM_H
#define BULANCI_CANIM_H

#include "CBitmap.h"
#include "CDSAnim.h"

class CAnim : public CBitmap, public IDSAnim {
public:
    enum { ClassId = 0x7ef };

    // !DECL 0x0041a7f0 BEGIN
    static void* CreateObject();
    // !DECL 0x0041a7f0 END
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }

    // !DECL 0x004164f0 BEGIN
    virtual void OnShow(uchar shown);
    // !DECL 0x004164f0 END
    // !DECL 0x004171b0 BEGIN
    // !DECL 0x004171b0 END

    // !DECL 0x00419870 BEGIN
    CAnim();
    // !DECL 0x00419870 END
    // !DECL 0x00419920 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00419920 END
    // !DECL 0x00419930 BEGIN
    // !DECL 0x00419930 END
    // !DECL 0x00419940 BEGIN
    CAnim(int x, int y, IDSVideoSource* source, int flags);
    // !DECL 0x00419940 END
    // !DECL 0x00419a90 BEGIN
    // !DECL 0x00419a90 END
    // !DECL 0x00419b10 BEGIN
    // !DECL 0x00419b10 END
    // !DECL 0x00419b20 BEGIN
    // !DECL 0x00419b20 END
    // !DECL 0x00419b30 BEGIN
    // !DECL 0x00419b30 END
    // !DECL 0x0041ab30 BEGIN
    // !DECL 0x0041ab30 END
    // !DECL 0x0041ab40 BEGIN
    // !DECL 0x0041ab40 END
    // !DECL 0x0041ab50 BEGIN
    // !DECL 0x0041ab50 END
    // !DECL 0x0041b190 BEGIN
    virtual void QueuePlayback(void* pauseList);
    // !DECL 0x0041b190 END
};

STATIC_ASSERT(sizeof(CAnim) == 0xf0);

#endif
