# Changelog

## Unreleased

### Added
- Profile Overview can export print-ready HTML ancestor and descendant
  reports: every recorded relative on that side of the tree, grouped by
  generation, with events, facts, and cited source titles. The Sources tab
  can export a standalone source list covering every source in the database
  and any linked repository or collection, independent of any one person.
- Printable reports (family group sheet, ancestor report, descendant report,
  source list) now offer a Letter or A4 page size for printing or saving as
  PDF, and the three person-focused reports share an "Exclude people
  without a recorded death date" privacy option that omits anyone so
  excluded, treating them as possibly living.
- Added `cargo-deb` packaging: `cargo deb` now builds a `.deb` with a
  desktop entry, hicolor app icons, and dependency hints for the windowing
  and graphics libraries the GUI loads at runtime.
- Tree view's **Export PNG…** saves any chart mode (ancestor, descendant,
  hourglass, fan, or family group) as a bitmap image alongside the existing
  SVG export.
- GEDCOM import now lets you choose who to bring in instead of always
  importing everyone in the file: every incoming person gets a checkbox
  (defaulting on), a "+ family" shortcut selects their parents, children,
  and spouses from the same file in one click, and anyone who matches an
  existing person by name defaults to unselected so re-importing a file
  doesn't quietly create duplicates. "Select all" and "Select none" cover
  the common cases in one click.

### Fixed
- GEDCOM import now resolves a shared note referenced by pointer (GEDCOM
  5.5.1's pointer-style `NOTE` record, and GEDCOM 7.0's renamed `SNOTE`)
  instead of importing the literal `@xref@` pointer text as the note. This
  also makes reading a GEDCOM 7.0 file practical: the tag structure Echelon
  understands didn't otherwise change between 5.5.1 and 7.0.

## [0.2.0] - 2026-12-30

### Fixed
- Schema upgrades to v11–v13 (source metadata, fact status, date qualifier)
  no longer fail with a "duplicate column" error when a database's recorded
  `user_version` lags behind columns it already has. Those steps now check
  for an existing column first, matching the v7/v8 upgrades; the v14 upgrade's
  `fact_place` table creation is likewise idempotent.
- GEDCOM export previously dropped a person's free-text notes with no
  warning at all. They now round-trip through a level-1 NOTE tag.

### Added
- Profile Overview can export a print-ready HTML family group sheet with the
  selected person, immediate family, events, facts, and cited source titles.
  Open it in a browser to print or save as PDF.
- A Places view groups birth/death, event, and fact places without changing
  their recorded text. Facts with structured coordinates and records with
  matching place text appear on a local coordinate map.
- Profile timelines now include recorded facts alongside life events, mark
  approximate/bounded dates, and filter by person, immediate family, place,
  and source.
- Tree view now switches between ancestor, descendant, hourglass, fan, and
  family group charts. Shared ancestors appear once, non-biological parent
  links are labeled, and SVG export follows the selected chart mode.
- GEDCOM export now offers controls to omit people without a recorded death
  date and to include private notes/research text. Living-person filtering
  removes linked records; a separate control governs unsupported records that
  cannot be safely inspected. Research checklist items remain local and are
  not exported.
- A Database validation view runs SQLite `integrity_check` and
  `foreign_key_check`, groups broken references by table, and previews rows
  affected by safe repair. Repair takes a full backup first, clears broken
  optional references, and removes orphaned required rows and citations inside
  a transaction. SQLite page corruption and unknown foreign-key shapes are
  reported without attempting automatic edits.
- A Duplicate comparison view compares two people side by side and previews
  field fill-ins, merged notes, family-link moves or coalesces, citations,
  facts, events, research tasks, and media links. A merge keeps the selected
  record, adds the duplicate's name and aliases, fills only missing vital
  fields, combines distinct notes, and moves attached data in one undoable
  action. Self-links and conflicting family-link details block the merge.
- GEDCOM import now stages a preview before writing to the database. It shows
  counts for people, links, partnerships, events, facts, sources, repositories,
  collections, media, and opaque records, plus exact-name duplicate candidates
  and possible conflicts in recorded vital details. The preview uses the
  parsed file that will be imported after confirmation; candidates are not
  merged automatically.
- GEDCOM source records now preserve Echelon's free-text source metadata:
  source type, creator, publication, repository wording, date, transcription,
  research notes, and quality. Standard `AUTH` and `PUBL` fields are used for
  creator and publication; Echelon extension tags carry the other fields that
  GEDCOM 5.5.1 does not define. Reusable repositories and source collection
  links and collection records now round-trip using `REPO`, `CALN`, and the
  Echelon `_COLL` record extension.
- Imports retain unsupported top-level GEDCOM records as opaque text blocks
  in the current database and include them on later exports. The import notice
  warns that unrecognized subordinate tags are ignored and opaque-record
  cross-references to imported records may need review. Schema v22 adds the
  undoable `gedcom_opaque_record` table.
