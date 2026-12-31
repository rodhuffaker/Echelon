# Echelon Development Plan

## Product goal

Build Echelon into a dependable, local-first genealogy program for recording
family relationships, documenting evidence, researching questions, exploring a
tree, and sharing accurate reports. A user should be able to move from an
unverified clue to a sourced conclusion without losing the original evidence
or the history of how the conclusion changed.

The app remains a standalone Rust desktop program with SQLite databases. It
does not modify RootsMagic data. The roadmap favors data integrity and useful
genealogy workflows over adding dashboard panels without a complete data path.

## Where the project is now

Echelon has people and alternate names, typed and dated parent-child links
with citations, spouse links with a partnership type, vital details, life
events, sources, one source citation per event, searchable facts with
multiple citations, per-person notes and research checklists, search,
ancestor/descendant tree view, a sibling display that distinguishes full,
half, and step relationships, a relationship-review screen for cycles,
impossible dates, duplicate marriages, and contradictory links, reusable
repository and collection records a source can link to, prioritized
research tasks with a cross-tree research queue, media attachments (images,
documents, audio, video) with thumbnails, a viewer, and missing-file
detection, GEDCOM import/export (now including relationship type,
partnership type, facts with their citations, and person notes),
undo/redo, backups, themes, and SVG tree export. The latest test run
passed 154 tests with 1 ignored.

The main limitations are structural: facts and citations are still relatively
simple, dates and places are mostly free text, and GEDCOM support is a
focused subset. A `cargo deb` build now produces an installable `.deb` for
Debian/Ubuntu (`packaging/echelon.desktop`, `packaging/icons/`); it is
unsigned and Debian/Ubuntu-only, and there is no release checklist or
upgrade/uninstall guidance yet (Milestone 7).

## Delivery principles

1. **Protect the family data.** Every schema change needs an upgrade path from
   supported older databases. Imports, merges, deletions, and restores must be
   atomic or recoverable. Never silently discard information during import or
   export.
2. **Keep original evidence.** Preserve the text as entered or imported even
   when normalized dates, places, or names are added for search and display.
3. **Separate claims from evidence.** A fact may have multiple sources, and a
   source may support multiple facts. The app should make source quality and
   uncertainty visible without presenting guesses as established facts.
4. **Keep workflows local-first.** A normal research session should work with
   local files and databases, without requiring an account or a network
   connection.
5. **Ship in complete slices.** Each milestone includes storage, UI, migration,
   import/export behavior where relevant, and verification before moving on.

## Roadmap

### Milestone 1 — Stabilize the current foundation

**Goal:** make the existing capabilities safe to extend.

- [x] Add migration coverage for each supported schema version, including the
      favorite, notes, and research-item upgrades.
- [x] Verify that undo and redo cover every user-visible edit, including
      cascading changes from person deletion and database imports.
- [x] Add regression coverage for note/research drafts, search shortcuts,
      timeline ordering, and the profile/sidebar flows.
- [x] Establish a formatting baseline and apply it without unrelated source
      churn.
- [x] Add a short manual smoke-test checklist for opening, editing, importing,
      backing up, restoring, and exporting a database.

**Exit criteria:** the full test suite passes; old databases upgrade without
data loss; import, undo, and restore failure paths leave a usable database.

## Manual smoke checklist

- [ ] Launch a clean install and create a database; confirm it opens after
      restarting the app.
- [ ] Open an older database, verify its people and links, edit a profile, then
      undo and redo the edit.
- [ ] Import a GEDCOM file, inspect its relationships, events, and sources, then
      undo the import and redo it.
- [ ] Create a backup, restore it as a separate database, and compare key people
      and relationships.
- [ ] Add and edit notes and research items, switch profiles, restart, and
      confirm saved data remains attached to the intended person.
- [ ] Export GEDCOM and a family tree SVG; open both outputs outside Echelon.
- [ ] Check keyboard navigation, text scaling, and layout at a small window
      size and at least one light and one dark theme.

