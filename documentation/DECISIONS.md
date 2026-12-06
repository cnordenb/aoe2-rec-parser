# Decisions

- [Rules, and how they are read](#rules-and-how-they-are-read)
- [Requirements, and how they are read](#requirements-and-how-they-are-read)
- [Fetching](#fetching)
- [Code and files](#code-and-files)
- [Tests](#tests)
- [Documents](#documents)

The decisions recorded in the development log in [DEVLOG/](DEVLOG/DEVLOG1.md), by subject (Rule 23). Each ends with the
day it was made, and the time where the log has one, as a link to its entry in the log. Where a later decision replaced
an earlier one, the earlier one is named after it, with its own link.

## Rules, and how they are read

## Requirements, and how they are read

- **No feature without its requirements.** A feature asked for that no requirement covers is researched and its
  requirements drafted in `documentation/draft_REQUIREMENTS.md`, but it is not built until they are in
  `REQUIREMENTS.md` (Rules 1 and 25).
  [2026-12-06 11:37:26](DEVLOG/DEVLOG1.md#113726-a-way-found-to-fetch-a-profile-ids-latest-50-matches-and-its-requirements-drafted)

- **Requirements drafted beside REQUIREMENTS.md.** The draft is `documentation/draft_REQUIREMENTS.md`, to be copied
  into `REQUIREMENTS.md`, which only the chief developer may change (Rule 2).
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Scope.** Windows only, English only, and recordings of the current patch of AoE2:DE only.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Recordings.** Opened by drag and drop, by an "Open" item with the Windows file dialog, or by Ctrl+O. At most 50
  are held, and with more, the first 50 load and the skipped files are named. A drop either replaces the recordings
  held or adds to them, as an option sets; the default is replace. Valid files load and invalid ones are listed with
  their errors. When nothing loads, the recordings held before stay.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Layout.** A menu bar has "File" (Open, Export recordings, Export players, Clear, Exit) and "Options". At the left
  is the averages panel, shown with two or more recordings, above the recording list, with the detail pane at the
  right. The window title is "AoE2 Rec Parser", the colours follow Windows' light or dark setting, and the window's
  size, its position and the options are kept in a file under `%APPDATA%oe2-rec-parser`.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Recording list.** Sortable columns: Date played, Map, Length, Team format, Game type, Ranked, Drop/Disconnect.
  Each row has a "Remove" button.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Match data.** The date played is taken from the recording and shown in UTC as `YYYY-MM-DD hh:mm:ss UTC`. The length
  is in-game time, as `hh:mm:ss`. Map, game type, team format and ranked are always shown. The other settings are
  shown for unranked games only, with the speed as a number such as 1.7x.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Players.** A table grouped by team, with colour (swatch and name), name, civilization, rating, profile ID, APM and
  outcome. APM is all of a player's commands divided by the real-time minutes of the whole game.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Chat.** Player messages, with the in-game time, the sender and the recipient (all, team or one player). Taunts
  are shown as text, and lobby chat is left out.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Missing values.** Anything the recording does not determine is shown as "N/A".
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Averages.** Mean length, APM and win rate. Games without a winner are left out of the win rate. Players are
  matched by profile ID and AI players are left out. Every player in every recording held is a chosen player, and only
  chosen players' averages are shown. With no chosen player, the pooled APM is shown, and the user may pick any player
  in more than one recording.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Export.** "Export recordings" writes a CSV with a row per recording, and "Export players" a CSV with a row per
  player per recording. Each export has its own Save As dialog. Values are comma-separated, in UTF-8 with a BOM.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Recorded winner** (Requirement 32). A recording has one when at least one player resigned and exactly one team has
  no resigned player; that team won and the others lost. Drop/Disconnect is shown as "Yes" or "No".
  [2026-12-06 02:41:39](DEVLOG/DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat)
- **Game type names** (Requirement 42). "RM", "DM" and "EW" are shown short; other game types by their full names.
  [2026-12-06 02:41:39](DEVLOG/DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat)
- **Chat shown** (Requirements 70, 73 and 75). Notices the game writes, lines at in-game time 0 and lines with an empty
  `messageAGP` are left out. The audience is read from `destinationMap` where there is one, else from the channel.
  [2026-12-06 02:41:39](DEVLOG/DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat)
- **Ranked games** (Requirement 59). A ranked game hides only the settings of Requirements 46 to 58; the date played,
  the length, the players and the chat are still shown. A treaty length of 0 is shown as "None".
  [2026-12-06 02:41:39](DEVLOG/DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat)

## Fetching

- **Sources.** The match list is read from aoe2companion's API; the recordings are downloaded from the game's own
  server, `api.ageofempires.com`. The match list's source is kept in one place, so it can be changed.
  [2026-12-06 11:42:35](DEVLOG/DEVLOG1.md#114235-the-questions-on-fetching-answered-and-the-draft-brought-in-line)
- **Which matches.** The latest 50 ranked 1v1 Random Map matches (`rm_1v1`), not Empire Wars nor Death Match.
  Matches with no recorded winner are included. When the player's own recording is missing, another player's is
  fetched; matches with no recording at all are named.
  [2026-12-06 11:42:35](DEVLOG/DEVLOG1.md#114235-the-questions-on-fetching-answered-and-the-draft-brought-in-line)
- **Downloads kept.** Recordings fetched are public, and are saved in a folder `downloads` beside the application's
  program file.
  [2026-12-06 11:42:35](DEVLOG/DEVLOG1.md#114235-the-questions-on-fetching-answered-and-the-draft-brought-in-line)
- **How it is fetched.** With `ureq`, one request at a time, the application's name and version as User-Agent; the
  zip file is read with `miniz_oxide`.
  [2026-12-06 11:42:35](DEVLOG/DEVLOG1.md#114235-the-questions-on-fetching-answered-and-the-draft-brought-in-line)

- **Trying each player.** A match's recording is asked for from the profile ID's player first, then from each other
  player while the server answers 404. A match with none is named with its match ID among the load errors.
  [2026-12-06 11:58:34](DEVLOG/DEVLOG1.md#115834-recordings-fetched-by-profile-id)
- **The Fetch button.** Enabled only when the field holds a whole number and nothing is loading. While the match list
  is read, the progress shows "Fetching 0/50".
  [2026-12-06 11:58:34](DEVLOG/DEVLOG1.md#115834-recordings-fetched-by-profile-id)
- **Only deflate.** A downloaded zip file is read for its first entry, which must be packed with deflate.
  [2026-12-06 11:58:34](DEVLOG/DEVLOG1.md#115834-recordings-fetched-by-profile-id)

## Code and files

- **Stack.** Rust, latest stable, not pinned, with egui/eframe for the GUI.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Two crates.** A Cargo workspace with a parser library crate, which has no GUI dependencies, and a GUI binary
  crate.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Own parser.** The recording format is parsed by the project's own code, not by a third-party crate.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Names built in.** The names of civilizations, maps and taunts are tables compiled into the application, in
  English.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Background parsing.** Recordings are parsed off the GUI thread, with the progress shown as "Parsing n/m".
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Accessibility.** WCAG 2.2 AA, as far as egui and AccessKit allow. What they cannot meet is recorded in
  `.github/ACCESSIBILITY.md`.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Releases.** Pushing a tag `v*` makes CI build a portable `.exe` and attach it to a GitHub Release. There is no
  installer.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **The postgame block ends the body.** An operation of kind 6 is the postgame block; the parse takes the rest of
  the body there and adds nothing to the game length.
  [2026-12-06 02:11:02](DEVLOG/DEVLOG1.md#021102-game-length-read-from-every-sample-recording)
- **Sources of the format and the names.** The layout follows aoc-mgz, checked against real recordings. Civilization
  names follow the AI constants in each header; other names follow aoc-reference-data; taunts follow steamah.com.
  [2026-12-06 02:41:39](DEVLOG/DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat)
- **Fixed blocks read by offset.** Each fixed stretch of the header is read as one block, and its fields are taken by
  offset, so that the layout is written in one place per block.
  [2026-12-06 02:41:39](DEVLOG/DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat)
- **Formatting without a file.** The code is laid out with
  `cargo fmt -- --config max_width=120,use_small_heuristics=Max`; there is no `rustfmt.toml`, to keep a place free in
  the main folder.
  [2026-12-06 02:41:39](DEVLOG/DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat)

- **Folders through inline modules.** A folder of code, such as `src/fetch/` or `src/gui/dialogs/`, is declared by an
  inline module in its parent file, so that no `mod.rs` is needed (Rules 14 and 15).
  [2026-12-06 11:58:34](DEVLOG/DEVLOG1.md#115834-recordings-fetched-by-profile-id)
- **One loader for every job.** `src/gui/loader.rs` runs a job, parsing files or fetching, on its own thread; both
  report a `Progress` with its `Stage`, and both end in `Collection::accept` with the replace or add setting.
  [2026-12-06 11:58:34](DEVLOG/DEVLOG1.md#115834-recordings-fetched-by-profile-id)
- **The network passed in.** `fetch` is given the function that downloads; `getter` in `src/fetch/http.rs` is the
  real one, and the tests give a made-up server.
  [2026-12-06 11:58:34](DEVLOG/DEVLOG1.md#115834-recordings-fetched-by-profile-id)

## Tests

- **One test per real sample.** Each recording in `temp/` has its own ignored test of its date played and length.
  [2026-12-06 02:11:02](DEVLOG/DEVLOG1.md#021102-game-length-read-from-every-sample-recording)
- **Synthetic fixtures only.** No real recording is committed, because real recordings hold players' names and profile
  IDs. Tests against real recordings in the gitignored `temp/` are marked `#[ignore]` and run only locally.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)

- **Test targets named for their order.** A test file in a folder of `tests/` is a `[[test]]` in `Cargo.toml`, named
  so that it runs where its numbers belong: the tests of fetching are `recordings_fetched`, between `recordings` and
  `rules`.
  [2026-12-06 11:58:34](DEVLOG/DEVLOG1.md#115834-recordings-fetched-by-profile-id)

## Documents
