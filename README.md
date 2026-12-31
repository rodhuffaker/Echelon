# Echelon

A standalone Rust genealogy application for desktop.

GEDCOM import and export support a documented subset of GEDCOM 5.5.1, and
import also reads GEDCOM 7.0 files (export always writes 5.5.1, which every
7.0 reader can still open). See the [supported-tag matrix](docs/gedcom-support.md)
for the records Echelon preserves and the conditions that stop an export.

## Getting started

Run on a desktop with Rust installed:

```
cargo run --release
```

Local development checks:

```
cargo fmt --check
cargo test
cargo check
```

Run the synthetic 10,000-person search benchmark with:

```
cargo test --release --bin echelon benchmark_repeated_search_frames -- --ignored --nocapture
```

### Building a .deb package (Debian/Ubuntu)

```
cargo install cargo-deb   # once
cargo deb
```

This builds a release binary and packages it with a desktop entry and
hicolor icons (`packaging/echelon.desktop`, `packaging/icons/`) into
`target/debian/echelon_<version>-1_amd64.deb`. Install it with
`sudo apt install ./target/debian/echelon_*.deb` (or `dpkg -i`, then
`apt-get install -f` to pull in any missing windowing/graphics libraries).

## Features

### People and search

- Add people, mark favorites for quick access, and switch the People sidebar
  between All, Favorites, and recently opened profiles.
- Search by primary or alternate names, ID, birth/death dates and places,
  linked parents or children, private notes, research checklist items, and
  fact claims. Terms can span fields (a person's name plus a parent's name,
  or a surname plus a birth year) and results say what matched.
- Alternate names (nicknames or spelling variants) can be added or removed
  on a person's profile and persist across restarts.
- Ctrl/Cmd+K focuses the search field from anywhere in the app, and the
  **+** button beside People adds someone new.
- New people are saved immediately to a SQLite database, optionally
  recording birth place and sex at creation. Dates are stored exactly as
  entered, not parsed or verified against sources.

### Family and relationships

- The Family section links existing people, navigates between relatives,
  and removes a mistaken parent-child link only after explicit confirmation
  (neither person is deleted).
- A person can be deleted outright (with confirmation); this removes them
  along with their aliases and every family link they were part of, leaving
  everyone else intact.
- **Spouses & marriage → Link a spouse** chooses an existing person and
  optionally records a marriage date/place. Marriage links appear on both
  profiles, support multiple spouses, and can be unlinked with confirmation.
- Spouse suggestions use existing parent/child links: co-parents appear
  under **Suggested from shared children** with a one-click **Link spouse**
  button. A single candidate is preselected in the marriage form; multiple
  candidates remain available to choose from. Already-linked spouses are
  excluded, and suggestions are cached and refreshed when family data
  changes.

### Profile, timeline, and sources

The Profile view shows the selected person across seven tabs — Overview
(vital details, aliases, edit/delete), Family (spouses, the
parent/selected-person diagram, and parent/child linking), Timeline (events
and facts, filtered by person, family, place, and source), Sources
(citations), Notes (searchable private notes), Research (per-person
checklist), and Facts (claims with multiple source citations) — with a
header summarizing parents, spouse, and child count.

- The database stores dated/placed life events (marriages link both
  spouses through one record; census, baptism, etc. attach to one person)
  and source citations (each event may cite one source); these persist and
  are carried through person deletion.
- Timeline combines life events and facts, marks approximate and bounded
  dates, and filters by person, immediate family, place, and source; events
  can be added/edited, linked to another person, and cite a source.
- Sources lets you review, filter, add, and edit source citations, and
  remove non-marriage events from Timeline. Removing a source asks for
  confirmation and clears its citations while preserving the events.
- **Places** groups original place text from birth/death details, events,
  and facts. A local coordinate map plots facts that already have
  structured latitude and longitude, plus other records with matching place
  text; it does not geocode text or modify the recorded wording.

### Tree views and reports

Tree view offers ancestor, descendant, hourglass, fan, and family group
charts, with up to four generations, compact lifespans, clickable nodes
that re-center the chart, labels for non-biological parent links, and
shared ancestors shown once.

- **Export SVG…** saves the selected person's current chart as a scalable,
  theme-matched SVG image; **Export PNG…** saves the same chart as a bitmap.
- From a person's Overview, **Export family group sheet…** saves a
  print-ready HTML report of the person, immediate family, events, facts,
  and cited source titles.
- **Export ancestor report…** / **Export descendant report…** save every
  recorded relative on that side of the tree, grouped by generation, in the
  same format.
- The Sources tab's **Export source list…** saves a standalone HTML list of
  every source in the database with its metadata and any linked repository
  or collection.
- Every HTML report offers a Letter or A4 page size, and the three
  person-focused reports share an "Exclude people without a recorded death
  date" privacy option that omits anyone so excluded (treated as possibly
  living) by name, date, place, event, and fact — the report's own focus
  person is always shown in full.
- Open any of these HTML files in a browser to print them or save as PDF.

