# Echelon

A standalone Rust genealogy application. It does not use or modify RootsMagic data.

Run on a desktop with Rust installed:

    cargo run --release

The GUI lets you add people, search by primary or alternate names, ID, birth/death dates and places, and linked parents or children. Search terms can span fields (for example a person's name plus a parent's name, or a surname plus a birth year) and results say what matched. Alternate names (nicknames or spelling variants) can be added or removed on a person's profile and persist across restarts. New people are saved immediately in a SQLite database, optionally recording birth place and sex at creation. Select a person to edit their name, sex, birth date/place, or death date/place; dates are stored exactly as entered, not parsed or verified against sources. The Family section links existing people, navigates between relatives, and removes a mistaken parent-child link only after explicit confirmation (neither person is deleted). A person can also be deleted outright (with confirmation); this removes them along with their aliases and every family link they were part of, leaving everyone else intact. GEDCOM files (`.ged`/`.gedcom`) can be imported into the current database from the "Database" picker: individuals, their sex and birth/death date/place, extra names (as aliases), and husband/wife/child relationships are added to the people already present (nothing existing is removed), and the import is atomic — on any error nothing is written. The current database can also be exported back to a GEDCOM 5.5.1 file from the "Database" picker (families are reconstructed from the parent/child links, with FAMC/FAMS pointers). The central area has two views, chosen with the "Profile"/"Tree view" toggle at its top: Profile shows and edits the selected person; Tree view draws an ancestor-and-descendant chart fanning out from the selected person (parents and earlier ancestors to the right, children and descendants to the left, up to four generations each way), with compact lifespans on each box and clickable nodes that re-center the chart. The database path is displayed in the app (on Linux, normally `~/.local/share/Echelon/family.ech`; macOS and Windows use their user application-data folders). Tree files use the `.ech` extension (a SQLite database identified by its schema, not its extension). There is no event/source editor yet. A "Theme" dropdown in the header lets you choose from eight color themes — four light (Indigo, Ocean, Rose, Graphite) and four dark (Midnight, Nord, Slate, Carbon); the choice is remembered across restarts (stored in `theme.txt` beside the database). The search core is in `src/lib.rs`; the desktop shell is in `src/main.rs`.

Verify:

    cargo test
    cargo check
