#include "IDSSubject.h"
#include "CDSClassRegistry.h"

CDSClassRegistry subjectInterface(IDSSubject::InterfaceId);

void IDSSubject::RemoveObserver(IDSEventHandler* observer) {
    int index = observers.IndexOf(observer);
    if (index >= 0)
        observers.RemoveRange(index, 1);
}

void IDSSubject::AddObserver(IDSEventHandler* observer) {
    observers.Insert(observer, NULL, true);
}

void IDSSubject::BroadcastEvent(ushort message, uint first, uint second, IDSEventHandler* exclude) {
    int count = observers.size;
    if (count) {
        CDSEventRecord event;
        event.category = CDSEventRecord::Notify;
        event.message = message;
        event.first = first;
        event.second = second;
        for (int i = 0; i < count; ++i) {
            IDSEventHandler* handler = static_cast<IDSEventHandler*>(observers[i]);
            if (handler != exclude)
                handler->DispatchEvent(&event);
        }
    }
}

CDSClassRegistry* IDSSubject::GetInterfaceTypeInfo() {
    return &subjectInterface;
}
