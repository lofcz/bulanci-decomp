# `CDSResourceSign` (ClassID 94 = `Sign`) — Editor-level colophon record

A `CDSResourceSign` records a publication date, content title, copyright
and edition code. Bulánci 1.80 uses the date to decide whether to load an
external pack. Earlier releases also checked the edition code.

## Engine class registration

The class registers itself at static-init time as engine **ClassID
`0x5E` = 94** in the standard `CDSResInfo`-style class registry
already documented in `dsm_file_format.md`:

| Register field | Value | Notes |
|---|---|---|
| Class ID            | `0x5E` (94)              | passed as `push 0x5e` in the init stub |
| Factory function    | `0x00434930`             | `malloc(0x28); InitializeMembers(p)` |
| In-place ctor       | `0x00434540`             | sets the four vptrs, zeros the strings, calls `SetDate(0,1,1)` |
| Most-derived dtor   | `0x00434670`             | releases both `CDsString` fields |
| Scalar-deleting dtor| `0x004349A0`             | dtor + `free(this)` thunk |
| Init stub           | `0x0047D1D0`             | registers ID 94, the `CDSObject` base and the factory |
| Follow-up stubs     | `0x0047D200..0x0047D260` | 3 auxiliary registrations linking secondary interface tags into the same slot |
| Registry slot       | `0x004B7F48` (BSS)       | `CDSResourceSign::classInfo` |
| Base class          | `0x004B7BFC` (BSS)       | `CDSObject::classInfo` |

The resource reader resolves ID 94 through
`ClassRegEntry::InitializeByClassId` (`0x0042EF00`). It checks the ID
cache first, then walks the list of registered classes.

## Class shape (`sizeof = 0x28` = 40 bytes)

The factory at `0x00434930` allocates the object. The constructor at
`0x00434540` receives the complete object pointer.

```
+0x00  CDSObject vptr       0x00487510
+0x04  IDSStreamable vptr   0x004874F4
+0x08  IDSResource vptr     0x004874DC
+0x0C  CDSResInfo*          info = 0
+0x10  IDSReferenced vptr   0x004874C8
+0x14  int                  referenceCount = 1
+0x18  CDate                date, set to year 0, month 1, day 1
+0x1C  CDsString            content
+0x20  CDsString            copyright
+0x24  uchar                editionCode
+0x25  uchar[3]             padding
```

The stream methods receive an `IDSStreamable*` at offset `+0x04`.
Their date, content, copyright and edition offsets are therefore
`+0x14`, `+0x18`, `+0x1C` and `+0x20` relative to that pointer.
The constructor and destructor use complete-object offsets.

### Stream helpers and methods

| Address | Role |
|---|---|
| `0x0042E680` | `CDate::Read` |
| `0x0042E6A0` | `CDate::Write` |
| `0x00434310` | `Serialize` writes the date, both strings and the edition code |
| `0x004343A0` | `Deserialize` reads the date, both strings and optionally the edition code |
| `0x00434540` | in-place ctor |
| `0x004345C0` | `GetObjectClassTable` returns `&CDSResourceSign::classInfo` |
| `0x004345D0..0x004345F0` | three adjustor thunks for the scalar-deleting dtor on sub-objects at `+4 / +8 / +16` |
| `0x00434610` | `Release()` (refcount-or-destroy on primary subobject) |
| `0x00434640..0x00434660` | three adjustor thunks for `Release()` |
| `0x00434670` | most-derived dtor body |
| `0x004349A0` | scalar-deleting dtor |

## On-disk format (61 bytes for the shipping tutorial)

The tutorial record is `unpacked/tutorial_eap/res_0000100000_94_Sign.bin`.

```
offset  size  field                  example value
+0x00   u32   dwPackedDate           0x003EB297  -> 2006-10-23
+0x04   u32   cchContent             10
+0x08   u8[]  wszContent (UTF-16LE)  "Tutorial 1"           (20 bytes)
+0x1C   u32   cchCopyright           14
+0x20   u8[]  wszCopyright (UTF-16LE)"SleepTeam Labs"       (28 bytes)
+0x3C   u8    editionCode            0x00
```