### Milestone 2 — Genealogy facts and evidence

**Goal:** represent family history as sourced, uncertain claims rather than a
small set of fields and one-source events.

- [x] Introduce a fact model for vital, relationship, residence, occupation,
      education, migration, military, and other life claims.
- [x] Allow multiple citations per fact and multiple facts per source.
- [x] Add profile workflows to create, edit, remove, and cite facts; show
      multiple claims side by side so conflicting claims remain visible.
- [x] Stop GEDCOM export when facts exist until fact and citation round-tripping
      is implemented, so exports cannot silently omit the new records.
- [x] Record source type, author/creator, publication or repository details,
      date, locator, transcription, and research notes.
- [x] Add source-quality values such as original, derivative, authored, and
      uncertain; retain user-entered descriptions.
- [x] Add conclusion statuses for working, supported, disputed, and rejected
      claims while retaining the claim and its citations.
- [x] Represent date qualifiers (exact, about, before, after, between, and
      year-only) while preserving the raw date string.
- [x] Add structured places with hierarchy and coordinates while preserving
      the original place text.
- [x] Show conflicting facts and their citations together on a profile.

**Exit criteria:** a user can record two conflicting birth claims, cite each
from different sources, and see both claims and their evidence without data
being overwritten. The current profile workflow meets this criterion; GEDCOM
fact and enriched-source round-tripping remain scheduled for Milestone 5.

**Milestone 2 complete.**

### Milestone 3 — Relationships and family structure

**Goal:** support the family structures people actually research.

- [x] Add relationship types for biological, adoptive, step, foster, guardian,
      and other parent-child relationships.
- [x] Record relationship dates, places, notes, and citations.
- [x] Support partnerships beyond a single spouse label, including civil,
      religious, informal, and unknown-status unions with dates and evidence.
- [x] Display half-siblings, step-relatives, multiple parents, and multiple
      partnerships without implying a biological relationship where none is
      recorded.
- [x] Add relationship validation and a review screen for cycles, impossible
      dates, duplicate links, and contradictory data. Warnings must not
      automatically rewrite a user's records.

**Exit criteria:** profiles and trees show relationship type and uncertainty;
users can correct links without deleting either person or losing citations.

**Milestone 3 complete.**

### Milestone 4 — Research and media workflow

**Goal:** connect research tasks, sources, and files to the claims they support.

- [x] Add repositories and collections, then connect sources to where a user
      found or accessed them.
- [x] Add reusable research tasks with person, family, place, and source links,
      status, priority, due date, and completion notes.
- [x] Attach images, documents, audio, and video as managed media records with
      captions, dates, people, places, and source links.
- [x] Provide thumbnails and a media viewer; warn before a linked file is
      moved or becomes unavailable.
- [x] Add transcription and document notes, keeping the original file intact.
- [x] Add a research queue for unresolved questions and conflicting evidence.

**Exit criteria:** a user can follow a task to a source and attached document,
record what it proves, and mark the question resolved with a traceable history.

**Milestone 4 complete.**

### Milestone 5 — Interchange, merge, and data stewardship

**Goal:** move family data between systems without flattening its meaning.

- [x] Round-trip parent-child relationship type and marriage partnership
      type through GEDCOM (FAMC/PEDI and MARR/TYPE).
- [x] Round-trip facts and their citations through GEDCOM (a generic FACT
      tag, since kinds are free text).
- [x] Round-trip a person's free-text notes through GEDCOM (a level-1 NOTE
      tag); this also closed a pre-existing silent-loss bug.
- [x] Round-trip enriched source metadata and a real REPO record for
      `Repository`/`Collection`.
- [x] Round-trip media (OBJE) references.
- [x] Publish a documented supported-tag matrix and round-trip fixtures
      covering all of the above.
