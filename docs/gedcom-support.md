# GEDCOM 5.5.1 and 7.0 support

Echelon supports a practical subset of GEDCOM 5.5.1. Unknown top-level
records are retained as opaque text blocks for later export. Unknown
subordinate tags inside supported records are ignored. Export is stopped when
the database contains a record shape that the writer cannot preserve; see the export limits
below.

Reading is version-agnostic rather than gated on the header's declared
`GEDC`/`VERS`: the level/tag structure covered by the table below did not
change between GEDCOM 5.5.1 and 7.0, so a 7.0 file (UTF-8 only, no `CONC`
lines, and the same `INDI`/`FAM`/`SOUR`/`PEDI`/`MARR` tags) imports the same
way a 5.5.1 file does. The one structural difference Echelon specifically
accounts for is shared notes: 5.5.1 allows a `NOTE` record referenced by
pointer, and 7.0 renames that record `SNOTE` and makes it the only form a
shared note takes; both are resolved into the referencing record's note text
(joining any `CONT`/`CONC` lines inside the shared record), falling back to
the raw pointer text if it doesn't resolve rather than losing it silently.
Export always writes GEDCOM 5.5.1, which every GEDCOM 7.0 reader can still
read; Echelon does not yet write GEDCOM 7.0 or its `SCHMA` extension-tag
declarations.

## Supported tags

| Data | Imported | Exported | Notes |
| --- | --- | --- | --- |
| Header and file end | `HEAD`, `TRLR` | `HEAD`, `TRLR` | Export identifies Echelon and declares GEDCOM 5.5.1 / UTF-8. |
| People | `INDI`, `NAME`, `SEX` | `INDI`, `NAME`, `SEX` | Additional `NAME` entries become aliases. Export maps the final name token to the surname. |
| Birth and death | `BIRT`, `DEAT`, `DATE`, `PLAC` | `BIRT`, `DEAT`, `DATE`, `PLAC` | Date and place text is retained as entered. |
| Other individual events | Level-1 event tags, `EVEN`, `DATE`, `PLAC`, `TYPE`, `ASSO`, `SOUR` | Event tags, `EVEN`, `DATE`, `PLAC`, `TYPE`, `ASSO`, `SOUR` | Unknown level-1 tags are treated as event kinds on import. Export uses `EVEN` plus `TYPE` for kinds that do not fit a four-character alphanumeric tag. |
| Family links | `FAM`, `HUSB`, `WIFE`, `CHIL`, `FAMC`, `FAMS` | `FAM`, `HUSB`, `WIFE`, `CHIL`, `FAMC`, `FAMS` | Families are reconstructed from parent-child links. Export has two parent slots per family record. |
| Parent-child type | `PEDI` under `FAMC` | `PEDI` under `FAMC` | Adoptive and foster use standard values. Step, guardian, and other use stable lowercase values because GEDCOM 5.5.1 has no standard values for them. Biological is the default and is omitted. |
| Partnerships | `MARR`, `DATE`, `PLAC`, `TYPE`, `SOUR` | `MARR`, `DATE`, `PLAC`, `TYPE`, `SOUR` | Marriage, civil union, religious union, informal, and unknown types are represented. Unknown imported type labels normalize to Unknown. |
| Facts | `FACT`, `TYPE`, `DATE`, `PLAC`, `NOTE`, `SOUR`, `PAGE`, `_STATUS`, `_LOCALITY`, `_REGION`, `_COUNTRY`, `_LATITUDE`, `_LONGITUDE`; common attributes such as `OCCU`, `RELI`, `EDUC` | `FACT`, `TYPE`, `DATE`, `PLAC`, `NOTE`, `SOUR`, `PAGE`, Echelon extension tags | Fact kind, claim, date/place, note, status, structured place, and citations round-trip. |
| Person notes | `NOTE`, `SNOTE` (shared, by pointer) | `NOTE` | A pointer-style `NOTE` (5.5.1) or `SNOTE` (7.0) resolves to its shared record's text, joining that record's own `CONT`/`CONC` lines. A note written directly inline (not shared) is read as a single line; continuation records on it are not interpreted. |
| Sources | `SOUR`, `TITL`, `TEXT`, `NOTE`, `AUTH`, `PUBL`, Echelon extension tags | `SOUR`, `TITL`, `TEXT`, `AUTH`, `PUBL`, Echelon extension tags | Source type, creator, publication, repository wording, date, transcription, research notes, and quality are preserved. Source-level `NOTE` can supply detail on import. |
| Repositories and collections | `REPO`, `NAME`, `ADDR`, `CONT`, `WWW`, `PHON`, `NOTE`, source `REPO`/`CALN`/`_DESC`/`_COLLECTION`, `_COLL` | `REPO`, `NAME`, `ADDR`, `WWW`, `PHON`, `NOTE`, source `REPO`/`CALN`/`_DESC`/`_COLLECTION`, `_COLL` | Reusable collection records use Echelon's `_COLL`; a source's collection is also represented as `CALN` and references the collection record. Repository contact/address are emitted as simple text fields. |
| Media | `OBJE`, `FILE`, `FORM`, `TITL`, `_KIND`, `_DATE`, `_PLAC`, `_SOUR`, `_NOTE` | `OBJE`, `FILE`, `FORM`, `TITL`, Echelon extension tags | Media paths are references; files are not copied. Person links use `INDI` → `OBJE @xref@`. Missing kind values are inferred from the file extension, defaulting to Document. |
| Unsupported top-level records | Any unrecognized level-0 record and its subordinate lines | Preserved text block, emitted before `TRLR` | Records are stored with the database and included in export. Echelon does not remap cross-references inside these blocks to IDs assigned during import; links to imported people or records may need review. |

## Current export limits

Export stops before writing when parent-child relationship types disagree
between parents in the same family, because GEDCOM has one `PEDI` value per
child/family. This is the only currently guarded Echelon data shape in the
covered subset. The database is unchanged when export is stopped.

Research tasks and unrecognized subordinate tags inside supported records are
not retained. The import notice reports how many unsupported top-level records
were preserved and warns that subordinate tags are ignored and opaque-record
cross-references may need review. Keep the original GEDCOM file when those
details matter.
