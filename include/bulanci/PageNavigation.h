#pragma once

#include "CDynPtrArray.h"
#include "CDSResInfo.h"
#include "IDSStorage.h"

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

    enum Image {
        FirstHover = 0x10037, FirstNormal, FirstPressed,
        PreviousHover, PreviousNormal, PreviousPressed,
        NextHover, NextNormal, NextPressed,
        LastHover, LastNormal, LastPressed
    };
}

static const uint firstPageImages[] = {
    PageNavigation::FirstNormal, PageNavigation::FirstHover, PageNavigation::FirstPressed
};
static const uint previousPageImages[] = {
    PageNavigation::PreviousNormal, PageNavigation::PreviousHover, PageNavigation::PreviousPressed
};
static const uint nextPageImages[] = {
    PageNavigation::NextNormal, PageNavigation::NextHover, PageNavigation::NextPressed
};
static const uint lastPageImages[] = {
    PageNavigation::LastNormal, PageNavigation::LastHover, PageNavigation::LastPressed
};
