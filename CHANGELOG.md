# Changelog

## Unreleased

### Added
- Co-parent spouse suggestions with shared-child counts, one-click linking, and
  automatic preselection when exactly one unlinked candidate exists.
- Spouse linking on profiles with optional marriage date/place, clickable spouse
  navigation, confirmed unlinking, and GEDCOM marriage import/export including
  couples without children.
- Event/source data model (schema v4): life events (marriages link both
  spouses through one record; census, baptism, etc. attach to one person) and
  source citations (each event may cite one source). Store CRUD for both;
  deleting a source clears citations but keeps events; deleting a person removes
  events where they are the person or the partner. Storage layer only — not yet
  editable in the GUI.

### Changed
- Parent and spouse pickers share a searchable dropdown that stays open while
  typing, supports names/alternate names/IDs, and resets scroll when filtering.
- Database picker rebuilt as a tabbed window (Open / New / Import GEDCOM /
  Export GEDCOM), one task at a time, flat themed file lists instead of a single
  stacked scroll.