**Date packing.** Engine helper at `0x0042E7B0` (`CDate::SetDate(year,
month, day)`) packs the date with `(year << 11) | (month << 6) | day`.
The first four bytes in `orig/tutorial.eap` after the Sign marker are
`97 B2 3E 00`. The table shows how the game reads them.

| field  | bits          | value |
|--------|---------------|-------|
| year   | `[31:11]`     | `0x7D6` = 2006 |
| month  | `[10:6]`      | `0x0A`  = October |
| day    | `[5:0]`       | `0x17`  = 23 |

The editor counts UTF-16 code units in both strings and writes a zero
edition code (`editor_il_spy/Editor.ResourceItems/ResourceSign.cs`,
`Write` and `WriteString`). The eight Sign records in the 1.00 and
Combat Pillows 1.4 archives store one byte per character.

### Edition code and publication date

`CDSResourceSign::Deserialize` compares the record date with 2002-03-13
at `0x004343DA`. It reads the edition byte on or after that date.
`Serialize` always writes the byte. Older records can contain the byte
even when the reader skips it. The 1.00 copy of `weapons.eap` is dated
2002-03-08 and ends its record with `0x01`.

For external packs dated on or after 2002-03-13, Bulánci 1.20 checks
for edition 1 at `0x00402082` and Combat Pillows 1.4 checks for edition 2
at `0x004020D2`. Both compare the byte at complete-object offset `+0x24`.
Bulánci 1.80 still reads this field but checks only the date for admission.

## Why the shipping master pack has no `Sign` record

```
$ grep '"className":' unpacked/overlay/_manifest.json | sort -u
  "className": "AudioBank"
  "className": "AudioBankIndex"
  "className": "BitmapJPEG"
  "className": "BitmapJpegAnim"
  "className": "BitmapSpecial"
  "className": "BitmapSprite"
  "className": "DsmInner"
  "className": "MouseCursor"
  "className": "Mp3"
  "className": "Script"
  "className": "Poem"
  "className": "HistoryScript"
```

The embedded pack has no `Sign` record. The editor places one at
resource ID `100000` in `tutorial.eap`.

```
res_0000100000_94_Sign.bin       <-- this class, this format
res_0000100001_21_BitmapJPEG.bin
res_0000100002_21_BitmapJPEG.bin
res_0000100003_48_Mp3.bin
res_0000100004_28_BitmapSpecial.bin
res_0000100005_28_BitmapSpecial.bin
res_0000100006_28_BitmapSpecial.bin
res_0000100007_28_BitmapSpecial.bin
res_0000100008_28_BitmapSpecial.bin
res_0000100009_2026_Script.bin
```

### External pack admission in 1.80

`CBulanci::OpenPackStream` (`0x00401D80`) scans the external pack's
directory backwards until it finds a class 94 entry. It accepts the pack
if the record's publication date is at least 2006-01-16. A missing record
or an earlier date causes rejection, with no search for another record.
The embedded pack skips this check.

## Renames / labels / comments applied via Ghidra MCP

### Function renames