- [x] Preserve unsupported or vendor-specific GEDCOM records for re-export
      where practical; clearly report anything that cannot be preserved.
- [x] Add an import preview with record counts, conflicts, and duplicate
      candidates before writing to a database.
- [x] Add duplicate comparison and a merge workflow that previews field,
      relationship, citation, and media changes before commit.
- [x] Add database validation and repair tools with a backup before repair.
- [x] Add export privacy controls for people without recorded death dates and
      private notes/research text; filtered exports omit linked details and
      opaque GEDCOM records that cannot be inspected safely.
- [ ] Read GEDCOM 7.0 files alongside 5.5.1, and other common genealogy
      database formats (Gramps XML, RootsMagic SQLite); detect PAF files and
      guide the user to convert them via GEDCOM export rather than parsing
      an undocumented, discontinued binary format. GEDCOM reading is now
      version-agnostic rather than gated on the declared `GEDC`/`VERS`: the
      tag structure this module understands is the same across 5.5.1 and
      7.0, and the one real structural difference — 7.0 renaming the
      5.5.1 shared, pointer-referenced `NOTE` record to `SNOTE` — is now
      resolved the same way for both, joining the shared record's own
      `CONT`/`CONC` lines, with the raw pointer text kept as a fallback if
      it doesn't resolve rather than silently losing it. Gramps, RootsMagic,
      and PAF are not yet started. Export still always writes 5.5.1.
- [x] Add a selective import workflow for GEDCOM: the import picker lists
      every incoming person with a checkbox (checked by default), a
      "+ family" shortcut per person pulls in their parents, children, and
      spouses from the same file, and anyone who matches an existing person
      by name defaults to unselected so re-importing a file doesn't quietly
      create duplicates. "Select all" and "Select none" keep "import
      everything" a one-click default while still making narrowing easy.
      Gramps and RootsMagic will need to feed into this same picker once
      built, rather than each growing their own.

**Exit criteria:** representative GEDCOM fixtures round-trip with no silent
loss; import and merge show their effects before commit and can be undone or
restored.

### Milestone 6 — Exploration and publication

**Goal:** help users understand and share the family history they have built.

- [x] Expand tree views for ancestors, descendants, hourglass, fan, and family
      group charts with relationship labels and pedigree collapse handling.
- [x] Add a timeline that combines facts and events, distinguishes uncertainty,
      and can filter by person, family, place, and source.
- [ ] Add place browsing and maps for recorded events with geocoding that never
      changes the original place text. The Places view now groups exact place
      text from vital records, events, and facts; facts with structured
      coordinates appear on an in-app coordinate map, and matching text joins
      those points. Automatic event geocoding remains.
- [x] Add printable/exportable family group sheets. A family group sheet can
      be saved as print-ready HTML with immediate family, events, facts, and
      cited source titles.
- [x] Add ancestor reports, descendant reports, and standalone source lists.
      Ancestor and descendant reports group every recorded relative of the
      selected person by generation (reusing the tree view's layout and
      pedigree-collapse handling), each with events, facts, and cited source
      titles; the source list is a standalone, person-independent table of
      every source with its metadata and any linked repository or collection.
      All three export as print-ready HTML alongside the family group sheet.