### GEDCOM import and export

- GEDCOM files (`.ged`/`.gedcom`) import into the current database from the
  Database view: individuals, their sex and birth/death date/place, extra
  names (as aliases), life events and citations, source records, and
  husband/wife/child relationships are added to the people already present
  (nothing existing is removed). Import is atomic — on any error, nothing
  is written.
- Import previews record counts, exact-name duplicate candidates, and
  possible conflicts in vital details before adding records, and lets you
  choose who to actually bring in: every incoming person has a checkbox
  (checked by default, with "Select all"/"Select none" for the common
  cases), a "+ family" shortcut per person adds their parents, children,
  and spouses from the same file, and anyone who matches an existing person
  by name starts unselected so re-importing a file doesn't create
  duplicates you'd then have to clean up.
- Unsupported top-level records are carried through to later exports; the
  preview and import notice explain limitations around unknown subordinate
  tags and cross-references.
- Export writes GEDCOM 5.5.1: families are reconstructed from the
  parent/child links (with FAMC/FAMS pointers); life events, associated
  people, source records, event citations, and spouse links/marriage
  dates/places (including couples without children) are included.
- Export can omit people without a recorded death date, private notes and
  research text, and unsupported records. Research checklist items are
  never exported.

### Duplicate detection and merging

The Duplicate comparison view shows two person records side by side and
previews profile, relationship, citation, event, research, and media
changes before an atomic, undoable merge. Self-links and conflicting
family-link details must be resolved before merging.

### Database validation and repair

Database validation checks SQLite integrity and foreign keys; safe
reference repair creates a full backup first and rolls back if validation
still fails.

### Undo, redo, and recent edits

- **Recent edits** lists the last 50 saved actions per database, including
  profile edits, names, favorites, research checklist changes, family
  links, person deletion, and whole GEDCOM imports. Entries include
  timestamps, affected people, Applied/Undone status, and expandable
  before/after details.
- Undo/Redo controls live on this screen; row controls can undo or redo
  through a selected entry, explicitly showing how many edits will change.
  Range operations are atomic and preserve dependency order. History
  survives restarts. A new edit after undo clears redo.
- Keyboard shortcuts: Ctrl/Cmd+Z, Ctrl/Cmd+Shift+Z, and Ctrl/Cmd+Y;
  focused text fields keep their own text undo.
- Older undo entries remain usable after a history-view upgrade; timestamps
  and descriptions that were never recorded are shown as unavailable.
  Large imports remain one edit; Details shows the first 200 record
  changes.

### Backups

- SQLite snapshots are created before the first change in each session,
  before the next change after 15 minutes, before GEDCOM imports and
  person deletions, and before schema upgrades. The latest 10 snapshots
  live in `<database filename>.backups` beside each database. If a
  required backup fails, the change is not saved.
- **Database → Backups** lists snapshots and provides **Back up now** and
  **Restore copy**. Restore creates and opens a separate recovered `.ech`
  file; the original stays intact. Backups include the entire database —
  sources, citations, relationships, and undo history.

### Database management

- The Database view has a highlighted Current database section, and a
  Recent databases section listing up to four other recently used files
  below it (click a filename to open it directly; folder paths distinguish
  similarly named files). History survives restarts in
  `recent-databases.txt` beside the application settings.
- Create database, Import GEDCOM, and Export GEDCOM actions sit below
  those sections. Names without an extension receive `.ech` automatically
  when creating a database, and the name field clears after success.
- File controls appear only for the chosen task, with one editable
  location bar, an Up button, a Locations menu, and a flat file list.
  Close dismisses the file controls.
- The database path appears when hovering over the filename in the
  Database view (on Linux, normally `~/.local/share/Echelon/family.ech`;
  macOS and Windows use their user application-data folders). Tree files
  use the `.ech` extension (a SQLite database identified by its schema, not
  its extension).
- The current schema is v22; upgrades take a snapshot of existing files
  first.
  - v11–v13 add structured source metadata, fact conclusion status, and
    date qualifiers
  - v14 adds structured place details while preserving original wording
  - v15 adds source-quality classification
  - v16–v18 add typed family links and partnerships
  - v19 adds reusable repositories and collections
  - v20 enriches research tasks
  - v21 adds media records
  - v22 retains unsupported top-level GEDCOM records for re-export

### Appearance

A "Theme" dropdown in the header offers thirteen color themes — seven dark
(Echelon, Forest, Plum, Midnight, Nord, Slate, Carbon) and six light (Sand,
Lavender, Indigo, Ocean, Rose, Graphite); the choice is remembered across
restarts (stored in `theme.txt` beside the database).

### Performance

The People list draws only visible rows; searches are reused until the
query or data changes. Tree layouts and labels are cached, and offscreen
tree nodes skip widget/text work. Edits, aliases, family links, imports,
deletions, and database switches invalidate these caches.

## Project layout

- `src/lib.rs` — the search core
- `src/main.rs` — the desktop shell (GUI)