| Address | Old | New |
|---|---|---|
| `0x00434540` | `FUN_00434540`              | `CDSResourceSign::InitializeMembers` |
| `0x00434930` | `CreateObject` (library dupe) | `CDSResourceSign::InitializeAndAllocate` |
| `0x00434670` | `FUN_00434670`              | `CDSResourceSign::HandleDestructInstance` |
| `0x004349A0` | `FUN_004349a0`              | `CDSResourceSign::HandleScalarDelete` |
| `0x004345C0` | `FUN_004345c0`              | `CDSResourceSign::GetClassRegistry` |
| `0x00434310` | `FUN_00434310`              | `CDSResourceSign::WriteToStream` |
| `0x004343A0` | `FUN_004343a0`              | `CDSResourceSign::ReadFromStream` |
| `0x0042E680` | `FUN_0042e680`              | `CDSResourceSign::ReadDateField` |
| `0x0042E6A0` | `FUN_0042e6a0`              | `CDSResourceSign::WriteDateField` |
| `0x00434610` | `FUN_00434610`              | `CDSResourceSign::HandleRefcountRelease` |
| `0x004345D0` | `FUN_004345d0`              | `CDSResourceSign::AdjustThisAndScalarDeleteVtable2` |
| `0x004345E0` | `FUN_004345e0`              | `CDSResourceSign::AdjustThisAndScalarDeleteVtable3` |
| `0x004345F0` | `FUN_004345f0`              | `CDSResourceSign::AdjustThisAndScalarDeleteVtable4` |
| `0x00434640` | `FUN_00434640`              | `CDSResourceSign::AdjustThisAndRefcountReleaseVtable2` |
| `0x00434650` | `FUN_00434650`              | `CDSResourceSign::AdjustThisAndRefcountReleaseVtable3` |
| `0x00434660` | `FUN_00434660`              | `CDSResourceSign::AdjustThisAndRefcountReleaseVtable4` |
| `0x0047D1D0` | (no function)               | `RegisterCDSResourceSignAsClass94` (3-arg main registration) |
| `0x0047D200` | (no function)               | `RegisterCDSResourceSignAuxClass1` (linked to `g_pCDSResourceSignClassNode`) |
| `0x0047D230` | (no function)               | `RegisterCDSResourceSignAuxClass2` |
| `0x0047D260` | (no function)               | `RegisterCDSResourceSignAuxClass3` |

The `AdjustThisAnd...VtableN` names look long because the MCP guardrails
reject token-subsets of `HandleScalarDelete` / `HandleRefcountRelease`;
the verb `AdjustThis` captures the actual MSVC behaviour (each thunk is
a `sub this, N; jmp <main>` adjustor for the sub-object at offset N).

### Data / RTTI labels

| Address | Label |
|---|---|
| `0x004B7F48` | `g_pCDSResourceSignClassNode` (the `{next, name, id=0x5e, ctor, 0}` registry record) |
| `0x0048750C` | `CDSResourceSign_vftable` (primary, offset 0) |
| `0x004874F0` | `CDSResourceSign_vftable_Vtable2_Offset4` |
| `0x004874D8` | `CDSResourceSign_vftable_Vtable3_Offset8` |
| `0x004874C4` | `CDSResourceSign_vftable_Vtable4_Offset16` |
| `0x004A4504` | `CDSResourceSign_COL_Vtable1` (Complete Object Locator, primary) |
| `0x004A45A0` | `CDSResourceSign_COL_Vtable2_Offset4` |
| `0x004A45B4` | `CDSResourceSign_COL_Vtable3_Offset8` |
| `0x004A45C8` | `CDSResourceSign_COL_Vtable4_Offset16` |
| `0x004A4518` | `CDSResourceSign_ClassHierarchyDescriptor` |
| `0x004A4528` | `CDSResourceSign_BaseClassArray` (8 entries) |
| `0x004AFEF8` | `CDSResourceSign_RTTITypeDescriptor` (string `.?AVCDSResourceSign@@`) |

### Plate comments

Plate comments now live on `InitializeMembers` (0x00434540),
`InitializeAndAllocate` (0x00434930), `WriteToStream` (0x00434310),
`ReadFromStream` (0x004343A0), and `RegisterCDSResourceSignAsClass94`
(0x0047D1D0). Each one cross-references this document and spells out
the algorithm / parameters / on-disk layout so the next reader doesn't
have to chase the chain again.

## Suggested STATUS.md tier upgrade

`Resource signing` was filed under "Confidence: Empty" with `Algorithm,
key handling, what it's used for` as the open questions. All three are
now closed. The tutorial example is
`unpacked/tutorial_eap/res_0000100000_94_Sign.bin`.
