# GEDCOM 5.5.1 support

Echelon supports a practical subset of GEDCOM 5.5.1. Import ignores records
and tags outside this table. Export is deliberately stopped when the database
contains records that the current writer cannot preserve; see the export
limits below.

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
| Sources | `SOUR`, `TITL`, `TEXT`, `NOTE` | `SOUR`, `TITL`, `TEXT` | Source records and citations on supported events are included. `NOTE` can supply source detail on import. |

## Current export limits

Export stops before writing when the database contains facts and their
citations, enriched source metadata, media records, or parent-child links
whose relationship types disagree between parents in the same family. These
records do not yet have a complete round-trip representation in the writer.
The database is unchanged when export is stopped.

Other app data, including private notes, research tasks, structured places,
repositories and collections, and unsupported GEDCOM records or subordinate
tags, is not part of this subset. Import does not currently report each
ignored tag, so retain the original GEDCOM file when those records matter.
