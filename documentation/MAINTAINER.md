# aoe2-rec-parser: maintainer's guide

1. [Publish a release](#publish-a-release)
2. [How the code works](#how-the-code-works)
   - [Files and folders](#files-and-folders)
   - [Diagram](#diagram)
   - [How a recording is laid out](#how-a-recording-is-laid-out)
   - [The columns of the recording list](#the-columns-of-the-recording-list)
   - [How recordings are fetched](#how-recordings-are-fetched)
   - [How a report is made](#how-a-report-is-made)
   - [Tests](#tests)
   - [Rules for changing the code](#rules-for-changing-the-code)

## Publish a release

Releases are made by hand: no workflow builds or publishes them. You need Git, the Rust toolchain from
https://rustup.rs (stable), Windows, and the right to push to the repository on GitHub. It takes about ten minutes.

1. **Raise the version.** In `Cargo.toml`, change `version = "26.12.1"` to the new version, such as `26.12.2`. It is
   the only place the version is written: "About" shows it.
2. **Run the tests.** In the project's folder, run `cargo test`. Every line must end in `ok`. If you have real
   recordings in `temp/`, also run `cargo test -- --ignored`. The tests also bring `Cargo.lock` in step with the new
   version; GitHub's checks fail if it is not committed with `Cargo.toml`.
3. **Build the program.** Run `cargo build --release`. The program is `target/release/aoe2-rec-parser.exe`. Start it
   once and check that "Help", "About" shows the new version.
4. **Commit and push.** Commit `Cargo.toml` and `Cargo.lock` with the version as the message, and push to `master`.
   On GitHub, the **Actions** tab must show the run of "Checks" for that commit in green.
5. **Draft the release.** On the repository's page on GitHub, open **Releases**, then **Draft a new release**. Under
   **Choose a tag**, type `v26.12.2`, the new version with a `v` before it, and pick **Create new tag on publish**,
   with `master` as the target. Give the release the same name, `v26.12.2`.
6. **Attach the program.** Drag `target/release/aoe2-rec-parser.exe` into the box for binaries, and wait until it
   has uploaded. Keep that name: `README.md` tells users to download `aoe2-rec-parser.exe`.
7. **Publish.** Press **Publish release**. The release, with the program, now shows under **Releases**, and GitHub
   has made the tag.

## How the code works

The project is one Cargo package with two parts. The library in `src/` reads a recording, and its module `gui`, in
`src/gui/`, draws the window; the program, `src/gui/main.rs` alone, only opens that window. Everything the window
shows comes from the library's `Collection`. As the window is part of the library, the tests can draw it too.

| File | What it does |
| --- | --- |
| `src/lib.rs` | The data of a recording: `Recording`, `Settings`, `Player`, `ChatMessage`, and how each is shown, the rows of the detail pane's match details with "Winner" among them; and `Selected`, the selected player, with `player_card`, the rows of the player card. |
| `src/parse.rs` | `parse`, which turns the bytes of a recording into a `Recording`, using the files in `src/parse/`. |
| `src/parse/header.rs` | Unpacks the header and reads the save version, the date played, the settings and the player slots. `Save` says what a save version holds. |
| `src/parse/older.rs` | For a recording older than save version 61.5, walks on through the header to the map, where its size is. |
| `src/parse/players.rs` | Reads one player slot, and decides each player's outcome from who resigned. |
| `src/parse/body.rs` | Reads the body, operation by operation: the game length, each player's commands, resignations and chat. |
| `src/parse/chat.rs` | Turns a chat line's JSON into a `ChatMessage`: its sender, its audience and its text or taunt. |
| `src/parse/postgame.rs` | Reads the players' ratings from the postgame block, which is read from its end backwards. |
| `src/parse/reader.rs` | `Reader`, which takes bytes from the front of a slice and fails if it ends too early. |
| `src/names.rs`, `src/names/` | The tables that turn ids into names: maps, civilizations, game types, colours, taunts and settings. |
| `src/format.rs` | `PlayedAt`, `GameLength`, and `shown`, which writes "N/A" for a value that is not known. |
| `src/load.rs` | `load`, `Collection` (the recordings held, at most 500 save a win streak, which are ticked, and the footer bar's text), `Progress`, and `savegame_folder`. |
| `src/table/columns.rs` | `Column`, the columns of the recording list: their headings, which are shown, the `Cell` of each for a recording, and their order when sorted. |
| `src/table/pictures.rs` | `Icon`, a picture built into the program, which a cell stands after: the icons of `assets/ui/`, and the pictures of maps and civilisations found by name. |
| `src/table/arrangement.rs` | `Display`, whether icons, labels or both are shown, and `Arrangement`, the order and widths the user gave the columns. |
| `src/table/clock.rs` | `Time`, the choices under "Time" of the "Global" tab, which writes a date played in a time zone, with its summer time and name. Uses `chrono` for the computer's time zone. |
| `src/table/global.rs` | `Global`, the choices of the "Global" tab, which gives the cells of the recording list and the detail pane, and `Labels`, "Brief" or "Verbose". |
| `src/table/browsing.rs` | What the search bar, the arrow keys and a click with Shift or Ctrl do to the recordings held. |
| `src/averages.rs` | `averages`, the numbers of the averages panel, and `pickable`, the players the user may pick. |
| `src/export.rs` | The two CSV exports. |
| `src/fetch/` | Fetching by profile ID: `sources.rs`, `zip.rs`, `fetching.rs`, `http.rs`, the number of matches to fetch and the match fetch delay, `count.rs`, the current win streak, `streak.rs`, and the Steam ID of a player, `steam.rs`; see [How recordings are fetched](#how-recordings-are-fetched). |
| `src/report/` | Reporting a player: which matches are included, `violations.rs`, the body, `text.rs`, the folder with `report.txt` and the zip files, `writing.rs`, and the three steps of making it, `steps.rs`; see [How a report is made](#how-a-report-is-made). |
| `src/gui/main.rs` | The program, and the only file of `src/gui/` outside the library. Starts the window, titled "AoE2 Rec Parser", and keeps its size and position between runs. It builds the event loop itself so as to switch raw mouse motion off: left on, a mouse that jitters while still made the window redraw some 160 times a second and slowed the whole display. |
| `src/gui/window.rs` | The window: the menus, Ctrl+O, files dropped onto it, the messages, the player card, the footer bar, and where each part is drawn. |
| `src/gui/loader.rs` | Runs a job, parsing files or fetching, on a thread of its own, so that the window keeps answering, and reports progress. |
| `src/gui/list.rs`, `detail.rs`, `panel.rs` | The recording list, the detail pane and the averages panel. |
| `src/gui/dialogs/` | The Options window, `options.rs`, the "Fetch by profile ID" window, `profile.rs`, the choice of where to open from, `open.rs`, the "Help" menu and its "Support" and "About" windows, `help.rs`, the program's icon, the external icon and the icons of the recording list's cells, `icons.rs`, the "Report player" window, `report.rs`, which also opens the report's folder and the support form, and its progress window, `progress.rs`. |
| `src/gui/steam_ids.rs` | Looks up the selected player's Steam ID on a thread of its own, and keeps each answer until the program closes. |

### Files and folders

| File or folder | What it holds |
| --- | --- |
| `documentation/` | This guide, `RULES.md`, `REQUIREMENTS.md`, `TESTS.md`, `DECISIONS.md`, `TERMINOLOGY.md`, and the development log in `DEVLOG/`. |
| `README.md` | Introduces the project. |
| `LICENSE` | The terms under which anyone may use the project. |
| `AGENTS.md` | What an AI agent must know before it changes anything here: what to read first, what it must never do, and when a change is done. |
| `CLAUDE.md` | The same for Claude Code, which reads this file by itself. It loads `AGENTS.md` and `RULES.md`. |
| `.claude/skills/` | Step-by-step procedures for AI agents, one folder each, such as how to write the development log. `ub-mode` is copied from another project and keeps its licence beside it. |
| `.claude/settings.json` | Stops Claude Code from committing and from changing `REQUIREMENTS.md`. |
| `.github/` | What GitHub shows contributors: how to contribute, report a bug or a security hole, the pull request form, and the accessibility checklist. |
| `.github/workflows/checks.yml` | Tells GitHub to run the checks and the tests on every push and pull request. |
| `.github/scripts/check-rules.sh` | Checks the rules a script can check; see [Tests](#tests). |
| `.gitattributes`, `.gitignore` | How Git treats line endings, and which files it leaves out. |
| `Cargo.toml`, `Cargo.lock` | The package, its dependencies, and the exact versions of them that are used. |
| `src/` | The code: the library, and in `src/gui/` the window. See [How the code works](#how-the-code-works). |
| `tests/` | The tests. `tests/synthetic/` builds made-up recordings for them; `tests/fetch/` holds the tests of fetching, `tests/report/` those of reports, `tests/gui/` those of the window and `tests/help/` those of the "Help" menu. |
| `assets/` | Files that are not code. `assets/icons/` holds `aoe2-rec-parser.ico`, the program's icon, and `external.ico`, shown after each link that opens a web page. `assets/ui/` holds the game's icons, `assets/maps/` its pictures of maps and `assets/civs/` those of civilisations; see [The columns of the recording list](#the-columns-of-the-recording-list). |
| `build/resources.rs` | Run by Cargo before building, as `Cargo.toml`'s `build` says: puts the program's icon into `aoe2-rec-parser.exe` with `winresource`, and shrinks the pictures of `assets/maps/` and `assets/civs/` with `image` into Cargo's build folder, with a table of them that `src/table/pictures.rs` reads. |
| `temp/` | Real recordings for trying the program; Git leaves this folder out. |

### Diagram

```mermaid
flowchart TD
    main[gui/main.rs] --> window[gui/window.rs]
    window --> parts[gui: list, detail, panel, dialogs, steam_ids]
    window --> loader[gui/loader.rs]
    loader --> fetch[fetch/: fetching, streak, count, sources, zip, http, steam]
    parts --> fetch
    fetch --> load[load.rs]
    loader --> load
    parts --> report[report/: violations, writing]
    report --> lib
    parts --> lib[lib.rs, averages.rs, export.rs, table/columns.rs]
    load --> parse[parse.rs]
    parse --> files[parse/: header, older, players, body, chat, postgame]
    files --> names[names.rs]
```

### How a recording is laid out

The game does not document the format; what follows was found by reading recordings of save versions 64.3 and 68.9,
and from the parser aoc-mgz (github.com/happyleavesaoc/aoc-mgz) for the save versions before them. All numbers are
little-endian.

1. **The first 8 bytes:** where the header ends, as a number of bytes from the start of the file, then 4 bytes that
   are not used.
2. **The header:** compressed with raw deflate. Unpacked, it starts with `VER 9.4` and a zero byte, then the number
   save version. From save version 37 it is the float `-1.0` and then a number: 37 itself, or the save version
   times 65536. Before 37 it is the float alone; below 12.97 the file is not of this game and is refused. Then
   come the build, from 25.22, and the date played, from 26.16, in seconds since 1970-01-01 UTC. An older
   recording has no date played, and `PlayedAt::unknown()` shows as "N/A".
   Then the game's settings: the map, the game type, the victory condition, the speed and the rest, each at a fixed
   place that `game` in `src/parse/header.rs` names by its offset. Then the player slots; a used slot has a player
   number from 1 to 8. Then comes whether the game was ranked. The rest of the header is read only for a recording
   older than 61.5.
   **What changes with the save version.** Every such place in the code asks `Save::since` or `Save::adds`, so
   search for those to find them all:
   - From 37 up to 66.3 only the used slots are listed as players, and the unused ones follow in a shorter form.
     Before 37 and from 66.3 all eight are listed alike.
   - From 61.5 the settings name the map size, as tiles a side, where they named the AI difficulty before, and the
     AI difficulty is a byte among the flags. Older, the map size is read from the map itself, far into the header,
     by `map_dimension` in `src/parse/older.rs`: past the lobby's strings and the AI's scripts, which end in 4096
     zero bytes.
   - A slot grew with time: a count of civilizations from 61.5, with that many numbers from 63; 4 bytes at its end
     from 64.3; a second name from 66.3. The newest slots end with a text, read when one is there.
   - The settings grew by a byte from 61.5, and by another after 50, and by more before: 8 bytes from 13.34 and
     one from 25.06. A slot had 8 bytes more before 25.22, and 8 fewer before 25.06.
3. **The body:** after the header, 32 bytes of settings, then operations to the end of the file. Each starts with
   its kind:
   - `1`, an action: its length, that many bytes, and 4 more. The first byte is the kind of action, the second the
     player who gave it; every action counts as one command for APM. Kind `11` is a resignation.
   - `2`, a sync: the in-game milliseconds since the last sync. When the next number is 0, 360 bytes of checksums
     follow. The game length is the sum of all syncs.
   - `3`, a view lock: 12 bytes.
   - `4`, a chat message: a number that is not used, the text's length and the text, which is JSON. Chat at in-game
     time 0, with an empty `messageAGP`, or holding `<player_id,` (a notice the game wrote) is not shown.
   - `6`, the postgame block: the rest of the file, which ends with the bytes `ce a4 59 b1`. Not every recording has
     one. It holds the players' ratings.

An unknown kind stops the parse with an error that names the kind and where it was found. When a game patch breaks
the parsing, that error is the place to start: compare a new recording with the steps above, in `src/body.rs`.

### The columns of the recording list

`Column` in `src/table/columns.rs` lists the columns in the order they stand at first, and `HEADINGS` their headings
in the same order. `Column::shown` gives the columns to draw: "Outcome", "APM" and "Civilisation" only while a player
is selected, and none that `Options::hidden` holds, which the checkboxes of the "Table" tab of the Options window
fill. `Column::cell` gives a `Cell` for a recording: its text and, where the value has one, an `Icon`. "Export
recordings" writes the columns shown without a selected player, hidden or not, in the order of `Column`.

An `Icon`, in `src/table/pictures.rs`, is a picture built into the program. Those of `assets/ui/` are named one by
one there, as `Icon::WINNER`. Those of `assets/maps/` and `assets/civs/` are found by name: `build/resources.rs`
shrinks every picture of the two folders to 64 pixels and writes a table of them, and `Icon::of_map` and
`Icon::of_civilization` look a name up in it. A name and a picture match when they are the same once only letters
and digits are kept, in lower case, and the picture's first word, as `rm_`, is left out: "Black Forest" matches
`rm_black-forest.png`. To give a map or civilisation a picture, put a PNG file with such a name in the folder; a
name without a picture is shown alone. `Look` in `icons.rs` makes a texture of an icon the first time it is drawn.

`Display` in `src/table/arrangement.rs` is the choice of the "Table" tab's drop-down menu, and `Display::of` takes
the icon or the text out of a `Cell` accordingly; `Look` applies it in the recording list, the detail pane and the
player table. `Arrangement`, in the same file, holds the order the user dragged the columns into and the widths the
user dragged them to. `list.rs` reports a heading dropped on another column as `Choice::Move` and a border dragged
as `Choice::Widen`; a column with a width is drawn that wide and cut off, a column without one is as wide as its
content. Both are kept in `Options`, and so between runs.

`Global` in `src/table/global.rs` holds the choices of the "Global" tab: `Time`, in `src/table/clock.rs`, and
`Labels`. The recording list asks `Global::cell` for each cell and the detail pane `Global::match_cells`, which
write a date played by `Time::shown` and, with "Verbose", write a game type, a team format, "APM" and "N/A" out by
`Labels`. `Time::shown` moves the date played to the `Zone` chosen, adds an hour when `summer` says the moment falls
in the summer time that `turns` gives the zone, and ends with the zone's name from `NAMES`, as "EET" or "EEST".
"Local" asks `chrono` for the computer's offset. CSV files and reports never pass through `Global`, so they stay
"YYYY-MM-DD", in 24 hours and in UTC. To give a time zone a name or summer time, change `NAMES` or `turns`.

`src/table/browsing.rs` holds what the search bar, the arrow keys and a click with Shift or Ctrl do to a
`Collection`. `Collection::shown` gives the indexes of the recordings that match `Collection::search`: every word of
the text must be part of what `searched` collects from a recording, in lower case. The recording list, the averages
panel and the footer bar use `shown`; exports, "Remove selected" and reports use every recording held. `step` moves
the selection for an arrow key, and `tick_by` ticks by a value for `TickBy`, which `list.rs` reports as
`Choice::TickBy` when a value is clicked with Shift, Ctrl or both. The search bar has a fixed `Id`, "search bar", in
`card` of `window.rs`: with an automatic one it lost the keyboard when the detail pane disappeared, as the window
is then laid out anew.

To add a column: add it to `Column`, `Column::ALL` and `HEADINGS` at its place, give it a value in `of_recording`
or `cell`, and an order in `order` when its text does not sort rightly. For example, "Game version" is
`shown(recording.build)`, "N/A" for a recording older than save version 25.22, which holds no build.

### How recordings are fetched

"Fetch by profile ID" uses two sites, both in `src/fetch/sources.rs`:

1. **The match list**, from aoe2companion, which, unlike the game's own site, lists matches with no result:
   `https://data.aoe2companion.com/api/matches?profile_ids=8908806&leaderboard_ids=rm_1v1&page=1&per_page=50`.
   `per_page` is the number of matches to fetch, a `FetchCount` in `count.rs`, kept between 1 and 100 and saved
   with the options. Only `matchId`, `leaderboardId`, `started` and each player's `profileId` and `won` are read.
   `leaderboard_ids=rm_1v1` is asked for only with the radio button "Ranked 1v1": `FetchKind` in `sources.rs`, with
   `Ranked1v1` the default and `Any`, which leaves `leaderboard_ids` out and keeps every match listed. It is saved
   with the options, in `fetch_kind`. "Current win streak" always reads ranked 1v1 Random Map matches.
2. **Each recording**, from the game's own server, as a zip file that holds one `.aoe2record`:
   `https://api.ageofempires.com/api/GameStats/AgeII/GetMatchReplay/?gameId=1&profileId=8908806&matchId=1`.
   Without `matchId` the server answers 404. Every player uploads their own copy, so when the player's copy is
   missing (404), the other players' copies are tried in turn.

`fetching.rs` puts the two together and saves each recording in the folder that "Save fetched recordings in", in the
Options window, chooses, then loads it as if it had been dropped. That setting is a `SaveIn` in `src/load.rs`:
`Local`, the savegame folder; `Downloads`, the default, `downloads` beside the program; or `Custom`, a folder of the
user's own. `SaveIn::folder` gives the folder; with `Local` and no savegame folder it gives "savegame folder cannot be
found", and `Window::fetch` shows that and does not fetch. It is given the function that downloads, so the tests hand it a made-up server instead of the
network; `http.rs` is the real one. When fetching stops working, open the two addresses above in a browser: if the
list's fields have new names, change them in `sources.rs`; if the download address has moved, change `GAME_STATS`.

"Current win streak", in `streak.rs`, asks the game's own site twice, by POST with a JSON body built by
`stats_request` in `sources.rs`: `GetFullStats` for `mpStatList.currentWinStreak`, the length of the streak, and
`GetMatchList` for `matchList`, whose `dateTime` and `winLoss` give the times of the latest wins. The streak runs from
the oldest of its wins to the newest. Then aoe2companion's match list is read 100 at a time until it reaches back past
the oldest win, and every ranked 1v1 Random Map match that started within the streak is fetched, with no limit. A
match in it that the player lost (`won` false) is fetched too, and gives a warning. `GetMatchList` listed only the
latest 9 matches when tried; a streak with more wins than it lists stops with "Could not read the current win streak".

Every fetch returns a `Batch`: the recordings, the warnings, and whether the limit of 500 applies, which
`Collection::take` honours. The tests' made-up server, `tests/fetch/server.rs`, answers all four addresses.

A fetch also tells what it is doing as it goes, through the function it is given as `Tell`. A `Told` in
`fetching.rs` is one of three things: `Progress`, the text beside the spinner; `Before(index)`, said before the first
request for each match; and `Fetched`, an `Arrived` with a recording just fetched, the profile ID's player and whether
the limit of 500 applies. The window shows each recording at once: `Window::fetch` calls `Collection::start_fetch`,
the thread in `loader.rs` sends each `Told` to the window, and `Loader::poll` hands each `Arrived` to
`Collection::arrive`. The first arrival removes the recordings held before, when the option is "replace", and selects
the player; each recording is put where the sort of the recording list puts it, by `Collection::insert`. When the
fetch ends, `Collection::take` gets the whole `Batch` again; as the recordings have arrived already, it takes only
the errors, the warnings and the win streak. A batch that was never started with `start_fetch`, such as dropped
files, goes through the same steps in one go inside `take`.

The match fetch delay is a `FetchDelay` in `count.rs`, 1 to 5 seconds: `Bounded` there is one number kept between
two bounds, and `FetchCount` and `FetchDelay` are both made of it. The Options window keeps it as `fetch_delay`, and
its checkbox as `delay_on`; `Options::delay` gives the seconds, 0 when unticked. `Window::pace` hands them to the
running `Loader` on every frame, as `Signals::delay`, so a change holds from the next match. On `Told::Before`,
`paced` in `src/gui/dialogs/profile.rs` sleeps that long, a tenth of a second at a time so that "Cancel Fetch" ends
it, and does not pass the `Told` on, so "Fetching n/m" stays shown. `Pacing` in `http.rs` decides how long:
`Pacing::delay` gives 0 before the first match and after a match for which a retry wait was waited, which
`Pacing::noting`, wrapped round the function that waits, takes note of.

The selected player's Steam ID comes from aoe2companion too, from
`https://data.aoe2companion.com/api/profiles/8908806`, whose `steamId` is read by `src/fetch/steam.rs`. A player who
is not on Steam has none, and is shown "N/A".

The selected player is kept in `Collection`, with the selected recording, so that it stays when another recording is
selected. Each fetch makes the profile ID's player the selected player, by the `selected` of its `Batch`, with the
name ageofempires.com shows: `user.userName` of `GetFullStats`, read by `player_name` in `streak.rs`. A fetch that
fails is turned by `Batch::failed` into a batch with no recordings, the error as its warning and the profile ID's
player, with no name, as `selected`; `Wanted::run` in `src/gui/dialogs/profile.rs` does that. Opening recordings,
"Clear" and the start of a fetch (`Collection::start_fetch`) leave no player selected.

So that a wait is never taken for a hang, a fetch first shows "Reading the match list..." or, for a win streak,
"Reading the win streak...": `Stage::Listing` and `Stage::ReadingStreak` of `Progress` in `src/load.rs`, reported
before the first request, then "Fetching n/m". The window shows a spinner beside the progress.

When a server answers 429, too many requests, `status_failure` in `http.rs` turns it into `Failure::TooMany`, with a
`RetryAt` when the answer has a `Retry-After` header: the time to try again at, from its seconds or its date, and the
seconds to wait. `http.rs` reads the status and headers itself, as ureq is told not to turn a status into an error.
`retrying` wraps the function that downloads: while `AutoRetry`, the Options window's checkbox, is ticked, a request
answered 429 is made again after the wait, 60 seconds without `Retry-After`, and a 429 for that second try goes on as
before. The window counts the wait down as `Stage::Retrying`, "Retrying in n seconds...". "Cancel Fetch" is shown for
the whole fetch: it ends a wait as `Failure::Cancelled`, and `cancellable` in `http.rs`, wrapped round `retrying`,
answers every later request with `Failure::Cancelled` without sending it. Either failure makes `fetch_all` in
`fetching.rs` stop: the recordings fetched before it are kept, and a warning says why and names the matches not
fetched; the time of a `RetryAt` is in the message. Any other answer that fails stays an error of its match, and the
fetch goes on.

### How a report is made

"Report player", beside the player card, reports the selected player. `make_report` in
`src/report/violations.rs` picks, among the recordings held, those in which the player played that break the
`Violation` chosen: `EloDeflation`, a ranked match under 00:10:00 that the player lost; `DisconnectAbuse`, a ranked
match with no recorded winner, within the player's win streak if one is known; or `Custom`, a ticked recording.
`Violation` also holds each choice's tooltip, its subject (empty for `Custom`) and the least number of matches a
report needs (`least_included`: 5, or 1 for `Custom`). Its text is written by `report_text` in
`src/report/text.rs`, and the folder's name, such as `Hera 8908806`, by `folder_name`. A field not known is left out
of the text, never shown as "N/A". A `Report` holds a `subject` and a `body`. The win streak is the `Streak` that "Current win streak" read: `fetch_streak` puts
it in its `Batch`, and `Collection::take` keeps it in `streaks`, by profile ID, until the program closes. A report
asks no server.
`Report::write` in `src/report/writing.rs` then writes the folder in `reports` beside the program, with `report.txt`
and the recordings in zip files of at most `MOST_BYTES`, 50 000 000 bytes, the most the support form takes, oldest
first, stored without compression. `parts_of` fills each zip file while the next recording fits, from the sizes of
the files, as `entry_bytes` and `END_BYTES` reckon a zip file's size exactly. One zip file is `replay_files.zip`, more
are `replay_files_1.zip`, `replay_files_2.zip` and so on. It first removes every such zip file already in the folder.
`zip_name` names each zip file, and `zip_names` lists every name for the text, from the count of zip files:
`write_zips` returns the count, and `make_report` reckons it with `zip_count` before any zip file is written.
Each recording is read from `Held::path`. `write` returns a `Written`, whose `warning` warns of more zip files than
`MOST_ATTACHED`, 5, the most attachments the support form takes.

`make_in_steps` in `src/report/steps.rs` is what "Make report" runs, in three `Step`s, reporting each when done:
`Finding`, `choose` in `violations.rs`; `Aggregating`, `write_zips` in `writing.rs`; and `Generating`, the subject
and body, and `report.txt`. With fewer than `least_included` matches included it stops at `Finding` with "not
enough data". `make_report` and `Report::write` do the same without steps and without that least, for the tests of
the text.

`src/gui/dialogs/progress.rs` runs `make_in_steps` on a thread of its own and shows its progress window, an egui
`Modal` over the report window: each step's line, `Step::working`, with a spinner, turns into its name and a green
checkmark when done. A step that fails gets a red cross and the error under the lines, and a "Close" button;
otherwise the progress window closes `SHOWN_FOR`, 1 second, after the last checkmark.

`src/gui/dialogs/report.rs` shows the report window as a window of its own, an egui viewport
(`show_viewport_immediate`), so that Windows moves and resizes it and it can leave the application's window. It opens
centred on the application's window at `OPENED`, 800 by 650 points, or the screen's size if smaller; its place is
set once, in `opened`, and not again while it is open. While the Steam ID is looked up, "Make report" is greyed out
with a spinner and "Looking up the Steam ID...". When the report is made, it shows the subject and body in fields to
edit, each with a "Copy" button, and the warning; an edit is lost when the window closes or the next report is made.
It has Windows' `explorer` open the folder, and `rundll32 url.dll,FileProtocolHandler` the support form's address in
the default browser; `explorer` given that address opens the Documents folder. To change the form, change `SUPPORT`
there.

### Tests

Run the tests with `cargo test`. GitHub runs them on every push and pull request; a green tick in the
repository's **Actions** tab means they all passed.

GitHub also runs `.github/scripts/check-rules.sh`, which checks what a script can check without knowing the language of
the code: that no folder holds too many files, that no two files share a name, that no line or file of code is too long,
that the development log keeps its form, and that `TESTS.md` numbers its tests 1, 2, 3 and so on. Run it yourself before
you commit, from the project's folder:

```
bash .github/scripts/check-rules.sh
```

On Windows, run it in Git Bash. Each line says `ok`, `skip`, `todo` or `FAIL`, and every `FAIL` names the file and the
rule. A `todo` does not fail: it lists the placeholders, names in double braces, still to fill in from the template.

When you add, change or remove a test, update `TESTS.md`. Real recordings are kept out of Git, as they hold players'
names, so the tests build made-up recordings with `tests/synthetic/mod.rs`; when you learn a new field of the format,
teach it to that file first, then to the parser. `tests/fetch/fetch_by_profile.rs` and `tests/fetch/win_streak.rs` test
fetching against a made-up server, `tests/fetch/server.rs`, and `tests/fetch/kinds_of_matches.rs` the choice of "Any"
or "Ranked 1v1" against it, `tests/fetch/cancelled_fetch.rs` "Cancel Fetch", `tests/fetch/arriving.rs` the
recordings shown as they are fetched and `tests/fetch/delayed.rs` the match fetch delay; `tests/gui/table_columns.rs` tests the columns added later and the tabs of
the Options window, `tests/gui/table_look.rs` the icons, the pictures, the headers of the Options window and
"Civilisation", `tests/gui/table_dragged.rs` the order and widths of the columns, `tests/gui/table_browsed.rs` the
arrow keys, the clicks with Shift or Ctrl and the search bar, and `tests/gui/global_tab.rs` the "Global" tab, with
the dates it tests written as seconds since 1970; `tests/synthetic/old_patches.rs` tests recordings of older save
versions, for which `Game` has the field `save`; `tests/report/custom_report.rs`
tests the "Custom" report. The server serves match lists, a win streak and zipped made-up recordings, and answers 429
as often as `too_many_left` and `list_too_many` say; no test uses the network.

`tests/gui/window_drawn.rs` tests the window itself. `tests/gui/driver.rs` draws `Window::draw` with egui and no
screen, at 1280 by 720: it drops files on the window, clicks a text that is shown, presses keys, and reads back the
texts shown and where they are. Each click lets a tenth of a second pass per frame, so that two clicks are not taken
for a double click. A test never clicks what opens a native file dialog, as nobody would close it, nor what reaches the
network, such as "Fetch" or a player in the detail pane.

Each test's name starts with its number in three digits, such as `test_042_...`. Within a file the tests run in
the order of their names, so three digits keep `test_100` after `test_099`. Test files run in the order of their
names too; a file in a folder of `tests/`, such as `tests/fetch/`, is named in `Cargo.toml` so that it runs in its
place.

To lay out the code the way it is now, run `cargo fmt -- --config max_width=120,use_small_heuristics=Max`.

Most of accessibility cannot be tested. `.github/ACCESSIBILITY.md` lists every success criterion of WCAG 2.2 AA; those
marked **human verification required** you check yourself, by using the interface as the item says, whenever a change
touches what the item is about. Mark each `[x]` when it holds.

AI agents write code by `ub-mode`, which runs three tools that are not part of the project: crapper, which scores
each function by how complex it is and how much of it the tests run; dryer, which finds code written twice; and
mutator, which changes the code on purpose to see whether a test notices. They need Python 3.11 or newer; for C also
gcc, CMake and gcovr (`pip install gcovr`), and on Windows Ninja. To have them, clone them once next to the project's
folder, in Git Bash:

```
cd ..
git clone https://github.com/cnordenb/crapper
git clone https://github.com/cnordenb/dryer
git clone https://github.com/cnordenb/mutator
```

The first run of each sets itself up. What they write in the project, `.metrics/` and `target/`, Git leaves out.
`AGENTS.md` lists the languages they work for.

### Rules for changing the code

`RULES.md` has the full list; the tests and `check-rules.sh` check most of it.

- No file over 400 lines of code, no function over 60, and no line over 120 characters.
- No folder over 7 files, except `assets/` and `documentation/DEVLOG/`; the main folder may hold 8.
- No two files with the same name, except `SKILL.md`.
- No comments in the code. Explain what needs explaining in this guide instead.
- Every function scores under 10 with crapper (Rule 25 allows a test written for that). Keep drawing functions
  short and test them through `tests/gui/driver.rs`. A choice that a test cannot click, such as one that opens a file
  dialog, goes in a table of its own, as `FILE_ITEMS` in `window.rs` and `SOURCES` in `open.rs`, so that its function
  has no branch left.
- Give every new button a tooltip with `.on_hover_text("...")`: one simple sentence that starts with a verb in the
  imperative, such as "Remove this recording.". egui shows none while the button is disabled. What only opens a menu,
  such as "File" or "Open", is not a button and gets none.
- `REQUIREMENTS.md` defines what the project does, and only the chief developer may change it.
- Record what you change, and why, in the last part of `documentation/DEVLOG/`, under the day's date, and list any
  decision in `DECISIONS.md`.
- Only humans commit. AI agents leave their work for a human to read, test and commit.
