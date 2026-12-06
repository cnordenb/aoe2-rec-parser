# aoe2-rec-parser: maintainer's guide

1. [Publish a release](#publish-a-release)
2. [How the code works](#how-the-code-works)
   - [Files and folders](#files-and-folders)
   - [Diagram](#diagram)
   - [How a recording is laid out](#how-a-recording-is-laid-out)
   - [How recordings are fetched](#how-recordings-are-fetched)
   - [Tests](#tests)
   - [Rules for changing the code](#rules-for-changing-the-code)

## Publish a release

You need Git, the Rust toolchain from https://rustup.rs (stable), and the right to push to the repository on GitHub.

1. **Run the tests.** In the project's folder, run `cargo test`. Every line must end in `ok`. If you have real
   recordings in `temp/`, also run `cargo test -- --ignored`.
2. **Raise the version.** In `Cargo.toml`, change `version = "0.1.0"` to the new version, such as `0.2.0`. Run
   `cargo build` once so that `Cargo.lock` follows.
3. **Commit and tag.** Commit the change, then run `git tag v0.2.0` with the same version and `git push --tags`.
4. **Wait for GitHub.** The workflow `.github/workflows/release.yml` runs the tests, builds
   `aoe2-rec-parser.exe` and publishes it under **Releases** with the tag's name. If it fails, open the run in the
   **Actions** tab: the step that failed is marked red and shows its error.

To try the application without publishing, run `cargo build --release`: the program is
`target/release/aoe2-rec-parser.exe`.

## How the code works

The project is one Cargo package with two parts. The library in `src/` reads a recording and knows nothing of the
window; the program in `src/gui/` draws the window and calls the library. Everything the window shows comes from the
library's `Collection`, so the library can be tested without a window.

| File | What it does |
| --- | --- |
| `src/lib.rs` | The data of a recording: `Recording`, `Settings`, `Player`, `ChatMessage`, and how each is shown. |
| `src/parse.rs` | `parse`, which turns the bytes of a recording into a `Recording`, using the files in `src/parse/`. |
| `src/parse/header.rs` | Unpacks the header and reads the date played, the settings and the eight player slots. |
| `src/parse/players.rs` | Reads one player slot, and decides each player's outcome from who resigned. |
| `src/parse/body.rs` | Reads the body, operation by operation: the game length, each player's commands, resignations and chat. |
| `src/parse/chat.rs` | Turns a chat line's JSON into a `ChatMessage`: its sender, its audience and its text or taunt. |
| `src/parse/postgame.rs` | Reads the players' ratings from the postgame block, which is read from its end backwards. |
| `src/parse/reader.rs` | `Reader`, which takes bytes from the front of a slice and fails if it ends too early. |
| `src/names.rs`, `src/names/` | The tables that turn ids into names: maps, civilizations, game types, colours, taunts and settings. |
| `src/format.rs` | `PlayedAt`, `GameLength`, and `shown`, which writes "N/A" for a value that is not known. |
| `src/load.rs` | `load`, `Collection` (the recordings held, at most 50), `Column` (the recording list) and `Progress`. |
| `src/averages.rs` | `averages`, the numbers of the averages panel, and `pickable`, the players the user may pick. |
| `src/export.rs` | The two CSV exports. |
| `src/fetch/` | Fetching by profile ID: `sources.rs`, `zip.rs`, `fetching.rs` and `http.rs`; see [How recordings are fetched](#how-recordings-are-fetched). |
| `src/gui/main.rs` | Starts the window, titled "AoE2 Rec Parser", and keeps its size and position between runs. |
| `src/gui/window.rs` | The window: the menus, Ctrl+O, files dropped onto it, the messages, and where each part is drawn. |
| `src/gui/loader.rs` | Runs a job, parsing files or fetching, on a thread of its own, so that the window keeps answering, and reports progress. |
| `src/gui/list.rs`, `detail.rs`, `panel.rs` | The recording list, the detail pane and the averages panel. |
| `src/gui/dialogs/` | The Options window, `options.rs`, and the "Fetch by profile ID" window, `profile.rs`. |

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
| `tests/` | The tests. `tests/synthetic/` builds made-up recordings for them; `tests/fetch/` holds the tests of fetching. |
| `temp/` | Real recordings for trying the program; Git leaves this folder out. |
| `.github/workflows/release.yml` | Builds the program and publishes it when a tag `v*` is pushed. |

### Diagram

```mermaid
flowchart TD
    main[gui/main.rs] --> window[gui/window.rs]
    window --> parts[gui: list, detail, panel, dialogs]
    window --> loader[gui/loader.rs]
    loader --> fetch[fetch/: fetching, sources, zip, http]
    fetch --> load[load.rs]
    loader --> load
    parts --> lib[lib.rs, averages.rs, export.rs]
    load --> parse[parse.rs]
    parse --> files[parse/: header, players, body, chat, postgame]
    files --> names[names.rs]
```

### How a recording is laid out

The game does not document the format; what follows was found by reading a recording of the current patch. All
numbers are little-endian.

1. **The first 8 bytes:** where the header ends, as a number of bytes from the start of the file, then 4 bytes that
   are not used.
2. **The header:** compressed with raw deflate. Unpacked, it starts with `VER 9.4` and a zero byte, then the number
   `-1.0` as a float, which marks the save versions of the current game. Then come the save version, the build, and
   the date played, in seconds since 1970-01-01 UTC. An older recording has no `-1.0` there and is refused.
   Then the game's settings: the map, the game type, the victory condition, the speed and the rest, each at a fixed
   place that `game` in `src/parse/header.rs` names by its offset. Then eight player slots, used or not; a used slot
   has a player number from 1 to 8. Last comes whether the game was ranked. The rest of the header is not read.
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

### How recordings are fetched

"Fetch by profile ID" uses two sites, both in `src/fetch/sources.rs`:

1. **The match list**, from aoe2companion, which, unlike the game's own site, lists matches with no result:
   `https://data.aoe2companion.com/api/matches?profile_ids=8908806&leaderboard_ids=rm_1v1&page=1&per_page=50`.
   Only `matchId`, `leaderboardId` and each player's `profileId` are read.
2. **Each recording**, from the game's own server, as a zip file that holds one `.aoe2record`:
   `https://api.ageofempires.com/api/GameStats/AgeII/GetMatchReplay/?gameId=1&profileId=8908806&matchId=1`.
   Without `matchId` the server answers 404. Every player uploads their own copy, so when the player's copy is
   missing (404), the other players' copies are tried in turn.

`fetching.rs` puts the two together and saves each recording in `downloads` beside the program, then loads it as if
it had been dropped. It is given the function that downloads, so the tests hand it a made-up server instead of the
network; `http.rs` is the real one. When fetching stops working, open the two addresses above in a browser: if the
list's fields have new names, change them in `sources.rs`; if the download address has moved, change `RECORDING`.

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
teach it to that file first, then to the parser. `tests/fetch/fetch_by_profile.rs` tests fetching against a
made-up server that serves a match list and zipped made-up recordings; no test uses the network.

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
- No folder over 7 files, except `documentation/DEVLOG/`; the main folder may hold 8.
- No two files with the same name, except `SKILL.md`.
- No comments in the code. Explain what needs explaining in this guide instead.
- `REQUIREMENTS.md` defines what the project does, and only the chief developer may change it.
- Record what you change, and why, in the last part of `documentation/DEVLOG/`, under the day's date, and list any
  decision in `DECISIONS.md`.
- Only humans commit. AI agents leave their work for a human to read, test and commit.