- [x] Add print-ready PDF and image exports with page sizing, privacy options,
      and readable citations. Every HTML report now carries an `@page` rule
      for a chosen Letter or A4 page size, so a browser's Print/Save as PDF
      command paginates correctly; the family group sheet, ancestor report,
      and descendant report share an "Exclude people without a recorded
      death date" privacy option that treats anyone so excluded as possibly
      living and omits their name, dates, places, events, and facts from
      the report (the report's own focus person is always shown in full).
      Tree view's **Export PNG…** rasterizes any chart mode (via `resvg`) to
      a bitmap alongside the existing SVG export, for pasting into documents
      that don't take vector images.

**Exit criteria:** reports and charts include source citations, expose
uncertainty, and can be exported without changing the database.

### Milestone 7 — Release quality

**Goal:** make Echelon straightforward to install, learn, and maintain.

- [ ] Review keyboard navigation, screen-reader labels, contrast, scaling, and
      small-window layouts.
- [ ] Add in-app help for genealogy terms, source citations, import behavior,
      backups, and privacy settings.
- [ ] Package signed or verifiable desktop builds for the supported operating
      systems, with upgrade and uninstall guidance. `cargo deb` now builds an
      unsigned Debian/Ubuntu `.deb` (desktop entry, hicolor icons, dependency
      hints for winit/wgpu's dlopen'd windowing and graphics libraries); other
      operating systems, signing, and upgrade/uninstall guidance remain.
- [ ] Define a release checklist covering migrations, backup/restore, GEDCOM
      fixtures, performance, and clean-install testing.
- [ ] Publish a stable database compatibility policy and user-facing changelog.

**Exit criteria:** a new user can install Echelon, create or import a database,
research and cite facts, produce a report, and upgrade without losing data.

## Immediate next work

Milestones 1, 2, and 3 are complete. Parent-child links carry a relationship
type (Biological, Adoptive, Step, Foster, Guardian, or Other; schema v16)
plus a date, place, note, and multiple source citations (schema v17),
editable from the Family tab, where the type displays next to the link
except when it is the default Biological. Marriages carry a partnership type
(Marriage, Civil union, Religious union, Informal, or Unknown; schema v18),
editable from the Spouses & marriage card. GEDCOM import/export does not yet
read or write either field (GEDCOM's PEDI tag is the natural fit for
relationship type), so export stops whenever a non-Biological relationship
type or a non-Marriage partnership type is present, the same guard pattern
used for facts and enriched source metadata, until that round-trip is built
under Milestone 5. A profile's Family tab now also lists full, half, and
step siblings (`src/family.rs`): full/half is based on shared parents, step
on a parent's partnership with someone who is not also a parent; any
relationship type other than Biological on a shared-parent link is called
out so the label never overclaims blood relation. A new Relationship review
screen (`src/validation.rs`) scans the whole tree for parent/child cycles,
impossible dates (death before birth, a child older than a parent, a
marriage outside either spouse's lifetime), duplicate same-date marriage
records, and contradictory links (a pair recorded as both spouses and
parent/child, or a child with more than two biological parents); it only
reports what it finds; it never rewrites a record.

Milestone 4 added first-class, reusable `Repository` (name, address, URL,
contact, notes) and `Collection` (an optional repository link, name,
description) records, managed from a "Repositories & collections"
section on the Sources tab, independent of the free-text `repository` field
a source already had (schema v19; that field is kept as-is, never replaced).
A source can link to one repository and one collection via pickers next to
its existing metadata fields; deleting a repository or collection detaches
it from anything that referenced it (the source, or the collection's
repository) without deleting that record. GEDCOM source records now preserve
Echelon's free-text source metadata (type, creator, publication, repository
wording, date, transcription,
research notes, and quality) through standard fields where available and
documented Echelon extension tags for the remaining fields. Reusable
Repository records, source collection links, and all collection records now
round-trip through REPO, CALN, and the Echelon `_COLL` record extension.

The per-person research checklist (`research_item`, Milestone 1) now also
carries a priority (High/Medium/Low), a due date, a place, an optional link
to a second ("related") person, an optional source link, and a completion
note filled in once an item is marked done (schema v20; the original
text/done fields are unchanged). A new Research queue view lists every open
item across the whole tree, sorted by priority then due date, with its own
detail editor for those fields and a completed-items section that keeps each
note; deleting a related person or source detaches the link rather than
removing the item. GEDCOM has no concept of a research task, so none of this
was ever exported and nothing new needed a guard.

Milestone 4 is complete. `Media` (schema v21) manages images, documents,
audio, and video by reference, from a new Media tab on the profile: a path,
a kind, an optional caption, date, place, and source link, free-text notes
(a transcription or description), and links to any number of people via a
`media_person` join table. Echelon never copies, moves, or edits the
original file; images get an inline thumbnail and a larger "View" preview
(via `egui_extras`'s image loader), and a missing-file warning with a
"Locate file…" picker appears whenever the path no longer resolves.
Deleting a person or source detaches its link; deleting a media record
never touches the file on disk. GEDCOM media references now round-trip through
OBJE/FILE records, including file path, kind, caption, date, place, source,
notes, and links to people. Import infers a media kind from the file extension
when a record does not include Echelon's `_KIND` tag.

Milestone 5's GEDCOM interchange work now covers the expanded round-trip
scope. Parent-child relationship type now round-trips through GEDCOM's FAMC/PEDI
tag: Adoptive, Step, Foster, Guardian, and Other each write a PEDI value
(the standard "adopted"/"foster" for the first two, a non-standard but
stable lowercase word for the rest, since 5.5.1's controlled PEDI
vocabulary has no room for them); Biological writes no PEDI tag at all, the
default a reader assumes. A child whose parents disagree on its
relationship type (GEDCOM allows one PEDI per child/family link, not one
per parent) still stops export with a clear message, via
`gedcom::mixed_relationship_types`; this is now the only case that does.
Partnership type round-trips through the standard MARR/TYPE subordinate:
Civil union, Religious union, and Informal write their label as-is, plain
Marriage writes no TYPE line, and an unrecognized TYPE value from a
third-party file imports as "Unknown" rather than failing the whole import.
Importing a GEDCOM file now also writes relationship types back via
`normalize_relationship_type`/`normalize_partnership_type`. Facts and their
citations also round-trip now, removing that export guard too: every fact
writes as a generic `FACT` tag with a `TYPE` subordinate (never a matching
standard attribute tag like `OCCU`) so an arbitrary free-text kind always
comes back exactly; date, place, note, and any number of source citations
(each with its own page/detail text) travel as the usual DATE/PLAC/NOTE/SOUR
substructure. A fact's structured place (locality/region/country and
coordinates, kept separately from the free-text place) round-trips through
the standard PLAC/MAP/LATI/LONG tags plus non-standard `_LOCALITY`/
`_REGION`/`_COUNTRY` tags that only Echelon's own reader recognizes, and its
evidence status (Working/Supported/Disputed/Rejected) round-trips through a
non-standard `_STATUS` tag for the same reason — both documented exceptions
to "use only standard tags," accepted because GEDCOM 5.5.1 has no tag for
either and our own reader still recovers them exactly; a third-party reader
simply ignores them. Reading a third-party file also recognizes the standard
individual-attribute tags (OCCU, RELI, EDUC, NATI, RESI, TITL, and others) as
facts, even though Echelon itself never writes them. A person's free-text
notes now round-trip through a level-1 NOTE tag too — this closes a
pre-existing silent-loss gap, since export previously dropped them without
any guard at all. This minimal writer has no CONC/CONT line-continuation
support, so any multi-line free text it writes (a person's notes, a fact's
note) is flattened to one line, words space-joined, rather than ever
splitting into un-leveled lines that would corrupt the file.

The Milestone 5 GEDCOM interchange slice now preserves unsupported top-level
records as opaque blocks in each database, includes them in subsequent exports,
and reports the limitations around ignored subordinate tags and cross-reference
rewriting in the import notice and `docs/gedcom-support.md`. The round-trip
matrix and test coverage are in place. Still to do under Milestone 5 are an
import preview, duplicate/merge workflow, database validation and repair, and
export privacy controls.

## Scope boundary

Echelon is a genealogy research and publishing tool. It is not intended to be a
general-purpose document editor, a social network, or an online tree host.
Collaboration and synchronization can be considered after the local data model,
merge behavior, and privacy controls are dependable.
