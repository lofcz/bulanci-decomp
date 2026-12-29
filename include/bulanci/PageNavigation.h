#pragma once

#include "CDynPtrArray.h"
#include "CDSResInfo.h"
#include "IDSStorage.h"
#include "GameResource.h"
#include "CIcon.h"

namespace PageNavigation {
    template<class Script>
    class PageList {
        CDynPtrArray pageIds;

    public:
        int Count() const { return pageIds.size; }

        int ClampIndex(int index) const {
            if (index < 0)
                index = 0;
            if (index >= Count())
                index = Count() - 1;
            return index;
        }

        void AddIfPage(const CDSResInfo* info) {
            if (info->GetClassId() == Script::ClassId)
                pageIds.Insert(reinterpret_cast<void*>(info->GetResourceId()), NULL, true);
        }

        Script* Load(IDSStorage* storage, int index) const {
            return static_cast<Script*>(storage->GetResource(reinterpret_cast<uint>(pageIds[index]), NULL));
        }
    };

    enum Button { First, Previous, Next, Last, ButtonCount };
    enum { NoPage = -1, BuildPage = 0 };
    enum { FirstX = 39, PreviousX = 56, NextX = 72, LastX = 91, ButtonY = 480 };

    class Buttons {
        CIcon* icons[ButtonCount];

    public:
        CIcon* operator[](Button button) const { return icons[button]; }

        void Add(CDSView* parent, Button button, CIcon* icon) {
            icons[button] = icon;
            parent->AddChild(icon);
        }

        void DisableAll() {
            for (int i = ButtonCount; i; )
                icons[--i]->Disable();
        }

        void EnableBack() {
            icons[First]->Enable();
            icons[Previous]->Enable();
        }

        void EnableForward() {
            icons[Next]->Enable();
            icons[Last]->Enable();
        }
    };
}

static const uint firstPageImages[] = {
    GameResource::FirstNormal, GameResource::FirstHover, GameResource::FirstPressed
};
static const uint previousPageImages[] = {
    GameResource::PreviousNormal, GameResource::PreviousHover, GameResource::PreviousPressed
};
static const uint nextPageImages[] = {
    GameResource::NextNormal, GameResource::NextHover, GameResource::NextPressed
};
static const uint lastPageImages[] = {
    GameResource::LastNormal, GameResource::LastHover, GameResource::LastPressed
};
