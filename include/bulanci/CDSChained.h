#ifndef _C_D_S_CHAINED
#define _C_D_S_CHAINED

#include <globals.h>
#include "CDSObject.h"
#include "IDSStreamable.h"

class CDSChained : public CDSObject, public IDSStreamable {
	friend class CDSChain;
protected:
	CDSChained* previous;
	CDSChained* next;

	void SetStreamableVtable(const void* const* table) {
		*reinterpret_cast<const void* const**>(static_cast<IDSStreamable*>(this)) = table;
	}

public:
	// !DECL 0x0042fca0 BEGIN
	/* 42FCA0 */ static void* CreateObject();
	// !DECL 0x0042fca0 END
	CDSChained() : previous(0), next(0) {}
	virtual void ReleaseObject();
	virtual CDSObject* GetOwner();
	virtual void Deserialize(IDSStream* stream);
	virtual void Serialize(IDSStream* stream);
	// !DECL 0x004032c0 BEGIN
	/* 4032C0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x004032c0 END

	// !DECL 0x0042f8a0 BEGIN
	/* 42F8A0 */ virtual ~CDSChained();
	// !DECL 0x0042f8a0 END
	// !DECL 0x00433dc0 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x00433dc0 END
	// !DECL 0x00433dd0 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x00433dd0 END

	// !DECL 0x0042f820 BEGIN
	/* 42F820 */ void InsertAfter(CDSChained* anchor);
	// !DECL 0x0042f820 END
	// !DECL 0x0042f780 BEGIN
	/* 42F780 */ void Link(CDSChained*& leftNext, CDSChained*& rightPrevious);
	// !DECL 0x0042f780 END
	// !DECL 0x0042f7a0 BEGIN
	/* 42F7A0 */ void Unlink();
	// !DECL 0x0042f7a0 END
	// !DECL 0x0042f850 BEGIN
	/* 42F850 */ void InsertBefore(CDSChained* anchor);
	// !DECL 0x0042f850 END
	// !DECL 0x0042f880 BEGIN
	/* 42F880 */ void MoveAfter(CDSChained* anchor);
	// !DECL 0x0042f880 END
	// !DECL 0x0042f890 BEGIN
	/* 42F890 */ void MoveBefore(CDSChained* anchor);
	// !DECL 0x0042f890 END
};

#endif
