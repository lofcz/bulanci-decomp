#ifndef _C_D_S_BMP_IMAGE
#define _C_D_S_BMP_IMAGE

#include "CDSImage.h"

extern ClassRegEntry bmpImageClass;

class CDSBmpImage : public CDSObject, public IDSImage, public IDSReferenced,
                    public IDSStreamable, public IDSResource {
public:
	virtual CDSObject* GetOwner();
	virtual void ReleaseObject();
	// !DECL 0x004320c0 BEGIN
	/* 4320C0 */ virtual void Deserialize(IDSStream* stream);
	// !DECL 0x004320c0 END
	// !DECL 0x00432440 BEGIN
	/* 432440 */ virtual void Serialize(IDSStream* stream);
	// !DECL 0x00432440 END

	struct RowScratch {
		uchar* data;
		RowScratch() : data(0) {}
		~RowScratch();
	private:
		RowScratch(const RowScratch&);
		RowScratch& operator=(const RowScratch&);
	public:
		// !DECL 0x00425130 BEGIN
		/* 425130 */ void Allocate(size_t size);
		// !DECL 0x00425130 END
	};

	// !DECL 0x00432230 BEGIN
	/* 432230 */ CDSBmpImage();
	// !DECL 0x00432230 END
	// !DECL 0x00432290 BEGIN
	/* 432290 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00432290 END
	// !DECL 0x004322a0 BEGIN
	// VC8 generates the IDSReferenced deleting destructor adjustment.
	// !DECL 0x004322a0 END
	// !DECL 0x004322b0 BEGIN
	// VC8 generates the IDSStreamable deleting destructor adjustment.
	// !DECL 0x004322b0 END
	// !DECL 0x004322c0 BEGIN
	// VC8 generates the IDSResource deleting destructor adjustment.
	// !DECL 0x004322c0 END
	// !DECL 0x004322e0 BEGIN
	// VC8 generates the IDSImage deleting destructor adjustment.
	// !DECL 0x004322e0 END
	// !DECL 0x00432330 BEGIN
	/* 432330 */ CDSBmpImage(const IDSImage::Point& size, int type, char packed);
	// !DECL 0x00432330 END
	// !DECL 0x004323d0 BEGIN
	// Implicit virtual destructor.
	// !DECL 0x004323d0 END
	// !DECL 0x004326e0 BEGIN
	/* 4326E0 */ static void* __cdecl CreateObject();
	// !DECL 0x004326e0 END
	// !DECL 0x00432700 BEGIN
	// VC8 generates the primary deleting destructor.
	// !DECL 0x00432700 END
};

STATIC_ASSERT(sizeof(CDSBmpImage) == 0x60);
#endif
