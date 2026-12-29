#pragma once

#include "CDynPtrArray.h"
#include "CDSResInfo.h"
#include "IDSStorage.h"
#include "GameResource.h"

namespace PageNavigation {
    template<class Script>
    class PageList {
        CDynPtrArray keys;

    public:
        int Count() const { return keys.size; }

        void AddIfPage(const CDSResInfo* info) {
            if (info->GetType() == Script::ClassId)
                keys.Insert(reinterpret_cast<void*>(info->GetKey()), NULL, true);
        }

        Script* Load(IDSStorage* storage, int index) const {
            return static_cast<Script*>(storage->GetResource(reinterpret_cast<uint>(keys[index]), NULL));
        }
    };

    enum Button { First, Previous, Next, Last, ButtonCount };
    enum { NoPage = -1, ButtonY = 480, BuildPage = 0 };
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
