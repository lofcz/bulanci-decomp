#pragma once

#include "CDSClassRegistry.h"

template<class T>
class CDSReference {
    T* object;

    CDSReference(const CDSReference&);
    CDSReference& operator=(const CDSReference&);
public:
    explicit CDSReference(T* value = 0) : object(value) {}
    CDSReference(CDSObject* owner, const CDSClassRegistry& type) : object(0) {
        Attach(owner, type);
    }
    ~CDSReference() {
        if (object)
            object->ReleaseObject();
    }

    T* Get() const { return object; }
    T* operator->() const { return object; }
    operator T*() const { return object; }
    bool operator!() const { return object == 0; }
    void operator=(T* value) { object = value; }

    T* Attach(CDSObject* owner, const CDSClassRegistry& type) {
        if (owner)
            object = owner->CheckedCast<T>(type);
        return object;
    }

    void Reset(T* value) {
        if (object)
            object->ReleaseObject();
        object = value;
    }

    void Clear() { Reset(0); }
    T* Detach() {
        T* value = object;
        object = 0;
        return value;
    }
};
