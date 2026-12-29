#include "CControls.h"
#include "GameEvent.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"

void CEdit::OnTimer(uint) {
    showCaret = !showCaret;
    Invalidate(0, false);
}

void CEdit::SaveViewData(void* data) {
    *static_cast<CDsString*>(data) = text;
}

uint CEdit::GetViewDataSize() { return sizeof(CDsString); }

uint CEdit::MeasureCharWidth(uchar character) {
    return font->GetCharWidth(character, style);
}

CEdit::CEdit() : caretBounds(0, 0, 0, 0) {}

ClassRegEntry* CEdit::GetObjectClassTable() {
    return &classInfo;
}

CEdit::~CEdit() {}

CDsString CEdit::CharacterText(uchar character) {
    wchar_t result[] = {character, 0};
    return CDsString(result);
}

bool CEdit::AcceptText(CDsString) { return true; }

bool CEdit::MoveCaret(int position) {
    int length = text.Length();
    int clipped = position > length ? length : position;
    position = clipped < 0 ? 0 : clipped;
    if (position != caretPosition) {
        CDsShortNarrowConversion characters(CStaticText::DisplayText(text));
        caretPosition = position;
        caretBounds.left = 0;
        for (position = 0; position < caretPosition; ++position)
            caretBounds.left += MeasureCharWidth(characters.text[position]) + style.charSpacing;
        uchar current = position == text.Length() ? ' ' : characters.text[position];
        caretBounds.right = caretBounds.left + MeasureCharWidth(current) + 2 * CaretPadding;
        return true;
    }
    return false;
}

void CEdit::RepositionCaret() {
    int position = caretPosition;
    caretPosition = NoCaret;
    MoveCaret(position);
}

void CEdit::OnEvent(ushort message, uint first, uint second) {
    CDSView::OnEvent(message, first, second);
    if (message == CDSEventRecord::FocusGained && EventSender(first) == this) {
        showCaret = true;
        insertMode = true;
        MoveCaret(text.Length());
        ResumeSlot(BlinkTimer, EventSlot::Now);
    } else if (message == CDSEventRecord::FocusLost && EventSender(first) == this) {
        showCaret = false;
        SuspendSlot(BlinkTimer);
    }
}

bool CEdit::SetText(CDsString value, bool updateCaret) {
    if (text.Compare(value)) {
        CDSRect extent(0, 0, 0, 0);
        font->LayOutAndRender(CStaticText::DisplayText(value), &extent, 0, style);
        if (extent.right - extent.left + TextMargin > Width())
            return false;
        if (!AcceptText(value))
            return false;
        text = value;
        if (updateCaret)
            RepositionCaret();
        Invalidate(0, false);
        SendControlEvent(CDSEventRecord::Broadcast, GameEvent::TextChanged);
    }
    return true;
}

CEdit::CEdit(ViewRect area, int lengthLimit, uint charSpacing, uint flags, uint fontId)
    : caretBounds(0, 0, 0, 0) {
    typedef CDSFont::TextStyle TextStyle;
    flags &= TextStyle::Horizontal | TextStyle::Monospace;
    font.Reset(dsApp->resources->GetResourceAs<CDSFont>(fontId));
    style.SetSpacing(charSpacing, 0);
    style.flags = flags | TextStyle::Fit | TextStyle::Middle;
    style.color = CDSFont::TextStyle::UseGlyphColors;
    style.colors = CStaticText::defaultColors;
    area.CopyTo(bounds);
    bounds.bottom = bounds.top + EditHeight;
    maxLength = lengthLimit;
    caretPosition = NoCaret;
    showCaret = false;
    int height = font->lineHeight + 2 * CaretPadding;
    caretBounds.top = 0;
    caretBounds.bottom = height;
    MoveCaret(0);
    EnableEvents(CDSEventRecord::KeyDown | CDSEventRecord::Character |
                 CDSEventRecord::MouseDown | CDSEventRecord::Notify);
    EnableOptions(Focusable | ValidateOnExit);
    RegisterEventSlot(BlinkTimer, BlinkIntervalMs, EventSlot::PausedPeriodic);
}

inline void CEdit::ResetBlink() {
    showCaret = true;
    SetEventLastFireMs(BlinkTimer, EventSlot::Now);
    Invalidate(0, false);
}

bool CEdit::OnKeyDown(uchar key, bool systemKey) {
    if (systemKey || dsApp->GetKeyState(VK_CONTROL))
        return false;

    bool changed = true;
    switch (key) {
    case VK_LEFT:
        changed = MoveCaret(caretPosition - 1);
        break;
    case VK_RIGHT:
        changed = MoveCaret(caretPosition + 1);
        break;
    case VK_HOME:
        changed = MoveCaret(0);
        break;
    case VK_END:
        changed = MoveCaret(text.Length());
        break;
    case VK_INSERT:
        insertMode = !insertMode;
        break;
    case VK_DELETE:
        if (caretPosition < text.Length()) {
            CDsString proposed(text);
            int position = caretPosition;
            proposed.Replace(position, 1, 0, 0);
            if (!SetText(proposed, true))
                changed = false;
        } else {
            changed = false;
        }
        break;
    case VK_BACK:
        if (caretPosition > 0) {
            CDsString proposed(text);
            int position = caretPosition - 1;
            proposed.Replace(position, 1, 0, 0);
            if (!SetText(proposed, false))
                changed = false;
            else
                MoveCaret(caretPosition - 1);
        } else {
            changed = false;
        }
        break;
    default:
        changed = false;
    }
    if (changed)
        ResetBlink();
    return changed;
}

bool CEdit::OnChar(uchar character) {
    if (character < ' ')
        return false;
    CDsString input = CharacterText(character);
    if (!input.Length())
        return false;

    bool accepted = false;
    CDsString proposed(text);
    if (!insertMode && caretPosition != proposed.Length()) {
        proposed.Replace(caretPosition, 1, input);
        if (SetText(proposed, false)) {
            MoveCaret(caretPosition + input.Length());
            accepted = true;
        }
    } else if (proposed.Length() < maxLength) {
        int position = caretPosition;
        proposed.Replace(position, 0, CStaticText::DisplayText(input), input.Length());
        if (SetText(proposed, false)) {
            MoveCaret(caretPosition + input.Length());
            accepted = true;
        }
    }
    if (accepted)
        ResetBlink();
    return accepted;
}

void CEdit::LoadViewData(const void* data) {
    SetText(*static_cast<const CDsString*>(data), true);
}

void* __cdecl CEdit::CreateObject() {
    return new CEdit;
}

ClassRegEntry CEdit::classInfo(ClassId, &CDSView::classInfo, CreateObject);

CDSInterfaceLink CEdit::updatedLink(&classInfo, &IDSUpdated::interfaceInfo,
    CastClassInterface<CEdit, IDSUpdated>);

CDSObject* CEdit::GetOwner() {
    return this;
}

void CEdit::ReleaseObject() {
    delete this;
}
