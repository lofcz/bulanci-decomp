#ifndef BULANCI_C_DYN_PTR_ARRAY_H
#define BULANCI_C_DYN_PTR_ARRAY_H

#include "CDSPtrSlotVec.h"

// CDSPtrSlotVec::count is the allocated capacity. Only the first size
// entries take part in subscriber walks and element searches.
class CDynPtrArray : public CDSPtrSlotVec {
public:
	int size;
	int growth;

	// src: reasoned from 407F50 / 408020 and 425460 / 4254F0.
	CDynPtrArray() : size(0), growth(8) {}
	// !DECL 0x00407e10 BEGIN
	/* 407E10 */ ~CDynPtrArray() { Clear(); }
	// !DECL 0x00407e10 END
	void Clear() { size = 0; }

	typedef int (__cdecl *Compare)(void* const* left, void* const* right);

	// !DECL 0x004010f0 BEGIN
	/* 4010F0 */ int Find(void* const* key, Compare compare, int length) const;
	// !DECL 0x004010f0 END
	int IndexOf(void* entry, Compare compare = NULL) const {
		return Find(&entry, compare, size);
	}
	// !DECL 0x00401d30 BEGIN
	/* 401D30 */ void EnsureCapacity(int capacity);
	// !DECL 0x00401d30 END
	// !DECL 0x004046c0 BEGIN
	/* 4046C0 */ void RemoveRange(int index, int length);
	// !DECL 0x004046c0 END
	// !DECL 0x00406300 BEGIN
	/* 406300 */ void Remove(void* entry, Compare compare);
	// !DECL 0x00406300 END
	// !DECL 0x004072b0 BEGIN
	/* 4072B0 */ int InsertAt(void* entry, int index);
	// !DECL 0x004072b0 END
	// !DECL 0x00407e20 BEGIN
	/* 407E20 */ int Insert(void* entry, Compare compare, bool allowDuplicates);
	// !DECL 0x00407e20 END

	// !DECL 0x00436f20 BEGIN
	/* 436F20 */ void AssignFromDesc(const CDynPtrArray& source);
	// !DECL 0x00436f20 END
};

STATIC_ASSERT(sizeof(CDynPtrArray) == 16);

#endif
