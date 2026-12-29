#ifndef _C_D_S_CHAIN
#define _C_D_S_CHAIN

#include <globals.h>
#include "CDSChained.h"

class CDSChain : public CDSObject::VirtualBase, public IDSStreamable {
	CDSChained* last;
	CDSChained** index;
	int count;
public:
	CDSChain() : last(0), index(0), count(0) {}
	int Count() const { return count; }
	virtual void ReleaseObject();
	// !DECL 0x0042f7c0 BEGIN
	/* 42F7C0 */ CDSChained* GetFirst();
	// !DECL 0x0042f7c0 END
	// !DECL 0x0042f7d0 BEGIN
	/* 42F7D0 */ CDSChained* GetLast();
	// !DECL 0x0042f7d0 END
	// !DECL 0x0042f7e0 BEGIN
	/* 42F7E0 */ CDSChained* GetPrevious(CDSChained* current);
	// !DECL 0x0042f7e0 END
	// !DECL 0x0042f920 BEGIN
	/* 42F920 */ CDSChained* GetNext(CDSChained* current);
	// !DECL 0x0042f920 END
	// !DECL 0x00401200 BEGIN
	/* 401200 */ virtual char** GetObjectClassTable();
	// !DECL 0x00401200 END
	// !DECL 0x00401210 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x00401210 END
	// !DECL 0x00401260 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x00401260 END
	// !DECL 0x0040a680 BEGIN
	/* 40A680 */ CDSChain_full* CDSChain_ctor(CDSChain_full* param_1);
	// !DECL 0x0040a680 END
	// !DECL 0x0041aa40 BEGIN
	// Generated from the virtual ReleaseObject override.
	// !DECL 0x0041aa40 END
	// !DECL 0x0042ac90 BEGIN
	/* 42AC90 */ virtual CDSObject* GetOwner();
	// !DECL 0x0042ac90 END
	// !DECL 0x0042fb70 BEGIN
	/* 42FB70 */ virtual void Deserialize(IDSStream* stream);
	// !DECL 0x0042fb70 END
	// !DECL 0x0042fc30 BEGIN
	/* 42FC30 */ virtual void Serialize(IDSStream* stream);
	// !DECL 0x0042fc30 END
	// !DECL 0x0042fcd0 BEGIN
	/* 42FCD0 */ virtual ~CDSChain();
	// !DECL 0x0042fcd0 END

	// !DECL 0x0042f800 BEGIN
	/* 42F800 */ void ReleaseIndex();
	// !DECL 0x0042f800 END
	// !DECL 0x0042f8b0 BEGIN
	/* 42F8B0 */ CDSChained* CDSChain_GetChildAtIndex(int position);
	// !DECL 0x0042f8b0 END
	// !DECL 0x0042f940 BEGIN
	/* 42F940 */ void RemoveListNode(CDSChained* node, bool release);
	// !DECL 0x0042f940 END
	// !DECL 0x0042f980 BEGIN
	/* 42F980 */ void Prepend(CDSChained* node);
	// !DECL 0x0042f980 END
	// !DECL 0x0042f9b0 BEGIN
	/* 42F9B0 */ void Append(CDSChained* node);
	// !DECL 0x0042f9b0 END
	// !DECL 0x0042f9d0 BEGIN
	/* 42F9D0 */ void InsertBefore(CDSChained* node, CDSChained* anchor);
	// !DECL 0x0042f9d0 END
	// !DECL 0x0042fa20 BEGIN
	/* 42FA20 */ void MoveAfter(CDSChained* node, CDSChained* anchor);
	// !DECL 0x0042fa20 END
	// !DECL 0x0042fa50 BEGIN
	/* 42FA50 */ void MoveBefore(CDSChained* node, CDSChained* anchor);
	// !DECL 0x0042fa50 END
	// !DECL 0x0042fab0 BEGIN
	/* 42FAB0 */ void ClearChildren(bool release);
	// !DECL 0x0042fab0 END
	// !DECL 0x0042fae0 BEGIN
	/* 42FAE0 */ void Sort(int (__cdecl *compare)(const void*, const void*));
	// !DECL 0x0042fae0 END
};

#endif
