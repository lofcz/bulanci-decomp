#pragma once

#include "CScrollBar.h"
#include "CDSBitmap.h"
#include "CRadio.h"
#include "CStaticText.h"
#include "CWindow.h"
#include "CButton.h"
#include "CScroller.h"
#include "CListViewer.h"
#include "CItemInfo.h"
#include "CListBoxItem.h"
#include "CListBox.h"
#include "CEdit.h"
#include "CNumEdit.h"

namespace ControlLayout {
    enum { FrameWidth = 3, FrameInset = 2 * FrameWidth };

    inline int Clamp(int value, int low, int high) {
        const int capped = value > high ? high : value;
        return low > capped ? low : capped;
    }
}

void DrawFrame(IDSImage* buffer, const RECT& bounds, int alpha, uint fill);

namespace ControlColor {
    const uint NoFill = ~0u;
    enum { StateMask = CDSView::Focused | CDSView::Disabled };
    int GetTint(ushort flags);

    enum {
        NormalTint = 0x858585, FocusTint = 0x909090, DisabledTint = 0x303030,
        DisabledOpacity = DisabledTint & 0xff, Opaque = 255,
        FrameEdge = 0xb7b7b7, FrameGroove = 0x575757, WindowOpacity = 0xbfbfbf,
        Text = 0xcecece, TextMidtone = 0xadadad, TextShade = 0x949494,
        Highlight = 0xeeeeee, White = 0xffffff,
        CaretOpacity = 0xa0a0a0, ListOpacity = 0xa0a0a0
    };
}
