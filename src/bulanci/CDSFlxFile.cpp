#include "CDSFlxFile.h"

// !FUNC 0x00432740 BEGIN
/* 432740-432778 00038 */
// The three packet loops use x86 string instructions. ESI walks the
// compressed chunk, EDX points one byte past it, and EDI walks the plane.
void CDSFlxFile::DecodeRleColor(size_t bytes, const uchar* source, uchar* destination) {
    __asm {
        mov esi, source
        mov edi, destination
        mov edx, esi
        add edx, bytes
        xor ecx, ecx
    packet:
        mov cl, [esi]
        inc esi
        cmp cl, 0
        jl literal
        jg repeatColor
        // Zero introduces a 16-bit run length minus one.
        mov cx, [esi]
        add esi, 2
    repeatColor:
        inc ecx
        lodsb
        rep stosb
        cmp esi, edx
        jne packet
        jmp done
    literal:
        neg cl
        rep movsb
        cmp esi, edx
        jne packet
    done:
    }
}
// !FUNC 0x00432740 END

// !FUNC 0x00432780 BEGIN
/* 432780-4327D5 00055 */
void CDSFlxFile::DecodeDeltaColor(size_t bytes, const uchar* source, uchar* destination) {
    __asm {
        mov esi, source
        mov edi, destination
        mov edx, esi
        add edx, bytes
        xor ecx, ecx
    packet:
        // A skip of 255 escapes to a word. Zero-length packets chain skips.
        xor eax, eax
        lodsb
        cmp al, 0ffh
        jne skipUnchanged
        lodsw
    skipUnchanged:
        add edi, eax
        mov cl, [esi]
        inc esi
        cmp cl, 0
        jg repeatColor
        je packet
        cmp cl, 80h
        jne shortLiteral
        // -128 selects a signed word count. The original JG at 4327B8
        // falls through to the same run case when the word is zero.
        mov cx, [esi]
        add esi, 2
        cmp cx, 0
        jl longLiteral
        jg repeatColor
    repeatColor:
        inc ecx
        lodsb
        rep stosb
        cmp esi, edx
        jne packet
        jmp done
    longLiteral:
        neg cx
        jmp copyLiteral
    shortLiteral:
        neg cl
    copyLiteral:
        rep movsb
        cmp esi, edx
        jne packet
    done:
    }
}
// !FUNC 0x00432780 END

// !FUNC 0x004327e0 BEGIN
/* 4327E0-4327F8 00018 */
uchar CDSFlxFile::DecodeCopyColor(size_t param_1, void* param_2, void* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x004327e0 END

// !FUNC 0x00432800 BEGIN
/* 432800-432839 00039 */
void CDSFlxFile::DecodePaletteRgb(size_t bytes, const uchar* source, uchar* destination) {
    __asm {
        mov esi, source
        mov edi, destination
        mov edx, esi
        add edx, bytes
    packet:
        xor eax, eax
        lodsb
        shl eax, 2
        add edi, eax
        xor eax, eax
        lodsb
        inc eax
    color:
        // Update each RGB triple while preserving the fourth byte.
        mov cx, [esi]
        mov [edi], cx
        mov cl, [esi + 2]
        mov [edi + 2], cl
        add esi, 3
        add edi, 4
        dec eax
        jne color
        cmp esi, edx
        jne packet
    }
}
// !FUNC 0x00432800 END

// !FUNC 0x00432840 BEGIN
/* 432840-43284D 0000D */
void CDSFlxFile::ResetCursor(uint* cursor, uint) {
    *cursor = 0;
}
// !FUNC 0x00432840 END

// !FUNC 0x00432850 BEGIN
/* 432850-4328D3 00083 */
uchar CDSFlxFile::DecodeRegionList(int param_1, uchar* param_2, void* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00432850 END

// !FUNC 0x004328e0 BEGIN
/* 4328E0-4328E6 00006 */
uchar* CDSFlxFile::GetClassRegistry() {
    return reinterpret_cast<uchar*>(&DAT_004b7e08);
}
// !FUNC 0x004328e0 END

// !FUNC 0x004328f0 BEGIN
/* 4328F0-4328F8 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub1cDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004328f0 END

// !FUNC 0x00432900 BEGIN
/* 432900-432908 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub20ChainOp(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432900 END

// !FUNC 0x00432910 BEGIN
/* 432910-432918 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub04Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432910 END

// !FUNC 0x00432920 BEGIN
/* 432920-432928 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub24Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432920 END

// !FUNC 0x00432930 BEGIN
/* 432930-432938 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub24ChainOp(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432930 END

// !FUNC 0x00432940 BEGIN
/* 432940-432948 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub28Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432940 END

// !FUNC 0x00432950 BEGIN
/* 432950-432979 00029 */
uchar CDSFlxFile::ReleaseRef(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432950 END

// !FUNC 0x00432980 BEGIN
/* 432980-432988 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub1cRelease(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432980 END

// !FUNC 0x00432990 BEGIN
/* 432990-432998 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub04Release(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432990 END

// !FUNC 0x004329a0 BEGIN
/* 4329A0-4329A8 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub24Release(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004329a0 END

// !FUNC 0x004329b0 BEGIN
/* 4329B0-4329B8 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub28Release(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004329b0 END

// !FUNC 0x004329c0 BEGIN
/* 4329C0-432A43 00083 */
uchar CDSFlxFile::DestructInPlace(uint* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004329c0 END

// !FUNC 0x00432aa0 BEGIN
/* 432AA0-432ABE 0001E */
void* CDSFlxFile::ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432aa0 END

// !FUNC 0x00432ac0 BEGIN
/* 432AC0-432B5D 0009D */
void CDSFlxFile::CDSFlxFile_BindStream(int* param_1) { STUB_BODY(); }
// !FUNC 0x00432ac0 END

// !FUNC 0x00432b60 BEGIN
/* 432B60-432BD2 00072 */
void CDSFlxFile::CDSFlxFile_CloseStream(void* param_1) { STUB_BODY(); }
// !FUNC 0x00432b60 END

// !FUNC 0x00432be0 BEGIN
/* 432BE0-432C51 00071 */
uchar CDSFlxFile::CreateBoundClone(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432be0 END

// !FUNC 0x00432c60 BEGIN
/* 432C60-432E51 001F1 */
void CDSFlxFile::DecodeFrame(uint* param_1, uchar param_2) { STUB_BODY(); }
// !FUNC 0x00432c60 END

// !FUNC 0x00436e80 BEGIN
/* 436E80-436EAD 0002D */
uchar CDSFlxFile::NotifyMove(uint param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00436e80 END

// !FUNC 0x00436eb0 BEGIN
/* 436EB0-436EE4 00034 */
uchar CDSFlxFile::NotifyRegionList(uint param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00436eb0 END

// !FUNC 0x00436ff0 BEGIN
/* 436FF0-437025 00035 */
void CDSFlxFile::AllocMaskPlane(CDSFlxDecodeConsumer_t* param_1) { STUB_BODY(); }
// !FUNC 0x00436ff0 END

