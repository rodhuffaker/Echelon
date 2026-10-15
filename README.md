# Echelon

A standalone Rust genealogy application. It does not use or modify RootsMagic data.

Run on a desktop with Rust installed:

    cargo run --release

The GUI lets you add people, search by primary or alternate names, ID, birth/death dates and places, and linked parents or children. Search terms can span fields (for example a person's name plus a parent's name, or a surname plus a birth year) and results say what matched. Alternate names (nicknames or spelling variants) can be added or removed on a person's profile and persist across restarts. New people are saved immediately in a SQLite database, optionally recording birth place and sex at creation. Select a person to edit their name, sex, birth date/place, or death date/place; dates are stored exactly as entered, not parsed or verified against sources. The Family section links existing people, navigates between relatives, and removes a mistaken parent-child link only after explicit confirmation (neither person is deleted). A person can also be deleted outright (with confirmation); this removes them along with their aliases and every family link they were part of, leaving everyone else intact. The database path is displayed in the app (on Linux, normally `~/.local/share/Echelon/family.ech`; macOS and Windows use their user application-data folders). Tree files use the `.ech` extension (a SQLite database identified by its schema, not its extension). There is no GEDCOM import or event/source editor yet. A "Theme" dropdown in the header lets you choose from eight color themes — four light (Indigo, Ocean, Rose, Graphite) and four dark (Midnight, Nord, Slate, Carbon); the choice is remembered across restarts (stored in `theme.txt` beside the database). The search core is in `src/lib.rs`; the desktop shell is in `src/main.rs`.

Verify:

    cargo test
    cargo check
