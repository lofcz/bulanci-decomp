#pragma once

#include "CListBoxItem.h"
#include "DirectPlay.h"

class CSessionItem : public CListBoxItem {
public:
    DS_DECLARE_CLASS(CSessionItem);
    GUID sessionGuid;

    CSessionItem() {}

    explicit CSessionItem(const DPSESSIONDESC2* session);
};
C_ASSERT(sizeof(CSessionItem) == 0x24);
