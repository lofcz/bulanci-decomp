#ifndef _C_D_S_RES_INFO
#define _C_D_S_RES_INFO

#include "IDSStreamable.h"
#include "CDSClassRegistry.h"

class __declspec(novtable) IDSResource : public IDSInterface {
public:
    CDSResInfo* info;
    IDSResource() : info(0) {}
    ~IDSResource() { Detach(); }
    // !DECL 0x00409470 BEGIN
    /* 409470 */ virtual uchar* GetInterfaceTypeInfo();
    // !DECL 0x00409470 END
    // !DECL 0x00409480 BEGIN
    /* 409480 */ virtual bool DefaultResourceFlag();
    // !DECL 0x00409480 END
    // !DECL 0x00434250 BEGIN
    /* 434250 */ void Detach();
    // !DECL 0x00434250 END
};

class IDSStorage;

class CDSResInfo : public CDSObject::VirtualBase, public IDSStreamable {
public:
    uint resourceKey;
    uint classId;
    IDSStorage* owner;
    CDSRegisteredObject* resource;

    CDSResInfo() : owner(0), resource(0) {}
    explicit CDSResInfo(uint key) : resourceKey(key), classId(0), owner(0), resource(0) {}
    virtual CDSObject* GetOwner() { return reinterpret_cast<CDSObject*>(this); }
    virtual void ReleaseObject() { delete this; }
    void* GetKey() const { return reinterpret_cast<void*>(resourceKey); }
    uint GetType() const { return classId; }
    CDSRegisteredObject* RetainResource();
    CDSRegisteredObject* LoadResource(IDSStream* stream, longlong offset, longlong length, IDSStorage* storage);

	// !DECL 0x004339f0 BEGIN
	/* 4339F0 */ virtual char** GetObjectClassTable();
	// !DECL 0x004339f0 END
	// !DECL 0x00433a00 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x00433a00 END
	// !DECL 0x00433a10 BEGIN
	/* 433A10 */ ~CDSResInfo();
	// !DECL 0x00433a10 END
	// !DECL 0x00433a70 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x00433a70 END
	// !DECL 0x00434270 BEGIN
	/* 434270 */ void ReleaseEmbeddedResource();
	// !DECL 0x00434270 END
	// !DECL 0x00434290 BEGIN
	/* 434290 */ virtual void Deserialize(IDSStream* stream);
	// !DECL 0x00434290 END
	// !DECL 0x004342c0 BEGIN
	/* 4342C0 */ virtual void Serialize(IDSStream* stream);
	// !DECL 0x004342c0 END
	// !DECL 0x00434900 BEGIN
	/* 434900 */ static void* CreateObject();
	// !DECL 0x00434900 END

};

STATIC_ASSERT(sizeof(CDSResInfo) == 0x18);

#endif
