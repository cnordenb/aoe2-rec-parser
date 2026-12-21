# aoe2-rec-parser: maintainer's guide

1. [Publish a release](#publish-a-release)
2. [How the code works](#how-the-code-works)
   - [Files and folders](#files-and-folders)
   - [Diagram](#diagram)
   - [How a recording is laid out](#how-a-recording-is-laid-out)
   - [The columns of the recording list](#the-columns-of-the-recording-list)
   - [How recordings are fetched](#how-recordings-are-fetched)
   - [The chat of the detail pane](#the-chat-of-the-detail-pane)
   - [What happens at startup](#what-happens-at-startup)
   - [How a report is made](#how-a-report-is-made)
   - [The raw text of a recording](#the-raw-text-of-a-recording)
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
| `src/parse.rs` | `parse`, which turns the bytes of a recording into a `Recording`, using the files in `src/parse/`, and `raw`, which gives the body's operations one by one for the raw text. |
| `src/parse/header.rs` | Unpacks the header and reads the save version, the date played, the settings and the player slots. `Save` says what a save version holds. |
| `src/parse/older.rs` | For a recording older than save version 61.5, walks on through the header to the map, where its size is. |
| `src/parse/players.rs` | Reads one player slot, and decides each player's outcome from the first winning cheat code, or else from who resigned. |
| `src/parse/body.rs` | Reads the body, operation by operation: the game length, each player's commands, resignations, the first winning cheat code and chat. |
| `src/parse/chat.rs` | Turns a chat line's JSON into a `ChatMessage`: its sender, its audience and its text or taunt; and makes the events: an advance from each notice of the game, a resignation from each resign action. |
| `src/chat/events.rs` | `Event`, an advance or a resignation, and `Recording::chat_lines`: the chat of the detail pane, events and chat messages together, as spans of text with their colours. |
| `src/parse/postgame.rs` | Reads the players' ratings from the postgame block, which is read from its end backwards. |
| `src/parse/reader.rs` | `Reader`, which takes bytes from the front of a slice and fails if it ends too early. |
| `src/names.rs`, `src/names/` | The tables that turn ids into names: maps, civilizations, game types, colours, taunts and settings. |
| `src/format.rs` | `PlayedAt`, `GameLength`, and `shown`, which writes "N/A" for a value that is not known. |
| `src/load.rs` | `load`, `Collection` (the recordings held, at most 500 save a win streak, which are ticked, and the footer bar's text), `Recording::duplicates`, `Progress`, `SaveIn` and `savegame_folder`. |
| `src/table/columns.rs` | `Column`, the columns of the recording list: their headings, which are shown, the `Cell` of each for a recording, and their order when sorted. |
| `src/table/pictures.rs` | `Icon`, a picture built into the program, which a cell stands after: the icons of `assets/ui/`, and the pictures of maps and civilisations found by name. |
| `src/table/arrangement.rs` | `Display`, whether icons, labels or both are shown, and `Arrangement`, the order and widths the user gave the columns. |
| `src/table/clock.rs` | `Time`, the choices under "Time" of the "Global" tab, which writes a date played in a time zone, with its summer time and name. Uses `chrono` for the computer's time zone. |
| `src/table/global.rs` | `Global`, the choices of the "Global" tab, which gives the cells of the recording list and the detail pane, and `Labels`, "Brief" or "Verbose". |
| `src/table/browsing.rs` | What the search bar, the arrow keys and a click with Shift or Ctrl do to the recordings held. |
| `src/averages.rs` | `averages`, the numbers of the averages panel, and `pickable`, the players the user may pick. |
| `src/export.rs` | The two CSV exports, and `player_values`, a player's values as the player table shows them. |
| `src/raw/` | The raw text of a recording: `listing.rs` writes it, and gives the file name that "Export raw text" proposes; `kinds.rs` names the kinds of action. |
| `src/table/length_filter.rs` | `LengthFilter`, the game length filter: its two game lengths, how they are typed and shown, and where each stands on the slider. |
| `src/fetch/results/match_result.rs` | Asks ageofempires.com about a match (`Query`), and gives the answer (`Verdict`) to a recording: whether the match is a disconnect and, where the recording holds no winner, the players' outcomes and the winner; reads the match ID from a file's name. |
| `src/fetch/results/match_data.rs` | `fetch_match_data`, a match data fetch: asks ageofempires.com about recordings one after another, tells each answer, and stops at a 429 that is not made again. |
| `src/gui/starting/startup.rs` | What the window does once when the program starts: the question of which account to use, and the savegame folder to load. |
| `src/fetch/results/match_pages.rs` | The address of a match's page on ageofempires.com, aoe2insights.com and aoe2companion.com, and the command that shows a file in its folder. |
| `src/gui/menus/row_menu.rs` | The menu shown by right-clicking a row of the recording list, with "Export raw text" last. |
| `src/gui/reporting/chat_list.rs` | The chat messages of the report window, with a checkbox for each message of the reported player, and which of them are ticked. |
| `src/gui/filters/length_window.rs` | The "Filter" window: the two text fields and the slider with two knobs between them. |
| `src/fetch/` | Fetching by profile ID: `sources.rs`, `zip.rs`, `fetching.rs`, `http.rs`, the number of matches to fetch and the request delay, `count.rs`, the current win streak, `streak.rs`, and the Steam ID of a player, `steam.rs`; see [How recordings are fetched](#how-recordings-are-fetched). |
| `src/report/` | Reporting a player: which matches are included, `violations.rs`, the chat messages to tick and to quote, `chat_log.rs`, the body, `text.rs`, the folder with `report.txt` and the zip files, `writing.rs`, and the three steps of making it, `steps.rs`; see [How a report is made](#how-a-report-is-made). |
| `src/gui/main.rs` | The program, and the only file of `src/gui/` outside the library. Starts the window, titled "AoE2 Rec Parser", and keeps its size and position between runs. It builds the event loop itself so as to switch raw mouse motion off: left on, a mouse that jitters while still made the window redraw some 160 times a second and slowed the whole display. |
| `src/gui/window.rs` | The window: the menus, Ctrl+O, files dropped onto it, the messages, the player card, the search bar with the button "Filter", the footer bar, and where each part is drawn. |
| `src/gui/loader.rs` | Runs a job, parsing files, loading the savegame folder at startup or fetching, on a thread of its own, so that the window keeps answering, and reports progress. |
| `src/gui/list.rs`, `detail.rs`, `panel.rs` | The recording list, the detail pane and the averages panel. |
| `src/gui/dialogs/` | The Options window, `options.rs`, the "Fetch by profile ID" window, `profile.rs`, the choice of where to open from, `open.rs`, the "Help" menu and its "Support" and "About" windows, `help.rs`, the program's icon, the external icon and the icons of the recording list's cells, `icons.rs`, the "Report player" window, `report.rs`, which also opens the report's folder and the support form, and its progress window, `progress.rs`. |
| `src/gui/steam_ids.rs` | Looks up the selected player's Steam ID on a thread of its own, and keeps each answer until the program closes. |

### Files and folders

| File or folder | What it holds |
| --- | --- |
| `documentation/` | This guide, `RULES.md`, `REQUIREMENTS.md`, `TESTS.md`, `DECISIONS.md`, `TERMINOLOGY.md`, `draft_REQUIREMENTS.md` while requirements are drafted (removed once they are adopted), and the development log in `DEVLOG/`. |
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
| `tests/` | The tests. `tests/synthetic/` builds made-up recordings for them; `tests/fetch/` holds the tests of fetching, `tests/report/` those of reports, `tests/gui/` those of the window, `tests/help/` those of the "Help" menu, `tests/raw/` those of "Export raw text", `tests/filter/` those of the game length filter, `tests/outcome/` those of the site result, of "Drop/Disconnect" and of the winner of a team game, `tests/menu/` those of the menu of a recording, `tests/columns/` those of "Match ID", `tests/folders/` those of the choices of folders, `tests/duplicates/` those of duplicates, `tests/asking/` those of asking ageofempires.com after loading, `tests/startup/` those of the start of the program, and `tests/accounts/` those of the choice of account. |
| `assets/` | Files that are not code. `assets/icons/` holds `aoe2-rec-parser.ico`, the program's icon, and `external.ico`, shown after each link that opens a web page. `assets/ui/` holds the game's icons, `assets/maps/` its pictures of maps and `assets/civs/` those of civilisations; see [The columns of the recording list](#the-columns-of-the-recording-list). |
| `build/resources.rs` | Run by Cargo before building, as `Cargo.toml`'s `build` says: puts the program's icon into `aoe2-rec-parser.exe` with `winresource`, and shrinks the pictures of `assets/maps/` and `assets/civs/` with `image` into Cargo's build folder, with a table of them that `src/table/pictures.rs` reads. |
| `temp/` | Real recordings for trying the program; Git leaves this folder out. |

### Diagram

```mermaid
flowchart TD
    main[gui/main.rs] --> window[gui/window.rs]
    window --> parts[gui: list, detail, panel, dialogs, menus, reporting, starting, steam_ids]
    window --> loader[gui/loader.rs]
    loader --> fetch[fetch/: fetching, streak, count, sources, zip, http, steam]
    parts --> fetch
    fetch --> load[load.rs]
    loader --> load
    parts --> report[report/: violations, chat_log, writing]
    report --> lib
    parts --> lib[lib.rs, averages.rs, export.rs, raw/, table/]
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
     player who gave it; every action counts as one command for APM. Kind `11` is a resignation: `winners` in
     `src/parse/players.rs` gives the win to the one team with no resignation, or else to the one team of which
     not every player resigned. Kind `103` with
     command `6` is a cheat code, its number in the eleventh byte: `105` is "black death" and `114` "i r winner",
     the winning cheat codes, which `WINNING_CHEAT_CODES` in `body.rs` lists. `parse` in `src/parse.rs` heeds
     them only in a match with cheats enabled.
   - `2`, a sync: the in-game milliseconds since the last sync. When the next number is 0, 360 bytes of checksums
     follow. The game length is the sum of all syncs.
   - `3`, a view lock: 12 bytes.
   - `4`, a chat message: a number that is not used, the text's length and the text, which is JSON. Chat at in-game
     time 0 or with an empty `messageAGP` is not shown. Chat holding `<player_id,` is a notice the game wrote when
     a player advanced to a new age: it is no chat message but an event, see below.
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
one there, as `Icon::WINNER`. Those of `assets/ui/colours/` are the swatches of the player table: `Icon::of_colour`
finds one by the colour's name, as `5_cyan.png` for "Cyan", and `swatch` in `src/gui/detail.rs` draws it. A player
colour is one colour: `assets/ui/colours/player_colours.csv` lists the eight, and `COLOURS` in
`src/names/tables.rs` holds the same values. When the file changes, change `COLOURS` to match. Those of `assets/maps/` and `assets/civs/` are found by name: `build/resources.rs`
shrinks every picture of the two folders to 64 pixels and writes a table of them, and `Icon::of_map` and
`Icon::of_civilization` look a name up in it. A name and a picture match when they are the same once only letters
and digits are kept, in lower case, and the picture's first word, as `rm_`, is left out: "Black Forest" matches
`rm_black-forest.png`. To give a map or civilisation a picture, put a PNG file with such a name in the folder; a
name without a picture is shown alone. `Look` in `icons.rs` makes a texture of an icon the first time it is drawn.

`Display` in `src/table/arrangement.rs` is the choice of the "Table" tab's drop-down menu, and `Display::of` takes
the icon or the text out of a `Cell` accordingly; `Look` applies it in the recording list, the detail pane and the
player table. `Arrangement`, in the same file, holds the order the user dragged the columns into and the widths the
user dragged them to. `list.rs` reports a heading dropped on another column as `Arrange::Move` and a border dragged
as `Arrange::Widen`, both inside `Choice::Arrange`, which `Arrangement::arrange` carries out; a column with a width
is drawn that wide and cut off, a column without one is as wide as its content. Both are kept in `Options`, and so
between runs.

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

`Collection::length` is the game length filter, a `LengthFilter` of `src/table/length_filter.rs`. `Collection::shows`
asks it first, so a recording outside its two game lengths is hidden wherever the search bar would hide one. A game
length is compared in whole seconds, as it is shown. The slider is drawn by `slider` in
`src/gui/filters/length_window.rs`: a press moves the nearer knob to the pointer. Its scale is uneven,
`seconds_at` raising the place on the slider to the fourth power, so that half of the slider is 6 hours and 15
minutes and short games have room. A text that is no game length leaves the value as it was, and a minimum set
above the maximum takes the maximum along.

To add a column: add it to `Column`, `Column::ALL` and `HEADINGS` at its place, give it a value in `of_recording`
or `cell`, and an order in `order` when its text does not sort rightly. For example, "Game version" is
`shown(recording.build)`, "N/A" for a recording older than save version 25.22, which holds no build. A column that
is hidden until the user ticks it, as "Match ID" and "Game version" are, is listed in `hidden` of `Options::default`
in `src/gui/dialogs/options.rs`. "Match ID" is `Recording::match_id`, which `load_held` reads from a file name like
`AgeIIDE_Replay_527787923.aoe2record`.

While "Allow duplicate matches in the table" of the "Table" tab is unticked, `Window::draw` sets
`Collection::single`, and `Collection::place` then puts a recording in the place of the one it
`Recording::duplicates`: the same date played, when it is known, and the same players by profile ID and name.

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
`Local`, the default, the savegame folder; or `Custom`, a folder of the user's own. A setting saved as "Downloads" by
an older version is read as `Local`. `SaveIn::folder` gives the folder; with `Local` and no savegame folder it gives
"savegame folder cannot be found", and `Window::fetch` shows that and does not fetch. `fetching.rs` is given the
function that downloads, so the tests hand it a made-up server instead of the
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
`Collection::take` honours. The tests' made-up server, `tests/fetch/server.rs`, answers all five addresses.

The winner comes first from the recording (Requirements 671 to 685). Only when the recording holds none does the
answer of ageofempires.com decide. A `Query` in `src/fetch/results/match_result.rs` is the path of a recording, its
match ID and one player's profile ID; `Query::ask` posts them to `GetMatchDetail`, which answers with a `playerList`
of `userId` and `winLoss`, "Win" or "Loss", and gives a `Verdict`. `Recording::answer` takes the verdict: it sets
`dropped`, and, when `has_winner` is false, gives each player listed the result as the outcome and makes the players
who won the `recorded_winner`, so that "Winner", "Outcome" and the win rate follow.

The window never waits for that answer. A match data fetch asks, as a job of `loader.rs` like any fetch:
`fetch_match_data` in `src/fetch/results/match_data.rs` asks about one recording after another, and after each answer
tells it as `Told::Answered`, which `Loader::poll` gives to `Collection::answered`, and tells the progress, "Fetching
match data... (n/m)"; `asking` in `loader.rs` gives the progress it starts with, 0 of m. A recording that is to be
asked about has `Recording::awaited` set, by `Held::await_site`. Two things set it. While "Automatically fetch
outcome data on loaded recs" is ticked (`Options::match_data`),
`Window::loaded` calls `Collection::await_batch` for the recordings of each batch loaded, startup included, once the
whole batch is held. While it is unticked, the window shows "Check for drops" instead, and `Collection::check_drops`
awaits each recording that `Recording::unsettled` names: "Drop/Disconnect" is "N/A", or it is "No" and the recording
holds no winner. A recording with no match ID or no profile ID is never awaited. On every frame `Window::fetch_data`
starts a match data fetch for `Collection::due`, the queries of the awaited recordings, when no other job runs. When
it ends, `Window::asked` calls `Collection::release`, so that a recording not answered about shows "N/A" again, and
shows the message of a fetch that a 429 stopped, which gives the number of recordings not asked about. While a
recording is awaited, `Column::awaits` makes `list.rs` draw a spinner under "Drop/Disconnect", and under "Outcome"
when the recording holds no winner; `detail.rs` does the same for "Winner". The values themselves stay as they were,
so a sort, a report and an export take an awaited value as "N/A". "Check for drops" is disabled while any recording is
awaited.

The same answer tells whether the match is a disconnect (Requirements 566 to 571), kept in `Recording::dropped`:

| Answer of `GetMatchDetail` | `dropped` | "Drop/Disconnect" |
| --- | --- | --- |
| HTTP 204 with no content | `Some(true)` | "Yes" |
| HTTP 200 with a result, "Win" or "Loss" | `Some(false)` | "No" |
| HTTP 200 with the text `null`, any other answer, or none | `None` | "N/A" |

`status_failure` in `http.rs` turns HTTP 204 into `Failure::NoContent`, so that `dropped` in `match_result.rs` can
tell it from an empty answer of another status. A recording that is not asked about keeps `None`. The "Disconnect
abuse" report takes only ranked matches whose `dropped` is `Some(true)`.

Right-clicking a row of the recording list shows the menu of `src/gui/menus/row_menu.rs`. `Site::page` in
`src/fetch/results/match_pages.rs` gives the address of the match's page on each of the three sites, from the match
ID in the file's name; with no match ID it gives none, and the item is disabled. To change an address, change
`DETAILS`, `INSIGHTS` or `COMPANION` there. `reveal` builds the command `explorer /select,` with the file's path,
which opens the folder with the file selected.

A fetch also tells what it is doing as it goes, through the function it is given as `Tell`. A `Told` in `fetching.rs`
is one of three things: `Progress`, the text beside the spinner; `Fetched`, an `Arrived` with a recording just
fetched, the profile ID's player and whether the limit of 500 applies; and `Answered`, an answer of a match data
fetch. The window shows each recording at once: `Window::fetch` calls `Collection::start_fetch`, the thread in
`loader.rs` sends each `Told` to the window, and `Loader::poll` gives each `Arrived` to `Collection::arrive`. The
first arrival removes the recordings held before, when the option is "replace",
and selects the player; each recording is put where the sort of the recording list puts it, by `Collection::insert`.
When the fetch ends, `Collection::take` gets the whole `Batch` again; as the recordings have arrived already, it takes
only the errors, the warnings and the win streak. A batch that was never started with `start_fetch`, such as dropped
files, goes through the same steps in one go inside `take`. A job of `loader.rs` ends as a `Done`: `Loaded` with a
batch, or `Asked` when it was a match data fetch.

Every request passes through the gate, `Gate` in `http.rs`: the requests of a fetch, of a match data fetch, for a
Steam ID and for the player name of an account. The window has one, in its `Net`, which also holds the function that
makes a sender of requests and the function that sleeps; each thread that sends requests gets a copy of the `Net`, and
`Net::sending` gives it a sender that goes through the gate. The gate lets one request through at a time, which is
what keeps every other request back during a wait. `Window::draw` hands it the two settings on every frame, with
`Gate::set`, so a change holds from the next request: `Options::auto_retry`, and `Options::delay`, the seconds of the
request delay, 0 when its checkbox `delay_on` is unticked. The request delay is a `RequestDelay` in `count.rs`, 1 to 5
seconds: `Bounded` there is one number kept between two bounds, and `FetchCount` and `RequestDelay` are both made of
it. Before a request, `Gate::delayed` sleeps until the request delay has passed since the answer before, a tenth of a
second at a time so that "Cancel Fetch" ends it; the progress stays shown meanwhile.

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
before the first request, then "Fetching recs... (n/m)". The window shows a spinner beside the progress.

When a server answers 429, too many requests, `status_failure` in `http.rs` turns it into `Failure::TooMany`, with a
`RetryAt` when the answer has a `Retry-After` header: the time to try again at, from its seconds or its date, which is
only shown in the message. `http.rs` reads the status and headers itself, as ureq is told not to turn a status into an
error. While `AutoRetry`, the Options window's checkbox, is ticked, `Gate::pass` makes a request answered 429 again
after the retry wait, always 60 seconds, and a 429 for that second try goes on as a failure; unticked, the first 429
does. `Gate::waited` counts the wait down, and `Gate::retrying` gives the window its text, "Retrying in n seconds...",
whichever request waits. "Cancel Fetch" is shown for the whole of a fetch and of a match data fetch: it ends a wait as
`Failure::Cancelled`, and `cancellable` in `http.rs`, wrapped round the gate's sender by `sending` in `loader.rs`,
answers every later request with `Failure::Cancelled` without sending it. Either failure makes `fetch_all` in
`fetching.rs` stop: the recordings fetched before it are kept, and a warning says why and names the matches not
fetched; the time of a `RetryAt` is in the message. `fetch_match_data` stops in the same way. Any other answer that
fails stays an error of its match, and the fetch goes on.

### The chat of the detail pane

The chat shows chat messages and events together, in the order of their in-game times. An `Event`, in
`src/chat/events.rs`, is an advance to a new age or a resignation; `Recording::events` holds them, apart from
`Recording::chat`, so "Has chats" and the "Chat messages" report never see them. `events` in `src/parse/chat.rs`
makes them. A resignation is a resign action, with the time of the syncs before it. An advance is a notice of the
game; its text is in the language of the game that saved the recording, so the text is not read: a player's first
notice is the advance to the age after the starting age, the next to the age after that, by `AGES`. With an
unknown starting age no advance is shown.

`Recording::chat_lines` gives each line as spans, pieces of text each with a colour or none:

```
[00:14:58]   Bob advanced to the Castle Age.          the time plain, the rest in Bob's colour
[00:15:02]   Alice   (To   Bob   ): hi                "Alice" and "Bob" each in their colour
```

`chat` in `src/gui/detail.rs` draws a line as one label of several colours. A player colour is the value of
`COLOURS`; a player is found by name.

### What happens at startup

`Window::new`, which only the program calls, makes the `Startup` of `src/gui/starting/startup.rs` pending, and
`startup::show` then runs on each frame until it is done. `accounts` in `src/load.rs` lists the folders of
`Games\Age of Empires 2 DE` in the user's home folder that hold a `savegame` folder; each is named by a Steam ID.
With more than one, and no `Options::account` saved, a window asks which account to use, with a button for each. The
buttons show the Steam IDs until `account_name` in `src/fetch/steam.rs` has the player names from aoe2companion,
`https://data.aoe2companion.com/api/profiles?steam_id=` and the Steam ID; the window cannot be closed without a
choice. The choice is kept in `Options::account`, and `savegame_of` gives that account's savegame folder from then
on, for "Open", "Local" and "Save fetched recordings in"; with no account chosen it gives the savegame folder with
the newest file, as before.

Then, unless "Open local recs on app startup" of the "Global" tab is unticked (`Options::startup`), `loader::startup`
loads the 100 recordings of the savegame folder that were played last. `played_last` in `src/load.rs` reads only
the header of each file for its date played, so a folder of thousands of recordings is sorted without reading them
whole. With no savegame folder nothing is loaded and nothing is said.

### How a report is made

"Report player", beside the player card, reports the selected player. `make_report` in
`src/report/violations.rs` picks, among the recordings held, those in which the player played that break the
`Violation` chosen: `EloDeflation`, a ranked match under 00:10:00 that the player lost; `DisconnectAbuse`, a ranked
match whose "Drop/Disconnect" is "Yes", within the player's win streak if one is known; `ChatMessages`, a recording
with a quoted chat message; or `Custom`, a ticked recording.
`Violation` also holds each choice's tooltip, its subject (empty for `Custom`, "Inappropriate chat messages" for
`ChatMessages`) and the least number of matches a report needs (`least_included`: 5, or 1 for `Custom` and
`ChatMessages`). Its text is written by `report_text` in
`src/report/text.rs`, and the folder's name, such as `Hera 8908806`, by `folder_name`. A field not known is left out
of the text, never shown as "N/A". A `Report` holds a `subject` and a `body`. The win streak is the `Streak` that "Current win streak" read: `fetch_streak` puts
it in its `Batch`, and `Collection::take` keeps it in `streaks`, by profile ID, until the program closes. A report
asks no server.

While "Chat messages" is chosen, the report window lists chat messages with `show` of
`src/gui/reporting/chat_list.rs`. `chat_log` in `src/report/chat_log.rs` gives them: one `ChatGroup` for each
recording held in which the reported player sent a chat message, oldest first, with every chat message of the match
as a `ChatLine`. A line that is `own`, sent by the reported player, gets a checkbox; any other is drawn in grey. The
ticks are kept in `Quoted`, by the recording's path and the message's place in `Recording::chat`, and are cleared
when the report window closes. When "Make report" is clicked, `Quoted::applied` writes them into `Held::quoted` of
the recordings handed to the report, and `chat_messages` in `text.rs` quotes them under the line of their match:

```
Match: 42, Date: 2025-10-31, Time: 09:22:09 UTC, Replay: AgeIIDE_Replay_42.aoe2record
00:00:02 [All] "noob"
```
`Report::write` in `src/report/writing.rs` then writes the folder in `reports` beside the program, with `report.txt`
and the recordings in zip files of at most `MOST_BYTES`, 50 000 000 bytes, the most the support form takes, oldest
first, stored without compression. `parts_of` fills each zip file while the next recording fits, from the sizes of
the files, as `entry_bytes` and `END_BYTES` reckon a zip file's size exactly. One zip file is `replay_files.zip`, more
are `replay_files_1.zip`, `replay_files_2.zip` and so on. It first removes every such zip file already in the folder.
`zip_name` names each zip file, and `zip_names` lists every name for the text, from the count of zip files:
`write_zips` returns the count, and `make_report` reckons it with `zip_count` before any zip file is written.
Each recording is read from `Held::path`. `write` returns a `Written`, whose `warning` warns of more zip files than
`MOST_ATTACHED`, 5, the most attachments the support form takes.

"Skip compression when possible", a checkbox of the report window kept in `Options::skip_compression`, changes how
the recordings are put in the folder. `Packing::of` in `writing.rs` gives `Loose` when it is ticked and at most
`MOST_LOOSE`, 5, matches are included, else `Zipped`. `pack` first removes what an earlier report put in the folder:
the zip files and every recording. With `Loose`, `loose` copies each recording under its own name; one larger than
`MOST_BYTES` goes into a zip file of its own, compressed by `deflated_zip` and named as the recording with `.zip`
after it, and when that zip file is still too large its name is kept in `Written::oversized`, for which `warning`
adds a line. A report with no `replay_files` zip file has no zip names for its text, so `found` in `text.rs` writes
"You can find their replay files as attachments.", and `Step::name_for` gives the progress line "Aggregating files
of replays".

`make_in_steps` in `src/report/steps.rs` is what "Make report" runs, in three `Step`s, reporting each when done,
with the `Packing`: `Finding`, `choose` in `violations.rs`; `Aggregating`, `pack` in `writing.rs`; and `Generating`,
the subject
and body, and `report.txt`. With fewer than `least_included` matches included it stops at `Finding` with "not
enough data". `make_report` and `Report::write` do the same without steps and without that least, for the tests of
the text.

`src/gui/dialogs/progress.rs` runs `make_in_steps` on a thread of its own and shows its progress window, an egui
`Modal` over the report window: each step's line, `Step::working_for`, with a spinner, turns into its name and a green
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

### The raw text of a recording

"Export raw text", the last item of the menu of a recording, saves that row's recording as text. `list.rs`
reports the click as `Choice::ExportRaw`; `Collection::raw_export` in `src/raw/listing.rs` gives the name to
propose for the row, and its `save` reads the file again; `raw_text` writes a part
"Header", with the rows of the detail pane's match data and one line a player, and a part "Body", with one line for
each action, chat and postgame block
that `operations` of `src/parse/body.rs` gives, in the order of the file. A sync and a view lock get no line; the
syncs still move the game time of the lines after them:

```
00:00:02.084  action          Alice  cheat code "i r winner"  67 01 10 00 06 00 00 00 01 00 72 00
```

A line is the game time, the kind of the operation, and its detail. An action gives its player, its kind and its
bytes; `kind_name` in `src/raw/kinds.rs` names the kinds that are known, after aoc-mgz, and writes "kind 37" for
any other. To name a kind, add it to `KINDS`. To name a cheat code, add it to `WINNING_CHEAT_CODES` in `body.rs`
only if it also wins the game, as that table decides outcomes too.

### Tests

Run the tests with `cargo test`. GitHub runs them on every push and pull request; a green tick in the
repository's **Actions** tab means they all passed.

The tests were pruned on 2026-12-20 to those that catch a fault no other test catches: each of 2,852 small faults
put into the code on purpose was run against every test, and a test stayed only when it was needed to notice one of
them. So a requirement need not have a test of its own, and a test's entry in `TESTS.md` names only the requirements
its own check shows. Before adding a test, ask what fault it would notice that no other test does.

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
teach it to that file first, then to the parser. `tests/fetch/fetch_by_profile.rs` and `tests/fetch/win_streak.rs`
test fetching against a made-up server, `tests/fetch/server.rs`, and `tests/fetch/kinds_of_matches.rs` the choice of
"Any" or "Ranked 1v1" against it, `tests/fetch/cancelled_fetch.rs` "Cancel Fetch", `tests/fetch/arriving.rs` the
recordings shown as they are fetched and `tests/fetch/delayed.rs` the gate; `tests/gui/table_columns.rs` tests the
columns added later and the tabs of the Options window, `tests/gui/table_look.rs` the icons, the pictures, the headers
of the Options window and "Civilisation", `tests/gui/table_dragged.rs` the order and widths of the columns,
`tests/gui/table_browsed.rs` the arrow keys, the clicks with Shift or Ctrl and the search bar, and
`tests/gui/global_tab.rs` the "Global" tab, with the dates it tests written as seconds since 1970;
`tests/synthetic/old_patches.rs` tests recordings of older save versions, for which `Game` has the field `save`;
`tests/report/custom_report.rs` tests the "Custom" report and `tests/report/uncompressed.rs` reports made without
compression, two of whose tests write a file of 50 MB; `tests/events/chat_events.rs` tests the events and the colours
of the chat, `tests/raw/raw_text.rs` tests the raw text and `tests/raw/raw_menu.rs` its item of the menu of a
recording, `tests/filter/filter_by_length.rs` the game length filter and its window, and
`tests/outcome/site_outcome.rs` the site result and "Drop/Disconnect", `tests/menu/recording_menu.rs` the menu of a
recording, `tests/report/chat_report.rs` the "Chat messages" report, `tests/outcome/team_winner.rs` the winner of a
team game, `tests/columns/match_id_column.rs` "Match ID", `tests/folders/local_only.rs` the choices of "Open" and of
where fetched recordings are saved, and `tests/duplicates/one_row.rs` duplicates. The driver of `tests/gui/driver.rs`
allows duplicates, as most tests drop made-up recordings of one date played; `Driver::with` takes other options.
`tests/asking/asked_after.rs` tests what is shown while ageofempires.com has not answered, which recordings "Check for
drops" asks about and a match data fetch by itself; `tests/asking/data_fetch_shown.rs` a match data fetch in the
window; `tests/startup/startup_load.rs` the recordings loaded at startup and the header "Startup", and
`tests/accounts/account_choice.rs` the question of which account to use. These give the window a made-up `Net` with
`Window::on`, whose sender answers as the test says and whose sleep takes no time, and a made-up home folder with
`Window::starting_in`; `tests/asking/replays.rs` saves the made-up recordings they drop. The server of
`tests/fetch/server.rs` serves match lists, a win streak and zipped made-up recordings, and answers 429 as often as
`too_many_left` and `list_too_many` say; no test uses the network. A test that drops a file on a window with the real
`Net` names it otherwise than `AgeIIDE_Replay_<number>`, as the window may ask ageofempires.com about a file with such
a name.

`tests/gui/window_drawn.rs` tests the window itself. `tests/gui/driver.rs` draws `Window::draw` with egui and no
screen, at 1280 by 720: it drops files on the window, clicks a text that is shown, presses keys, and reads back the
texts shown and where they are. Each click lets a tenth of a second pass per frame, so that two clicks are not taken
for a double click. A test never clicks what opens a native file dialog, as nobody would close it, nor what reaches the
network, such as "Fetch" or a player in the detail pane.

Each test's name starts with its number in three digits, such as `test_042_...`. Within a file the tests run in
the order of their names, so three digits keep `test_100` after `test_099`. Test files run in the order of their
names too; a file in a folder of `tests/`, such as `tests/fetch/`, is named in `Cargo.toml` so that it runs in its
place.

`Cargo.toml` builds `miniz_oxide` optimised in test builds too (`profile.dev.package`), so that the tests which
compress 50 MB stay quick.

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

Three things are needed for them to tell the truth about this project:

- Give crapper and mutator `src` alone, as `../crapper/crapper -s src`. Without it they also build and score the old
  copies of the project that lie in `deletion/`.
- mutator tests each change in a copy of the project that it makes under `target/mutation-workers/`, and leaves the
  folder `build/` out of that copy. The copy then does not compile, and every change is reported as "KILLED" though
  no test ran. Give mutator a `--test-command` that copies `build/resources.rs` into the copy's `build/` before it
  runs `cargo test`, and check that a mutant was killed by a failing test, not by `could not compile`.
- Build with at most 6 jobs, as `CARGO_BUILD_JOBS=6`; with more, the build of every test at once can run out of
  memory. A mutation run that names only the test files concerned, with `--test`, takes minutes instead of hours.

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
