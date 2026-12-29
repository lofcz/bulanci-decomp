#ifndef BULANCI_CONTROLS_H
#define BULANCI_CONTROLS_H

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

namespace ControlColor {
    enum {
        NormalTint = 0x858585, FocusTint = 0x909090, DisabledTint = 0x303030,
        DisabledOpacity = DisabledTint & 0xff, Opaque = 255,
        FrameEdge = 0xb7b7b7, FrameGroove = 0x575757, WindowOpacity = 0xbfbfbf,
        Text = 0xcecece, CaretOpacity = 0xa0a0a0, ListOpacity = 0xa0a0a0
    };
}

#endif