- GEDCOM export and import now round-trip facts and their citations, date,
  place (including the separately-recorded structured place and its
  coordinates), note, and evidence status. Facts write as a generic FACT tag
  with a TYPE subordinate so any free-text fact kind round-trips exactly;
  importing a third-party file also recognizes standard attribute tags
  (OCCU, RELI, EDUC, and others) as facts. This removes the guard that used
  to stop export whenever any fact existed.
- GEDCOM export and import now round-trip parent-child relationship type
  (via the standard FAMC/PEDI tag, with a stable non-standard PEDI word for
  the three types 5.5.1 has no tag for) and marriage partnership type (via
  the standard MARR/TYPE subordinate). A child whose parents disagree on
  its relationship type still stops export, since GEDCOM has only one PEDI
  per child/family link; every other case that used to stop export for
  either field now exports normally. Importing an unrecognized MARR TYPE
  value from another program maps to "Unknown" rather than failing the
  import.
- A Media tab on each profile manages images, documents, audio, and video
  by reference: a file path, a kind, an optional caption, date, place, and
  source link, free-text notes (a transcription or description), and links
  to any number of people. The original file is never copied, moved, or
  edited. Images show an inline thumbnail and a larger "View" preview;
  every record shows a warning with a "Locate file…" picker when its path
  no longer resolves. Schema v21 adds the `media` and `media_person`
  tables. Deleting a person or source detaches its link; deleting a media
  record never touches the file on disk. GEDCOM `OBJE`/`FILE` references now
  round-trip its path, kind, caption, date, place, source, notes, and people.
- Research checklist items now carry a priority (High/Medium/Low), a due
  date, a place, an optional link to a second ("related") person, an
  optional source link, and a completion note filled in once marked done.
  A new Research queue view (alongside Relationship review) lists every
  open item across the whole tree, sorted by priority then due date, with a
  detail editor for those fields and a collapsible completed-items section.
  Schema v20 adds the columns; deleting the related person or source
  detaches the link rather than removing the item.
- Reusable Repository (name, address, URL, contact, notes) and Collection
  (an optional repository link, name, description) records, managed from a
  "Repositories & collections" section on the Sources tab. A source can link
  to one of each via pickers alongside its other metadata, independent of
  the free-text repository field it already had. Deleting a repository or
  collection detaches it from anything that referenced it without deleting
  that record. Schema v19 adds the tables and the source columns. GEDCOM
  export stops whenever a source carries either link, the same guard pattern
  used for its other enriched metadata, until a round-trip is built under
  Milestone 5.
