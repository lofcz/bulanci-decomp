#ifndef BULANCI_PAGE_NAVIGATION_H
#define BULANCI_PAGE_NAVIGATION_H

#include <globals.h>

namespace PageNavigation {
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

#endif
