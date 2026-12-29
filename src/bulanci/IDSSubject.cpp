#include "IDSSubject.h"

// !FUNC 0x0042f5f0 BEGIN
/* 42F5F0-42F620 00030 */
void IDSSubject::RemoveObserver(IDSEventHandler* observer) {
    int index = observers.IndexOf(observer);
    if (index >= 0)
        observers.RemoveRange(index, 1);
}
// !FUNC 0x0042f5f0 END

// !FUNC 0x0042f620 BEGIN
/* 42F620-42F634 00014 */
void IDSSubject::AddObserver(IDSEventHandler* observer) {
    observers.Insert(observer, 0, true);
}
// !FUNC 0x0042f620 END

// !FUNC 0x0042eff0 BEGIN
/* 42EFF0-42F055 00065 */
void IDSSubject::BroadcastEvent(ushort message, uint first, uint second, IDSEventHandler* exclude) {
    int count = observers.size;
    if (count) {
        CDSEventRecord event;
        event.category = 0x200;
        event.message = message;
        event.first = first;
        event.second = second;
        for (int i = 0; i < count; ++i) {
            IDSEventHandler* handler = static_cast<IDSEventHandler*>(observers.entries[i]);
            if (handler != exclude)
                handler->DispatchEvent(&event);
        }
    }
}
// !FUNC 0x0042eff0 END

// !FUNC 0x00414c90 BEGIN
/* 414C90-414C96 00006 */
uchar* IDSSubject::GetInterfaceTypeInfo() {
    return &DAT_004b7c30;
}
// !FUNC 0x00414c90 END