- A Relationship review view scans the whole tree for parent/child cycles,
  impossible dates (death before birth, a child older than a parent, a
  marriage outside either spouse's lifetime), duplicate same-date marriage
  records, and contradictory links (a pair recorded as both spouses and
  parent/child, or a child with more than two biological parents). It only
  reports what it finds and links back to each person's profile; nothing is
  changed automatically. Completes Milestone 3.
- A profile's Family tab lists full, half, and step siblings: full and half
  are based on shared parents, step on a parent's partnership with someone
  who is not also a parent. Any relationship type other than Biological on a
  shared-parent link is called out so the label never overclaims a blood
  relation where the record does not support one.
- Marriages carry a partnership type (Marriage, Civil union, Religious union,
  Informal, or Unknown), chosen when linking a spouse and editable afterward
  from the Spouses & marriage card; non-Marriage types show beside the link.
  Existing marriages default to Marriage. Schema v18 adds the field; the undo
  history now tracks changes to it. GEDCOM export stops while a non-Marriage
  partnership type is present, the same guard already used for parent/child
  relationship types, facts, and enriched source metadata, since the current
  export path has no field to carry it, tracked under Milestone 5.
- Parent/child links carry a date, place, note, and multiple source
  citations, editable from the Family tab alongside the relationship type,
  mirroring the Facts tab's citation workflow. Schema v17 adds the fields
  and a `parent_child_source` citation table; a citation cascades away if
  its source or its relationship link is removed, and both are undoable.
- Parent/child links carry a relationship type (Biological, Adoptive, Step,
  Foster, Guardian, or Other), editable from the Family tab's Parents and
  Children lists; non-Biological types show beside the link. Existing links
  upgrade to Biological automatically. Schema v16 adds the field; the undo
  history now tracks changes to it. GEDCOM export stops while a
  non-Biological relationship is present, the same guard already used for
  facts and enriched source metadata, since the current export path has no
  field to carry it (GEDCOM's PEDI tag is the natural fit, tracked under
  Milestone 5).
- Facts profile claims are grouped by kind, in order of each kind's first
  recorded appearance, with a flagged heading ("N conflicting claims on
  record") whenever more than one claim shares a kind, so conflicting claims
  and their citations stay together instead of listing in plain creation
  order. Completes Milestone 2.
- A source-quality classification (Original, Derivative, Authored, Uncertain,
  or unspecified) on the Sources tab, kept separate from the free-text source
  type and from the title/detail wording the user entered. GEDCOM export stops
  while a rated source is present, same as other enriched source metadata.
  Schema v15 adds the field.
- A Facts profile tab for separate claims with raw date/place text, notes, and
  multiple source citations. Fact records are searchable and undoable; schema
  v10 adds fact and citation tables.
- Structured source metadata for source type, creator, publication, repository,
  source date, locator, transcription, and research notes. Schema v11 adds these
  fields while preserving existing source titles and details.
- Fact conclusion statuses (Working, Supported, Disputed, Rejected) are stored
  separately from the claim text and citations; schema v12 adds the status field.
- Fact dates retain their raw text and now have a separate qualifier: Exact,
  About, Before, After, Between, or Year only. Schema v13 adds the qualifier.
- Facts can carry optional structured locality, region, country, latitude, and
  longitude alongside the original place wording. Coordinates are range checked;
  schema v14 adds the structured place table.
- Favorite toggle beside a person's profile name.
- Ctrl/Cmd+K focuses People search from anywhere in the app.
- Enter opens the first filtered person from the focused People search field.
- Escape clears the focused People search field.
- Per-person research checklists with undoable add, edit, complete/reopen, and remove
  actions. Schema v9 adds checklist storage and preserves all prior data.
- Research checklist text is included in People search and its match reason.
- Search matches in notes and research items open the corresponding profile tab.
- Profile tabs show when notes exist and how many research items remain open.
- Unsaved note drafts stay attached to their person while navigating profiles.
- Ctrl/Cmd+S saves the selected person's unsaved note draft.
- Unsubmitted research checklist items also stay attached to their person while navigating.
- Enter submits a nonempty Research checklist item from its text field.
- A Notes profile tab with searchable, undoable per-person notes stored in each
  database. Schema v8 adds the field without changing existing people.
- Persistent person favorites with a one-click People sidebar filter. Favorite
  changes are recorded in Recent edits and can be undone; schema v7 migration
  preserves existing records and takes the usual pre-upgrade snapshot.
- People sidebar filters for All, Favorites, and the ten most recently opened
  profiles in the current database session.
- Export the selected ancestor/descendant tree as a theme-matched, scalable SVG
  image, using the file browser to choose its destination.
- GEDCOM import/export for individual life events, associated people, source
  records, and event citations.
- Research panel source filter across titles and source details.
- Searchable source selector for event citations.
- Profile dashboard controls for adding life events and sources, citing a
  source on a new event, reviewing a person's events and citations, editing
  events from either linked profile, editing sources, linking an event to
  another person with clickable profile navigation, and removing records with
  confirmation and source citation cleanup.
- Recent edits view showing all retained actions, timestamps, affected people,
  before/after details and Applied/Undone status. Undo/redo through a chosen entry
  runs atomically; schema v6 preserves older undo history during migration.
- Automatic SQLite backups before editing, periodically during changes, before
  imports/person deletions, and before upgrades. Retains 10 snapshots per file;
  Database → Backups can create a snapshot or restore a separate recovered copy.
- Persistent undo/redo for 50 saved actions per database (schema v5), including
  atomic imports and deletion recovery, toolbar controls, and keyboard shortcuts.
- Four recent databases below the current database, with direct opening, folder
  paths for disambiguation, and history remembered across restarts.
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
- Profile life events now sort by the year, month, and day found in recorded
  dates, with undated or unrecognized dates at the end.
- Reorganized the Profile view into Overview, Family, Timeline, and Sources
  tabs (previously everything rendered in one long scroll), with a header
  summary line (parents, spouse, child count). Renamed the sources panel from
  "Research" to "Sources" to match what it manages.
- Restored cursor resizing on all edges and corners of the themed window.
- Removed the default Open database browser. Browse beside Recent databases opens
  it on demand, while Create/Import/Export remain compact actions below recents.
- Separate highlighted Current database and Recent databases sections. New
  database names receive .ech automatically and clear after successful creation.
- Database uses one panel with a fixed action list and an adjacent task area,
  replacing the landing screen, nested menu and Back navigation.
- Simplified Database to a summary with Open/Create actions and an Import / Export
  menu; file browsing appears on demand with one location bar and a Locations menu.
- Database is now the first main view before Profile and Tree view; file tasks
  render in the central panel while the People sidebar remains visible.
- Parent and spouse pickers share a searchable dropdown that stays open while
  typing, supports names/alternate names/IDs, and resets scroll when filtering.
- Database picker rebuilt as a tabbed window (Open / New / Import GEDCOM /
  Export GEDCOM), one task at a time, flat themed file lists instead of a single
  stacked scroll.
