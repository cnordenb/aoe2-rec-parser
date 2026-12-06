# Development log, part 1

Part 1 of the development log. The decisions made in the log are listed in [DECISIONS.md](../DECISIONS.md).

- [2026-12-06](#2026-12-06)

## 2026-12-06

### 00:03:51: the project set up and its requirements drafted

#### What changed

- **Why.** The project is to be a Windows desktop application, written in Rust, that reads Age of Empires II:
  Definitive Edition recordings and shows their match data, player data, chat and averages. The design was settled in
  an interview before any code was written. The interview's answers are listed in `DECISIONS.md`.
- **Placeholders.** `PROJECT_NAME` became aoe2-rec-parser, the name of the repository. `PROJECT_DESCRIPTION`
  became the sentence in `AGENTS.md` and `README.md`. `GITHUB_OWNER` became cnordenb, `REPO_NAME`
  aoe2-rec-parser, `CHIEF_DEVELOPER` Carl Nordenbrink (the holder already named in `LICENSE`), and `AI_MODEL`
  Claude Opus 5.5. `LICENSE` already had the year 2026 and the holder, so it was not changed. The README's template
  note was removed.
- **Requirements drafted.** `documentation/draft_REQUIREMENTS.md` holds 93 numbered requirements drawn from the
  interview, each written to meet Rules 27 to 30. Because only the chief developer may change `REQUIREMENTS.md`
  (Rule 2), the draft sits beside it, to be copied in.
- **Tests.** None yet; there is no code.
- **Checked.** `bash .github/scripts/check-rules.sh` was run. Every line of `TERMINOLOGY.md` and of the draft was
  checked to be within 120 characters.
- **Documents.** `AGENTS.md`, `README.md`, `RULES.md` (Rules 1 and 2), `MAINTAINER.md`, `TESTS.md`, and
  `.github/ISSUE_TEMPLATE/`: the placeholders above. `TERMINOLOGY.md`: the terms recording, recording list, detail
  pane, averages panel, team format, game type, Drop/Disconnect, APM, pooled APM, chosen player and "N/A".
  `DECISIONS.md`: the decisions of the interview. New: `draft_REQUIREMENTS.md`.

#### Not done

- `REQUIREMENTS.md` is still empty. The draft has to be reviewed and copied into it, and the draft moved to the
  deletion folder afterwards.
- These placeholders are left: `STACK`, `TEST_COMMAND` and `LANGUAGE`. The interview settled them as Rust
  (latest stable), egui/eframe and `cargo test`, but they are filled in only when the first code is written. Also left:
  `MAINTENANCE_TASK`, `MAINTENANCE_TASK_ANCHOR`, `MAINTENANCE_STEPS`, `CODE_OVERVIEW`, `USAGE` and
  `SECURITY_CONTACT`.
- No code, no Cargo workspace and no release workflow exist yet. They wait until `REQUIREMENTS.md` has been adopted.
- It was not checked which data a recording of the current patch actually holds. The ranked flag, the ratings, the
  date played and the winner have not been confirmed.

#### Questions

1. **Win rate with no chosen player.** Requirement 87 of the draft shows a win rate only for chosen players. With no
   chosen player there is no win rate to show. Proposal: the averages panel shows "N/A" for the win rate in that case.
2. **Data the recording may not hold.** It is not known whether a recording of the current patch stores the ranked
   flag, the players' ratings and a date played. Proposal: the parser is researched against `temp/sample.aoe2record`
   first. Any field that is not stored is shown as "N/A" (Requirement 76), and is reported here before the GUI is built.
3. **Requirement 15 of the draft.** "The application will respond to the user while recordings are being loaded" may
   be read as a non-functional requirement, which Rule 30 forbids. Proposal: drop it from the requirements and keep
   background parsing as a decision only.
4. **Requirement 59 and the game type.** For a ranked game, only the map, the game type, the team format and whether
   it was ranked are shown. Proposal: the date played, the length, the players and the chat are still shown for ranked
   games, since only the settings were meant to be hidden.

### 02:11:02: game length read from every sample recording

#### What changed

- **Why.** The parser stopped with "unknown operation 6" on `temp/sample2.aoe2record` and `temp/sample3.aoe2record`;
  only `temp/sample.aoe2record` was read. The work is done when the game length is read from every sample.
- **Earlier work, not logged before.** The code in `src/` and `tests/`, `Cargo.toml`, `Cargo.lock` and
  `.github/workflows/release.yml` were written in an earlier session that was stopped before it wrote a log section.
  They hold the parser of the date played and the game length, the loading of files, the window, and Tests 1 and 4 to
  10 as numbered now. `deletion/` holds `file_loading.rs` and `recording_parse.rs` from that session.
- **The postgame block.** In samples 2 and 3 the body ends in an operation of kind 6, the last 78 bytes of the file,
  which end with the bytes `ce a4 59 b1`. `operation()` in `src/body.rs` now takes the rest of the body there, with
  the new `Reader::take_rest()` in `src/reader.rs`. The block's second number, 3899890 and 4166106, equals the game
  length summed from the syncs, 01:04:59 and 01:09:26, which confirms both.
- **The comment test.** Test 12 (the code has no comments) found its own search text `/*` in `tests/rules.rs` and
  failed. The text is now built from two parts, so the test no longer finds itself.
- **Long lines.** A `git fetch` line in `.github/workflows/checks.yml` and in `release.yml` was over 120 characters
  (Rule 12); each is now split in two.
- **Tests.** 12, up from 9. Test 11 is new: a recording that ends in a postgame block gives its length. Tests 2 and 3
  are new: samples 2 and 3 give their date played and length, as Test 1 does for the first sample. The tests that
  were 2 to 9 are now 4 to 10 and 12.
- **Checked.** All 12 tests passed with `cargo test -- --include-ignored`. Test 11 was run before the change in
  `src/body.rs` and failed on the unknown operation 6. `bash .github/scripts/check-rules.sh` passed, with only the
  placeholder `SECURITY_CONTACT` left as todo. dryer found no duplication in `src/`. crapper found no function at
  CRAP 10 or above; the highest is `operation()` at 9.1. mutator, on the parser's six files in `src/`, killed all
  55 mutants; none survived and none were uncovered. The window in `src/gui/` was left out of mutator's run.
- **Documents.** `TESTS.md`: Tests 2, 3 and 11, the new numbers of the others, and Test 1's purpose and lines.
  `MAINTAINER.md`: the postgame block among the operations of the body. `DECISIONS.md`.

#### Not done

- The dates played of samples 2 and 3 were not compared with the game itself; the tests hold what the parser reads.
- Why sample 1 has no postgame block is not known.
- The window was not tried by hand; only the tests ran.

### 02:41:39: every requirement built, the parser reading players, settings and chat

#### What changed

- **Why.** The work was to go on until every requirement in `REQUIREMENTS.md` passes. Only the date played and the
  game length were read before.
- **How the format was learned.** The parser of the open-source project aoc-mgz (`mgz/fast/header.py`, `mgz/fast/`)
  was read for the layout, and every field was checked against the three samples with a throwaway script. Save
  version 68.9, which all three samples have, ends each player slot with one more empty string than aoc-mgz knows of.
- **Header.** `src/parse/header.rs` reads the settings, the eight player slots and the ranked flag. Fixed stretches
  are read as one block each, and fields are taken from them by offset with `word`, `signed` and `float` in
  `src/parse/reader.rs`. `src/parse/players.rs` reads a slot.
- **Body.** `src/parse/body.rs` now also counts each player's commands, notes resignations (action 11), keeps the chat
  lines with their in-game time, and keeps the postgame block. For kind 4 the first number is skipped, as aoc-mgz
  does, instead of requiring -1. `src/parse/postgame.rs` reads the ratings from the postgame block backwards.
  `src/parse/chat.rs` reads the chat's JSON with `serde_json`.
- **Names.** `src/names.rs` and `src/names/` turn ids into names. The civilizations come from the table of AI
  constants that each header holds (`EXTERN$cBritons` and so on, Britons 1 to Danes 62); the constant `Indians` is
  shown by its current name, Hindustanis. Maps, game types, victory conditions, starting resources and ages, reveal
  map, difficulties, map sizes and colours come from `constants.json` and `datasets/100.json` of
  SiegeEngineers/aoc-reference-data. The taunts come from one page, steamah.com, "all taunt lists", of 2019.
- **The data.** `src/lib.rs` holds `Recording`, `Settings`, `Player`, `ChatMessage`, `Audience` and `Outcome`. A value
  that cannot be read is `None` and is shown as "N/A" by `shown` in `src/format.rs`.
- **Averages, list and exports.** `src/averages.rs` computes the averages panel. `src/load.rs` now holds the limit of
  50, replace or add, `Column` for the recording list and its sorting, Clear, Remove and `Progress`.
  `src/export.rs` writes the two CSV files.
- **Window.** `src/gui/` was rebuilt: the File menu with Open, Export recordings, Export players, Clear and Exit, the
  Options window, the recording list with sortable headings and a Remove button per row, the detail pane at the right,
  the averages panel above the list, loading on a thread of its own with "Parsing n/m", and files dropped while
  loading waiting their turn. The options and the window's size and position are kept with eframe's `persistence`.
- **Dependencies.** `serde` and `serde_json` were added; eframe's `persistence` feature was turned on.
- **Formatting.** The code was laid out with `cargo fmt -- --config max_width=120,use_small_heuristics=Max`, without a
  configuration file, since the main folder has room for only one more file (Rule 14).
- **Tests.** 80, up from 12, renumbered in the order they run. New: Tests 1 to 12 (averages), 13 to 16 (exports),
  17 to 36 (match details), 37 to 54 (players and chat), 66 to 78 (loading, the list and the title) and 79 (no
  function over 60 lines, Rule 11). A test that a game without a resignation has no winner was written and removed,
  as Test 75 (Drop/Disconnect) already checks that (Rule 5).
- **Checked.** All 80 tests passed with `cargo test -- --include-ignored`. The three samples were printed in full and
  match what the bytes hold: maps Arena, MegaRandom and Arabia; ratings 725 and 750, 1430 and 1368; sample 2 won by
  the player who did not resign; two taunts in sample 3. Most new tests were written in the same step as their code
  and were not seen failing first. Test 79 was seen failing with its limit lowered to 20, then put back. clippy
  reported nothing; `check-rules.sh` passed; dryer found no duplication; crapper puts every function of the library
  under CRAP 10. mutator, on the 13 files of the library, killed all 132 mutants; none survived and none were
  uncovered. The program was started and ran for 6 seconds without failing.
- **Documents.** `TESTS.md`: all 80 tests. `MAINTAINER.md`: the table of code files, the diagram, the layout of the
  header and the body, and formatting. `TERMINOLOGY.md`: header, player slot, body, operation, sync, command,
  resignation, recorded winner, postgame block, taunt and held. `README.md`: aoc-mgz and aoc-reference-data in the
  Acknowledgements. `DECISIONS.md`.

#### Not done

- The window was not looked at; no test reaches `src/gui/`, so crapper gives its functions no coverage and scores
  `list::show` and `Window::file_menu` at 42. Requirements 1, 3 to 5, 15, 17 to 21, 23, 36 and 91 are met in the
  window's code only, and need human verification.
- Map ids outside 9 to 216 are shown as "N/A": aoc-reference-data lists other ranges, but they follow no one rule.
- The taunt list rests on one source, not checked against the game.
- Chat to a team and to one player, AI players and unranked settings were tested only with made-up recordings; the
  samples hold none of them.
- Whether a rating in the postgame block is from before or after the game is not known.
- The licences of aoc-mgz and aoc-reference-data were not checked. No code was copied from them; the tables of names
  in `src/names/` were.

#### Questions

1. **Drop/Disconnect values.** Requirement 32 says true and false; the list and the export show "Yes" and "No", as the
   other yes-or-no values do. Proposal: keep "Yes" and "No".
2. **Recorded winner.** A recording is taken to have a recorded winner when at least one player resigned and exactly
   one team has no resigned player; that team won, the others lost. Proposal: keep this reading of Requirement 32.
3. **Game type names.** "RM", "DM" and "EW" are shown short, as Requirement 42 writes them; the other game types,
   such as "Regicide", by their full names. Proposal: keep this.
4. **Which chat is shown.** Notices that the game writes, such as "advanced to the Feudal Age", are left out, as are
   lines at in-game time 0 and lines with an empty `messageAGP`, which in sample 3 came from players not in the game.
   Proposal: keep this reading of Requirements 70 and 75.
5. **To whom chat was sent.** With `destinationMap`, bit n + 1 is read as player n: all other players reached is "All",
   one is "To" that player, else "Team". Without it, channel 1 is "All", and so is channel 0 in a game of two; else
   "Team". Proposal: a recording with team chat and a private message is needed to confirm this.
6. **Treaty of 0.** A treaty length of 0 is shown as "None". Proposal: keep this.
7. **Question 4 of 00:03:51.** It was carried out as proposed: a ranked game hides only the settings of Requirements
   46 to 58.
8. **One package, not a workspace.** `DECISIONS.md` lists a Cargo workspace of two crates. The code, since before this
   section, is one package with a library and a program; the library uses no GUI code, but its package lists eframe.
   Proposal: either split the package into a workspace, or record one package as the decision.

### 11:37:26: a way found to fetch a profile ID's latest 50 matches, and its requirements drafted

#### What changed

- **Why.** A new feature was asked for: the user enters a profile ID, and the application fetches the recordings of
  that player's latest 50 matches, matches with no result (disconnects) included. The official site's list leaves
  those matches out, so a source that keeps them had to be found first.
- **Sources tried.** Three lists of matches were read for profile ID 8908806 on 2026-12-06:
  - The game's own API, `aoe-api.worldsedgelink.com/community/leaderboard/getRecentMatchHistory`, returned 50 matches,
    but only those with a result: of the latest twelve 1v1 matches it held three, and match 525737328 was not among
    them. It also mixes every kind of match and goes back to 2024. Not usable for disconnects.
  - aoe2insights.com answered 403 to an automated request. Scraping its pages was not tried further.
  - aoe2companion's API, `data.aoe2companion.com/api/matches?profile_ids=<id>&page=1&per_page=50`, returned the latest
    50 matches newest first, 46 of them with no result (`won` empty for every player), one not yet finished. It is a
    JSON list that needs no key. `per_page=50` gives all 50 in one request; the default is 20 a page.
- **Download.** `https://aoe.ms/replay/?gameId=<match>&profileId=<player>` redirects to
  `api.ageofempires.com/api/GameStats/AgeII/GetMatchReplay/?gameId=<match>&profileId=<player>&matchId=<match>`, which
  returns a zip file holding one recording, `AgeIIDE_Replay_<match>.aoe2record`. Without `matchId` every request gave
  404. Each player of a match uploads their own copy, so a match can be tried once for each player.
- **Hit rate.** For the 50 matches of profile ID 8908806: 18 recordings were the player's own, 25 were only to be had
  from the other player, and 7 had none at all (404 for both players). So 43 of 50 could be fetched. aoe2companion's
  `replay` field was false for matches whose recording downloaded, so it cannot be used to skip a request.
- **Parsed.** Five downloaded recordings were loaded with the project's own `load`, from a throw-away program outside
  the project: one with a winner, three disconnects, one not finished, three of them the other player's copy. All
  five loaded; the four without a result have no recorded winner, so Drop/Disconnect is "Yes". The other player's
  copy also holds profile ID 8908806, so the averages panel still recognises the player.
- **Requirements drafted.** `documentation/draft_REQUIREMENTS.md` holds Requirements 94 to 104, to be copied into
  `REQUIREMENTS.md` (Rule 2). They assume the proposals of the questions below.
- **Tests.** 80, unchanged. No code was changed: the feature is not built, since it has no requirements yet (Rule 1),
  and tests may be written only for requirements (Rule 25).
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `TERMINOLOGY.md`: profile ID, match, match list and fetch. `draft_REQUIREMENTS.md`, new.
  `DECISIONS.md`.

#### Not done

- The feature is not built. Building it needs Requirements 94 to 104, or others, in `REQUIREMENTS.md`, and the answers
  to the questions below.
- aoe2companion's terms of use and the limits on its request rate were not found or checked. Neither API is
  documented by its owner; either may change without notice.
- Only one profile ID was tried. Whether 7 in 50 missing recordings is usual is not known.
- Why 7 recordings could not be downloaded is not known; the server said only "Match not found."
- aoe2insights' own source of disconnected matches was not found; aoe2companion was enough.

#### Questions

1. **A third-party source.** The game's own API leaves out matches with no result; aoe2companion keeps them, but it is
   run by a third party, is not documented and may change or go away. Proposal: read the match list from aoe2companion,
   from one file of the code, so that the source can be changed in one place; download the recordings from the game's
   own server.
2. **Which matches.** aoe2companion lists every match, ranked and unranked, of every kind (1v1, team games, lobbies).
   The 50 matches of profile ID 8908806 were all ranked 1v1. Proposal: fetch every match, of any kind, as Requirement
   96 drafts it; or, if only ranked matches are wanted, a requirement that says so.
3. **50 matches or 50 recordings.** With 7 of 50 not to be had, the user may get fewer than 50 recordings. Proposal:
   take the latest 50 matches and name the ones that could not be fetched (Requirements 96 and 99), rather than reach
   further back until 50 recordings are held.
4. **New dependencies.** Fetching needs an HTTPS client and a JSON reader; `serde_json` is already used. Proposal:
   `ureq`, a small blocking client with rustls, run on the loading thread as parsing is, and the zip file read with
   `miniz_oxide`, which the project already uses, rather than add a zip crate.
5. **Recordings downloaded.** The recordings hold other players' names and profile IDs. Proposal: keep them in memory
   only and save nothing to disk, so nothing is left behind and `temp/` is not touched.
6. **Load on the servers.** One fetch makes 1 request for the list and 50 to 100 for the recordings. Proposal: one
   request at a time, with the application's name and version as its User-Agent.

### 11:42:35: the questions on fetching answered, and the draft brought in line

#### What changed

- **Answers.** Of the questions of
  [11:37:26](#113726-a-way-found-to-fetch-a-profile-ids-latest-50-matches-and-its-requirements-drafted):
  - the match list may come from aoe2companion, as long as the recordings come from the game's own server (1);
  - only ranked 1v1 Random Map matches are fetched, not Empire Wars nor Death Match (2);
  - the latest 50 matches are taken, and those that cannot be fetched are named (3);
  - `ureq` may be added, and the zip file read with `miniz_oxide` (4);
  - recordings fetched are public, and are saved in a folder `downloads` beside the application's program file (5);
  - one request at a time, with the application's name and version as its User-Agent (6).
- **Ranked 1v1 filter.** `leaderboard_ids=rm_1v1` added to aoe2companion's request returned 50 matches, all of them
  `rm_1v1`. Empire Wars and Death Match have leaderboards of their own, `ew_1v1` and `dm_1v1`, and are left out.
- **Draft.** In `draft_REQUIREMENTS.md`, Requirement 96 now says "ranked 1v1 Random Map", and Requirement 105, on
  the folder `downloads`, was added.
- **Tests.** 80, unchanged; no code was changed. The feature is not to be built until its requirements are reviewed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- The feature is not built.
- The filter was tried on one profile ID that played only ranked 1v1 in the time listed, so it was not seen leaving
  other kinds of match out.
- When the application runs with `cargo run`, its program file is in `target/`, so `downloads` will be made there.

### 11:58:34: recordings fetched by profile ID

#### What changed

- **Why.** Requirements 94 to 105, fetching the latest 50 ranked 1v1 Random Map matches of a profile ID, were added to
  `REQUIREMENTS.md`, and the feature was built as the answers of 11:42:35 settled it.
- **Library.** A new folder `src/fetch/`, declared from an inline module in `src/lib.rs`, so that no `mod.rs` is needed
  (Rules 14 and 15): `sources.rs` holds the two addresses and reads the match list, keeping only `rm_1v1` matches, at
  most `MAX_HELD`, the profile ID's player first; `zip.rs` takes the one recording out of a downloaded zip file with
  `miniz_oxide`; `fetching.rs` has `fetch`, which reads the list, downloads each match's recording, trying each player
  in turn while the server answers 404, saves it in the folder given, and loads it with `load_held`; `http.rs` has
  `getter`, the real download with `ureq`, one request at a time, with `aoe2-rec-parser/0.1.0` as its User-Agent.
  `fetch` is given the download as a function, so the tests can give it a made-up server.
- **Progress.** `Progress` has a `Stage`, `Parsing` or `Fetching`, which starts its text. `LoadError::new` was added.
- **Window.** "Fetch by profile ID" was added to the File menu. Its window, `src/gui/dialogs/profile.rs`, has a
  "Profile ID:" field and a "Fetch" button, enabled only when the field holds a number and nothing is loading. The
  folder `downloads` is found beside the program with `current_exe`. `src/gui/loader.rs` now runs a job, parsing
  files or fetching, so that both share one thread, one progress line and the replace or add setting (Requirement
  100). A failed match list is shown where the export's failures are shown. `options.rs` moved to `src/gui/dialogs/`,
  as `src/gui/` already held 7 files.
- **Dependencies.** `ureq` 3.6.0 was added.
- **Tests.** 90, up from 80. New: Tests 79 to 88 in `tests/fetch/fetch_by_profile.rs`, run as the test target
  `recordings_fetched`, so that it runs after `recordings` and before `rules`, and the numbers follow the order the
  tests run. Tests 79 and 80, in `tests/rules.rs`, became 89 and 90. Test 71 now names the stage of its progress.
- **Checked.** All 90 tests passed with `cargo test -- --include-ignored`. Before `fetch` was written, Tests 79 to 84
  and 86 to 88 were run against a stand-in that fetched nothing, and failed. Test 85 passed at once, as `Stage` was
  written before it; with the label "Fetching" changed, it failed alone. Taking out the leaderboard filter failed Test
  81 alone, and taking out the limit of 50 Test 80 alone; each was undone. Against the real servers, `fetch` for
  profile ID 8908806 loaded 43 of 50 recordings, 42 of them with no recorded winner, and named the same 7 matches
  as missing that were found at 11:37:26. crapper puts every function of `src/fetch/` under CRAP 10; dryer found no
  duplication once `list_url` and `recording_url` were made one line each; mutator, on `src/fetch/` and
  `src/load.rs`, killed all 20 mutants, none uncovered. clippy reported nothing; `check-rules.sh` passed. The program
  was started and ran for 6 seconds without failing.
- **Documents.** `TESTS.md`: Tests 79 to 88, and 89 and 90 renumbered. `MAINTAINER.md`: the table of code files, the
  diagram, the files and folders, a section "How recordings are fetched", and the tests of fetching.
  `TERMINOLOGY.md`: downloads. `README.md`: aoe2companion in the Acknowledgements. `DECISIONS.md`.

#### Not done

- The window was not looked at, and nothing was fetched through it. Requirements 94, 95, 100, 102 and the place of
  `downloads` beside the program (105) are met in the window's code only, and need human verification.
- crapper scores `http::get` and `http::failure` at 6, with no coverage: no test uses the network (Rule 25). The
  window's functions have no coverage either, as before.
- A recording already in `downloads` is downloaded again and written over.
- The leaderboard filter was seen leaving out other kinds of match only with the made-up server.
- A zip file whose recording is stored without compression is refused; the server was only seen sending deflate.

#### Questions

1. **Wrong input.** "Fetch" stays disabled until the field holds a whole number, with no message saying why.
   Proposal: keep it so.
2. **Downloading again.** Each fetch downloads every recording again, even one already in `downloads`. Proposal: load
   the recording from `downloads` when it is there, which saves up to 100 requests a fetch.
3. **Message for a missing recording.** Requirement 99 is met as "Could not load match 525737328: no player's
   recording of it could be fetched", among the other load errors. Proposal: keep it so.

### 12:16:23: a footer bar asked for, and its requirements drafted

#### What changed

- **Why.** A footer bar was asked for that says how many matches are in the recording list. No requirement covers it,
  so, as decided at 11:37:26, it is drafted and not yet built.
- **Requirements drafted.** `documentation/draft_REQUIREMENTS.md` holds Requirements 106 to 108, to be copied into
  `REQUIREMENTS.md` (Rule 2). They assume the proposals of the questions below.
- **Tests.** 90, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`, new.

#### Not done

- The footer bar is not built. It needs Requirements 106 to 108, or others, in `REQUIREMENTS.md`.

#### Questions

1. **"Matches" or "recordings".** In `TERMINOLOGY.md` a match is a game played online; a recording opened from disk
   may be of a game against AI players, which is not a match. Proposal: "n matches", as asked, for every row of the
   recording list.
2. **One row.** Proposal: "1 match", not "1 matches" (Requirement 108).
3. **What is counted.** The recording list holds every recording held, so its rows and the recordings held are the
   same number. Proposal: count the rows, as Requirement 107 drafts it.
4. **Anything else in the bar.** The progress ("Parsing n/m", "Fetching n/m") is now shown above the list.
   Proposal: leave it there, and have the footer bar show only the count.

### 12:19:34: a footer bar that counts the matches

#### What changed

- **Answers.** Of the questions of [12:16:23](#121623-a-footer-bar-asked-for-and-its-requirements-drafted):
  Requirements 106 to 108 were added to `REQUIREMENTS.md` as drafted, so every row is counted as a match (1), one row
  is "1 match" (2), and the rows of the recording list are counted (3). Question 4 was not answered; its proposal was
  carried out, and the progress stays above the list.
- **Footer bar.** `Collection::footer` in `src/load.rs` gives the text, "n matches" or "1 match". `src/gui/window.rs`
  draws it in a bottom panel, `footer bar`, added before the detail pane, so that it spans the whole window.
- **Draft.** `documentation/draft_REQUIREMENTS.md`, now copied into `REQUIREMENTS.md`, was moved to `deletion/`.
- **Tests.** 92, up from 90. New: Tests 79 and 80 in `tests/recordings.rs`. Tests 79 to 90 became 81 to 92.
- **Checked.** Tests 79 and 80 were run against a `footer` that gave an empty text, and both failed; then they
  passed. All 92 tests passed with `cargo test -- --include-ignored`, in the order of their numbers. crapper scores
  `footer` 3; dryer found no duplication; mutator, on `src/load.rs`, killed all 8 mutants. clippy reported nothing;
  `check-rules.sh` passed. The program was started and ran for 6 seconds without failing.
- **Documents.** `TESTS.md`: Tests 79 and 80, and 81 to 92 renumbered. `MAINTAINER.md`: the lines on `src/load.rs` and
  `src/gui/window.rs`. `TERMINOLOGY.md`: footer bar. `DECISIONS.md`.

#### Not done

- The footer bar was not looked at; Requirement 106 is met in the window's code only, and needs human verification.

### 12:28:59: requirements drafted for ticked recordings, where to open from, and the selected player

#### What changed

- **Why.** Three features were asked for: a checkbox column with a "Remove selected" button; a choice of "Local",
  "Previous downloads" and "Explore..." before "Open" shows the file dialog; and the name, profile ID and Steam ID
  of a selected player, with "N/A" for a Steam ID that is not available. No requirement covers them, so, as decided
  at 11:37:26, they are drafted and not yet built.
- **Steam ID.** A recording holds no Steam ID: five recordings were searched, in the header and the whole file, for
  the player's Steam ID as a number of 8 bytes and as text, and it was not found. aoe2companion's
  `https://data.aoe2companion.com/api/profiles/<profile ID>` gives `steamId`, with `platform` "steam"; a player on
  another platform has none. So a Steam ID can be shown only by asking aoe2companion, over the network.
- **Savegame folder.** On the machine where the request was made, `Games\Age of Empires 2 DE\` under the user's
  folder holds five folders with a `savegame` folder: `0`, `2535414171129373`, and three Steam IDs, holding 49, 32
  and 6 recordings. So more than one savegame folder can be found.
- **Requirements drafted.** `documentation/draft_REQUIREMENTS.md` holds Requirements 109 to 128, to be copied into
  `REQUIREMENTS.md` (Rule 2). They assume the proposals of the questions below.
- **Tests.** 92, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`, new.

#### Not done

- None of the three features is built.
- No new terms were added to `TERMINOLOGY.md`; "ticked", "savegame folder" and "selected player" wait for the answers.

#### Questions

1. **"Selected" is taken.** Requirement 36 already calls clicking a row "selecting" it, which shows it in the detail
   pane. "Remove selected" would remove the ticked rows instead. Proposal: call them ticked recordings in the
   requirements and the code, and keep the button's label "Remove selected"; or label it "Remove ticked".
2. **The checkbox column.** Proposal: no heading, not sortable, and no "tick all" box; the "Remove" button of each row
   (Requirement 35) stays; "Remove selected" is disabled while nothing is ticked (Requirement 114). Should a heading
   checkbox tick or untick every row?
3. **"Open" and Ctrl+O.** Requirement 3 says "Open" shows the file dialog, and Requirement 5 that Ctrl+O shows the
   same dialog. With the choice in between, Requirement 3 needs new words. Proposal: Requirement 3 becomes "The
   application will have an "Open" item.", and Ctrl+O shows the same choice as "Open" (Requirement 5 then reads as
   it is, with "choice" in place of "file dialog").
4. **Which savegame folder.** More than one is found here. Proposal: the one holding the newest recording. Or the
   Steam ID of the profile ID entered in "Fetch by profile ID"? Or ask the user to choose when there are several?
5. **No downloads yet.** Before the first fetch, `downloads` does not exist. Proposal: "Previous downloads" then
   shows the message "downloads folder cannot be found" with "Explore..." and "Cancel", as "Local" does.
6. **What the selected player is.** The player table already shows each player's name and profile ID (Requirements
   63 and 66). Proposal: clicking a player in the table selects them, and the name, profile ID and Steam ID are shown
   under the player table. Or is it the chosen player of the averages panel?
7. **Where the Steam ID comes from.** Proposal: ask aoe2companion's profile address when a player is selected, one
   request each, kept in memory for the rest of the run; "N/A" for a player on another platform, an AI player, or when
   the request fails. Is a network request on a click acceptable, and should "N/A" say why?

### 12:38:15: ticked recordings, a choice of where to open from, and the selected player

#### What changed

- **Answers.** Requirements 109 to 128 were added to `REQUIREMENTS.md` as drafted at
  [12:28:59](#122859-requirements-drafted-for-ticked-recordings-where-to-open-from-and-the-selected-player). Its
  questions were not answered, so their proposals were carried out: ticked recordings, with the button's label
  "Remove selected" (1); the checkbox column has no heading, no sorting and no "tick all", and each row keeps its
  "Remove" (2); Ctrl+O shows the same choice as "Open" (3); the savegame folder holding the newest recording is used
  (4); a click on a player looks up the Steam ID from aoe2companion, kept for the rest of the run (6, 7). Question 5
  was carried out otherwise: "Previous downloads" makes the folder `downloads` when it is missing, and shows the file
  dialog in it, empty, which meets Requirement 122 without a message that no requirement asks for.
- **Ticked recordings.** `Held` has `ticked`; `Collection` has `toggle`, `remove_ticked` and `any_ticked`.
  `src/gui/list.rs` draws a checkbox at the left of each row and "Remove selected" above the list, disabled while
  nothing is ticked. Ticking a row leaves the detail pane as it was.
- **Where to open from.** "Open" and Ctrl+O now show a window "Open" with "Local", "Previous downloads" and
  "Explore...", in `src/gui/dialogs/open.rs`. `savegame_folder` in `src/load.rs` takes the user's folder, from
  `USERPROFILE`, and returns the `savegame` folder under `Games\Age of Empires 2 DE\` whose newest file is newest.
  When none is found, a window "Local" says "savegame folder cannot be found", with "Explore..." and "Cancel".
  `downloads()` moved to `src/gui/loader.rs`, as both fetching and "Previous downloads" use it.
- **Selected player.** A player's name in the detail pane's player table can be clicked; a part "Selected player"
  under the table then shows `Player::card`: name, profile ID and Steam ID. `steam_id` in `src/fetch/steam.rs` asks
  aoe2companion's profile address, added to `sources.rs`, and gives `SteamId::Found`, or `Missing` ("N/A") when the
  request fails or the profile has no `steamId`. `src/gui/steam_ids.rs` asks on a thread of its own, showing
  "looking up..." meanwhile, and keeps each answer; an AI player is not looked up. Selecting another recording clears
  the selected player.
- **Test names.** Every test's name now starts with its number in three digits, `test_001_` to `test_101_`, because
  tests within a file run in the order of their names, and `test_100` would otherwise run before `test_091`.
- **Tests.** 101, up from 92. New: Tests 55 to 58 (selected player) in `tests/players_and_chat.rs`, and Tests 85 to 89
  (ticked recordings and the savegame folder) in `tests/recordings.rs`. Tests 55 to 80 became 59 to 84, and 81 to 92
  became 90 to 101. A test that no savegame folder is found was written and removed: it passed against a stand-in that
  did nothing, so it proved nothing.
- **Checked.** Before the code, all 9 new tests were run against stand-ins and failed; the test of unticking first
  passed against a `toggle` that did nothing, and was changed to tick two rows and untick one. All 101 tests passed
  with `cargo test -- --include-ignored`, in the order of their numbers. The renumbering, the renaming and `TESTS.md`
  were made by a script outside the project, which reads the order in which `cargo test -- --list` runs the files;
  the entries of unchanged test files kept their lines. crapper scores every new function of the library under 5;
  dryer found no duplication; mutator, on `src/load.rs`, `src/lib.rs`, `src/fetch/steam.rs` and
  `src/fetch/sources.rs`, killed all 25 mutants, none uncovered. clippy reported nothing; `check-rules.sh` passed.
  The program was started and ran for 6 seconds without failing.
- **Documents.** `TESTS.md`: Tests 55 to 58 and 85 to 89, and the rest renumbered. `MAINTAINER.md`: the table of code
  files, the diagram, the Steam ID's address, and the names of tests. `TERMINOLOGY.md`: Steam ID, selected player,
  ticked and savegame folder. `DECISIONS.md`. The draft of Requirements 109 to 128 was moved to `deletion/` as
  `draft_REQUIREMENTS_109_128.md`, since `deletion/` held a file `draft_REQUIREMENTS.md` already.
- **Files.** `src/gui/steam.rs` was named `src/gui/steam_ids.rs`, as `src/fetch/steam.rs` has the same name (Rule 15).

#### Not done

- The window was not looked at. Requirements 109, 112, 115, 116, 118 to 124 are met in the window's code only, and
  need human verification.
- crapper scores `choices` in `src/gui/dialogs/open.rs` at 12, with no coverage, as no test reaches the window; the
  three-way choice was left as it is.
- No real Steam ID was looked up through the window.

#### Questions

1. **The renumbering script.** Renumbering tests by hand after every new test is slow and easy to get wrong. A short
   Python script did it here, from outside the project. Proposal: keep it in `.github/scripts/`, beside
   `check-rules.sh`, and name it in `MAINTAINER.md`.
2. **Question 5 of 12:28:59.** "Previous downloads" makes `downloads` when it is missing, rather than show a message.
   Proposal: keep it so.

### 12:55:31: requirements drafted for how many to fetch, and for the current win streak

#### What changed

- **Why.** Two additions to fetching were asked for: the number of matches to fetch, 50 at first and at most 100,
  set by typing, by "+" and "-" buttons, or by a slider, all three shown; and "Current win streak", which fetches
  every ranked 1v1 match, disconnects included, from the oldest to the newest win of the current win streak that
  ageofempires.com shows. No requirement covers them, so, as decided at 11:37:26, they are drafted and not yet built.
- **The win streak's source.** The stats page of ageofempires.com was read for the addresses it calls. Both are POST
  requests with a JSON body naming `profileId` and `matchType` 3 (ranked 1v1):
  - `https://api.ageofempires.com/api/GameStats/AgeII/GetFullStats` gives `mpStatList.currentWinStreak`. For profile
    ID 8908806 it gave 8, as the page shows.
  - `https://api.ageofempires.com/api/GameStats/AgeII/GetMatchList` gives the matches with a result, newest first,
    each with `matchId`, `dateTime` in UTC and `winLoss`. For profile ID 8908806 the first 8 were wins and the 9th a
    loss. They are not in strict order of time: of the wins, the oldest, 2026-10-18 06:59:46, was 6th.
  So the streak's wins are the first `currentWinStreak` wins of the list, and their earliest and latest start times
  bound the matches to fetch.
- **Size.** aoe2companion lists 96 ranked 1v1 Random Map matches of profile ID 8908806 that started from 2026-10-18
  06:59:46 to 2026-12-05 17:26:47, 88 of them with no result. That is more than the 50 recordings held at most
  (Requirement 6).
- **Requirements drafted.** `documentation/draft_REQUIREMENTS.md` holds Requirements 129 to 140, and new words for
  Requirements 6, 7, 8 and 96, to be copied into `REQUIREMENTS.md` (Rule 2). They assume the proposals below.
- **Tests.** 101, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`, new.

#### Not done

- Neither addition is built.
- The win streak was read for one profile ID only. What `GetMatchList` gives when the streak is longer than its
  first page was not tried.
- Neither address of ageofempires.com is documented by its owner; either may change without notice.

#### Questions

1. **The limit of 50.** Fetching 100, or a streak of 96 matches, cannot be held under Requirement 6. Proposal: raise
   the limit to 100 in Requirements 6 to 8. A streak of more than 100 matches would then load its latest 100 and name
   the rest as skipped (Requirement 8). Or should a streak have no limit?
2. **The order of a streak.** Proposal: a streak fetches newest first, so that with a limit, the newest are held.
3. **The range.** Proposal: 1 to 100, and a number typed outside it is set to the nearest end.
4. **Kept between runs.** Proposal: the number starts at 50 at every run (Requirement 130); or should it be kept, as
   the options are (Requirement 19)?
5. **Which matches count.** `matchType` 3 of ageofempires.com is ranked 1v1, as in the address given; the matches
   fetched are aoe2companion's `rm_1v1`. Proposal: treat the two as the same, ranked 1v1 Random Map.
6. **No streak.** When the latest ranked 1v1 game was a loss, the streak is 0. Proposal: the message "Profile ID n
   has no current win streak." (Requirement 140).
7. **Both edges included.** Proposal: the oldest and the newest win of the streak are fetched too, and a match that
   started after the newest win, such as a disconnect after it, is not.

### 13:01:45: the questions on how many to fetch answered, and the draft brought in line

#### What changed

- **Answers.** Of the questions of
  [12:55:31](#125531-requirements-drafted-for-how-many-to-fetch-and-for-the-current-win-streak):
  - the limit of recordings held is raised to 100; a fetch by "Current win streak" has no limit (1);
  - the order of a streak no longer matters, as it has no limit (2);
  - a number typed outside 1 to 100 is set to the nearest end (3);
  - the number of matches to fetch is kept between runs (4);
  - ageofempires.com's ranked 1v1 and aoe2companion's `rm_1v1` are treated as the same (5);
  - a recorded loss cannot occur within a win streak; if one does, something is wrong (6);
  - both the oldest and the newest win are fetched, and a match started after the newest win is not (7).
- **Draft.** In `draft_REQUIREMENTS.md`, Requirements 6 to 8 now say 100; Requirement 130 says 50 when no number has
  been saved, and Requirement 131 keeps it between runs; Requirements 134 and 135 set a typed number to the nearest
  end; Requirement 143 lifts the limit for "Current win streak"; Requirement 145 names a match that the player lost
  within the streak. The draft now holds Requirements 129 to 145.
- **Tests.** 101, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Neither addition is built; the draft waits to be copied into `REQUIREMENTS.md`.

#### Questions

1. **No streak at all.** Answer 6 covers a loss within a streak, not a profile ID whose latest ranked 1v1 game was a
   loss, so that its streak is 0. Proposal: the message "Profile ID n has no current win streak." (Requirement 144).
2. **What follows a loss within the streak.** Proposal: nothing is fetched, and the message names the match lost, as
   "Match n was lost within the current win streak; nothing was fetched." Or fetch anyway, and warn?
3. **Where the loss is seen.** Proposal: a match of the span where aoe2companion lists the profile ID's player with
   `won` false. A match with no result is a disconnect and is fetched.
4. **Adding beyond the limit.** With more than 100 recordings held after a streak, recordings dropped in "add" mode
   are all skipped and named (Requirement 8). Proposal: keep it so.

### 13:06:50: the win streak's last questions answered

#### What changed

- **Answers.** Of the questions of
  [13:01:45](#130145-the-questions-on-how-many-to-fetch-answered-and-the-draft-brought-in-line):
  - a profile ID that is not on a win streak has its most recent win streak fetched instead (1);
  - a match lost within the streak does not stop the fetch: the user is told, and asked to check on
    ageofempires.com that the streak is as found (2);
  - a match is lost when aoe2companion lists the profile ID's player with `won` false (3);
  - recordings dropped in "add" mode beyond the limit are skipped and named (4).
- **The limit.** `REQUIREMENTS.md` now holds at most 500 recordings (Requirements 6 to 8), not 50. The code still
  holds 50 (`MAX_HELD` in `src/load.rs`), and so does not meet Requirements 6 to 8 until it is changed.
- **Draft.** `draft_REQUIREMENTS.md` no longer changes Requirements 6 to 8. It now holds Requirements 129 to 149:
  Requirements 143 and 144 fetch the most recent win streak when there is no current one; Requirement 145 is the
  message for a profile ID with no ranked 1v1 win at all; Requirements 147 to 149 name a match lost within the streak,
  ask the user to check ageofempires.com, and fetch the streak still. Requirement 146 keeps a streak beyond the limit.
- **Tests.** 101, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Neither addition is built, and `MAX_HELD` is still 50.

#### Questions

1. **The most recent win streak.** ageofempires.com gives a count only for the current streak. The most recent one
   would be read from `GetMatchList`, sorted by time: the losses at its head skipped, then the wins up to the next
   loss. Proposal: read every streak this way, and use `currentWinStreak` only to check that the two agree.
2. **The limit for a streak.** With the limit now 500, Requirement 146 still lifts it for a streak, as answered at
   13:01:45. Proposal: keep it so.
3. **The limit and fetching.** The code took the 50 of "Fetch" from the limit of recordings held. Proposal: the two
   become separate, the limit 500 and the number to fetch as Requirements 129 to 135 set it.

### 13:09:35: no fallback to an earlier win streak

#### What changed

- **Answers.** Of the questions of [13:06:50](#130650-the-win-streaks-last-questions-answered):
  - a profile ID with no current win streak is not given its most recent one; the user is told that the profile ID
    is not on a win streak, so that fetching by win streak is unavailable. This replaces answer 1 of 13:06:50 (1);
  - a streak keeps no limit, though the limit of recordings held is now 500 (2);
  - the limit of recordings held and the number of matches to fetch become separate (3).
- **Reading the streak.** With only the current streak to read, its wins are the latest `currentWinStreak` wins of
  `GetMatchList`, sorted by time; their earliest and latest start bound the matches fetched.
- **Draft.** Requirements 143 to 145 of 13:06:50 (the most recent streak, and no win at all) became one, Requirement
  143, the message. The rest were renumbered: the draft now holds Requirements 129 to 147.
- **Replaced.** The fallback to the most recent win streak, of
  [13:06:50](#130650-the-win-streaks-last-questions-answered).
- **Tests.** 101, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Neither addition is built, and `MAX_HELD` is still 50.

### 13:29:45: the number of matches to fetch and the current win streak built

#### What changed

- **Why.** Requirements 129 to 147, the changed Requirement 96 and the limit of 500 in Requirements 6 to 8 were
  added to `REQUIREMENTS.md`, and nothing of them was built.
- **Limit.** `MAX_HELD` in `src/load.rs` is 500, and is no longer the number of matches to fetch.
- **Number of matches to fetch.** `FetchCount` in the new `src/fetch/count.rs`: 50 at first, kept between 1 and 100,
  a number outside that range set to the nearest end, `raise` and `lower` by 1. It is saved with the options, in
  `fetch_count` of `Options`, which now reads old saved options with `#[serde(default)]`. `fetch` takes it, and asks
  aoe2companion for that many matches.
- **Requests with a body.** The function that downloads now takes a `Request`, an address with a JSON body or none;
  `getter` in `src/fetch/http.rs` sends one with a body by POST.
- **Batch.** Every job, parsing, "Fetch" and "Current win streak", ends in a `Batch` of the recordings, warnings and
  whether the limit applies; `Collection::take` holds it. The window shows the warnings as a notice.
- **Current win streak.** `fetch_streak` in the new `src/fetch/streak.rs` reads `currentWinStreak` from
  ageofempires.com's `GetFullStats`, the wins' times from `GetMatchList`, then aoe2companion's match list, 100 a
  page, and fetches every ranked 1v1 Random Map match that started from the oldest to the newest win, with no limit.
  A match the player lost within the streak is fetched, and named in a warning that asks for a check on
  ageofempires.com. With no current streak the user is told that fetching by win streak is unavailable.
  `unix_seconds` in `src/format.rs` turns both sites' dates into seconds.
- **Fetch window.** `src/gui/dialogs/profile.rs`: a row with a field to type the number, "-", "+" and a slider, and
  "Current win streak" beside "Fetch".
- **Tests.** 116, up from 101. Tests 71 and 72 now open 502 recordings and expect 500 held and 501 and 502 skipped.
  Test 91 fetches 30 of 60 matches listed. New: Tests 100 to 107 of the number of matches to fetch, in
  `tests/fetch/fetch_by_profile.rs`, and Tests 108 to 114 of the win streak, in the new `tests/fetch/win_streak.rs`,
  a `[[test]]` named `recordings_streak`. Both use the made-up server, moved to the new `tests/fetch/server.rs`,
  which now answers the statistics of ageofempires.com too. Tests 100 and 101, of the rules, are now 115 and 116.
- **Checked.** Every new and changed test failed first against stubs, or against the limit of 50, each for the
  reason expected; Test 107 also failed with the saved number broken on purpose, which was undone. All 116 tests
  passed. crapper: every function under CRAP 10, after the fetch window was split into `buttons`, `form` and the
  methods of `Wanted`. dryer: no duplicates. mutator on `count.rs`, `streak.rs`, `sources.rs` and `fetching.rs`: 31
  killed, none survived; the one site not covered, saving the number, led to Test 107. Against the real servers,
  profile ID 8908806: "Fetch" with 5 fetched 5; "Current win streak", a streak of 8, found 96 matches and fetched
  64 of them, the other 32 with no recording, and gave no warning. The program was started and ran without error.
  `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `TESTS.md`: Tests 71, 72 and 91, the new Tests 100 to 114, and the numbers of Tests 115 and 116.
  `MAINTAINER.md`: the table of files, the diagram, and "How recordings are fetched" and "Tests". `TERMINOLOGY.md`:
  "held" now 500; "number of matches to fetch", "current win streak", "win streak fetch" and "batch". `DECISIONS.md`.

#### Not done

- The fetch window was not tried by hand: the field, "-", "+", the slider and "Current win streak" were not clicked.
- While "Current win streak" reads its lists, the progress shows "Fetching 0/0", as the number of matches is not
  known until they are read.
- aoe2companion's match list is read at most 100 pages, 10000 matches, for a streak.

#### Questions

1. **A streak longer than its list.** `GetMatchList` listed only 9 matches for profile ID 8908806, whatever
   `recordCount` or page was asked for. A streak of more wins than it lists has no known oldest win. Meanwhile
   "Current win streak" stops with "Could not read the current win streak: ageofempires.com lists only n of its m
   wins". Should it instead take the oldest win from aoe2companion's match list, counting back the streak's wins by
   `won`? Proposal: yes, with ageofempires.com's count still deciding how many wins the streak has.

### 13:44:17: no redraws while the window is left alone

#### What changed

- **Why.** With the application open, the display's frame rate dropped, everything lagged and the screen flickered.
- **Cause.** Measured with a probe that wrote egui's repaint causes and input events to a file each frame: with
  the cursor resting on the window and nothing touched, the window drew 1285 frames in 8 seconds, about 160 a
  second. Each was caused by raw mouse motion, `MouseMoved` events of one count left, then one right, some 80 a
  second, from a mouse that jitters while still. eframe repaints for every such event while the cursor is over the
  window, and egui once more after it. The idle program took 1.33 seconds of processor time in 10 seconds and kept
  the graphics processor 23% busy.
- **Cure.** `src/gui/main.rs` now builds the event loop itself, asks it for no device events
  (`DeviceEvents::Never`), and runs the window on it with `eframe::create_native`, as `run_native` did before.
  `winit` 0.30.13, already used by eframe, is now a dependency of its own in `Cargo.toml`. The application never
  used raw mouse motion; the cursor, clicks and the wheel come as the window's own events.
- **Tests.** 116, unchanged. No honest automatic test was found: it would need a real window and a mouse that sends
  raw motion. The cure was measured instead.
- **Checked.** With the cure and the probe, the same idle run drew 9 frames in 14 seconds, and the window still had
  the pointer's position from its own events. The release build, probe removed, took 0.05 seconds of processor time
  in 10 seconds and kept no engine of the graphics processor busy. All tests passed; clippy, dryer and
  `bash .github/scripts/check-rules.sh` passed. The probe was taken out again.
- **Documents.** `MAINTAINER.md`: the line of `src/gui/main.rs`. `TERMINOLOGY.md`: "raw mouse motion".
  `DECISIONS.md`.

#### Not done

- The flicker was not seen, only the redraws measured; whether it is gone is for the user to see.
- The window was not used by hand after the cure: hovering, clicking and dragging were not tried.
- crapper and mutator were not run: `main` has no branch, and nothing in it for a mutant to change.

### 14:49:48: requirements drafted for too many requests, a player bar and the winner

#### What changed

- **Draft.** `documentation/draft_REQUIREMENTS.md` holds Requirements 148 to 158: fetching stops on HTTP status 429
  and says why (148 to 150); a player bar below the menu bar shows the selected player's name, profile ID and Steam
  ID, and a fetch by profile ID makes that profile ID's player the selected player (151 to 155); the detail pane
  shows "Winner", the names of the recorded winner's players, or "N/A" (156 to 158).
- **How the request was read.** "Top bar" was read as a bar of its own below the menu bar, the player bar. "For a
  chosen id (and when fetched)" was read as: the selected player, and after a fetch, the player of the profile ID
  fetched. "Match info" was read as the detail pane. Each reading is a question below.
- **Tests.** 116, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `TERMINOLOGY.md`: "player bar". `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **Where the player bar is.** A bar of its own below the menu bar, or the player's details in the menu bar
   itself, to the right of "File" and "Options"? Proposal: a bar of its own, which leaves the menu bar as it is.
2. **Which player.** Today the selected player is the one clicked in the detail pane, and is forgotten when another
   recording is selected. Proposal: the player bar keeps the selected player across recordings; clicking a player
   in the detail pane, or fetching by profile ID, changes it.
3. **The name of a fetched player.** It can be taken from the newest recording fetched that holds the profile ID,
   or from aoe2companion's profile, which may differ when the player renamed. Proposal: aoe2companion's name, which
   is the current one.
4. **The player bar with no selected player.** Proposal: the bar stays, and reads "No player selected".
5. **Recordings fetched before a 429.** Proposal: they are held as the replace or add setting chooses
   (Requirement 150), and the message also names the matches not fetched.
6. **Other answers that stop fetching.** HTTP status 429 means too many requests. Should a 503 (server busy) stop
   fetching the same way? Proposal: only 429, as asked; a 503 stays a per-match error.
7. **Team games.** For a game with teams, "Winner" lists every player of the winning team, separated by commas
   (Requirement 157). Proposal: so.
8. **Where "Winner" stands.** Proposal: among the match details, after "Ranked".

### 14:55:41: the questions on too many requests, the player card and the winner answered

#### What changed

- **Answers.** Of the questions of
  [14:49:48](#144948-requirements-drafted-for-too-many-requests-a-player-bar-and-the-winner):
  - the player's details stand in the window's centre, above the recording list and to the right of the averages
    panel, not in a bar below the menu bar; it is called the player card (1);
  - the selected player stays selected across recordings, and a fetch by profile ID selects that profile ID's
    player (2);
  - a fetched player's name is taken from ageofempires.com (3). It is `user.userName` of `GetFullStats`, the address
    the win streak already reads, as was found by asking it for profile ID 8908806;
  - with no selected player, the card reads "No player selected" (4);
  - recordings fetched before a 429 are held, and the message names the matches not fetched (5);
  - only HTTP status 429 stops fetching (6);
  - when the recorded winner is a team of more than one player, "Winner" shows "Team n", not the players' names (7);
  - "Winner" stands after "Ranked" (8).
- **Draft.** `documentation/draft_REQUIREMENTS.md` now holds Requirements 148 to 164: too many requests (148 to
  151), the player card (152 to 160) and the winner (161 to 164). Requirement 160 was added: "N/A" for the name when
  ageofempires.com shows none, as it shows statistics only for a profile ID with ranked 1v1 games.
- **Replaced.** The player bar of
  [14:49:48](#144948-requirements-drafted-for-too-many-requests-a-player-bar-and-the-winner), by the player card.
- **Tests.** 116, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `TERMINOLOGY.md`: "player bar" became "player card". `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

### 15:07:25: too many requests, the player card and the winner built

#### What changed

- **Why.** Requirements 148 to 164 were added to `REQUIREMENTS.md`, and nothing of them was built.
- **Too many requests.** `Failure::TooMany`, "the server received too many requests (HTTP 429)", comes from
  `status_failure` in `src/fetch/http.rs`, which also maps 404 to `Failure::NotFound`. `download` gives it up at
  once, and `fetch_all` in `src/fetch/fetching.rs` then stops: the recordings fetched before it are returned, with a
  warning that names the matches not fetched. A 429 for the match list or the win streak is shown as its error.
- **Selected player.** `Selected`, a name and a profile ID, in `src/lib.rs`, replaces the player number the window
  kept. It is kept in `Collection` with the selected recording (`select`, `pick`), so that it stays when another
  recording is selected. `Collection::take` sets it from a fetch's `Batch`, whose new `selected` holds the profile
  ID and the name ageofempires.com shows, `user.userName` of `GetFullStats`, read by `player_name` in
  `src/fetch/streak.rs`. An AI player has no profile ID in `Selected`.
- **Player card.** `player_card` in `src/lib.rs` gives the card's rows, or "No player selected". `src/gui/window.rs`
  draws it beside the averages panel, above the recording list; the averages panel's line below it moved below both.
  The detail pane's "Selected player" uses the same rows. `SteamIds::of` now takes a profile ID.
- **Winner.** `Recording::match_rows` in `src/lib.rs` now builds the detail pane's match details, which
  `src/gui/detail.rs` built before, with "Winner" after "Ranked": the player's name for a team of one, "Team n"
  for a larger team, from `team_name`, which the player table uses too, and "N/A" without a recorded winner.
- **Tidied.** A line break written into `receive` in `src/gui/window.rs` at 13:29:45 became `"\n"`.
- **Tests.** 130, up from 116. Tests 55 to 57 now check the player card's rows (Req. 125 to 127, 153 to 155). New:
  Tests 59 to 63, the card with no player and the winner, in `tests/players_and_chat.rs`; Test 95, the selected
  player kept, in `tests/recordings.rs`; Tests 114 to 121, too many requests and the fetched player, in
  `tests/fetch/fetch_by_profile.rs`. The made-up server, `tests/fetch/server.rs`, can now answer 429 for a match
  and give a name. Every test after Test 58 was renumbered.
- **Checked.** All 14 new tests failed first against stubs, each for the reason expected, then passed. All 130
  tests passed, and clippy. crapper: the new library functions are under CRAP 10; the window's functions are not
  tested, as before. dryer: no duplicates. mutator on `src/lib.rs`, `fetching.rs`, `streak.rs` and `http.rs`: 34
  killed, none survived, 2 not covered, in `Selected::is`. `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `TESTS.md`: Tests 55 to 57, the new tests, and the numbers of the rest. `MAINTAINER.md`: the table
  of files and "How recordings are fetched". `TERMINOLOGY.md`: "Winner". `DECISIONS.md`.

#### Not done

- The window was not looked at: a screenshot taken of it caught another window in front of it. Where the player
  card stands, and how it looks, are for the user to check.
- `Selected::is`, which finds the selected player in the shown recording to mark it in the player table, has no
  test: no requirement covers the mark, and a test for it would be written for its own sake (Rule 25).
- No real server was made to answer 429; only the made-up one did.

### 15:22:31: requirements drafted for reporting a player

#### What changed

- **Draft.** `documentation/draft_REQUIREMENTS.md` holds Requirements 165 to 183, "Report player": a choice of "Elo
  deflation" (matches under 00:10:00) or "Disconnect abuse" (matches with no recorded winner), a folder named after
  the player in `reports` beside the program, holding `report.txt` and `replay_files.zip`, then that folder and
  the support form of ageofempires.com opened.
- **How the request was read.** The player reported was read as the selected player, and the matches as the
  recordings held in which that player played. "Disconnect" was read as Drop/Disconnect being true. Each reading is a
  question below.
- **Tests.** 130, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `TERMINOLOGY.md`: "report". `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **Where "Report player" is.** Proposal: a button on the player card, reporting the selected player; a File menu
   item would need a way to choose the player.
2. **Which matches.** Proposal: only the recordings held in which the selected player played, found by profile ID.
3. **Ranked only.** Elo is changed only by ranked games. Should "Elo deflation" take only ranked matches? Proposal:
   yes.
4. **Who lost.** Elo deflation is losing on purpose. Should it take only the short matches the player lost, or every
   short match? Proposal: every one, as asked, since a match with no recorded winner has no loser either.
5. **Disconnect.** Proposal: a match with Drop/Disconnect true, that is, with no recorded winner.
6. **The text file.** Proposal: `report.txt`, with "Subject: " and the choice on the first line, then a blank line,
   then one line per match, the oldest first. Should the body also name the player and the profile ID, which the
   support form asks for? Proposal: yes, on a line before the matches.
7. **The folder's name.** A name may hold characters Windows forbids, such as `?` or `:`, and two players may share
   a name. Proposal: forbidden characters become "_", and the folder's name is the name followed by the profile ID,
   such as `Hera 8908806`. With no name, the profile ID alone.
8. **A report made twice.** Proposal: the files of the earlier report are replaced (Requirement 181).
9. **No match to report.** Proposal: a message, and no folder or browser opened (Requirement 172).

### 15:28:03: the questions on reporting a player answered

#### What changed

- **Answers.** Of the questions of [15:22:31](#152231-requirements-drafted-for-reporting-a-player):
  - "Report player" is a button to the right of the player card (1);
  - a report takes the recordings held that meet its criteria and in which the reported player played (2);
  - "Elo deflation" takes ranked matches only (3), and only matches the reported player lost (4);
  - "Disconnect abuse" takes the matches with no recorded winner (5);
  - before the matches, `report.txt` says which player is reported, with the name, profile ID and Steam ID (6);
  - the folder is named after the name and the profile ID, forbidden characters replaced by "_" (7);
  - a report made again replaces the files of the earlier one (8);
  - with no match to report, the message "no violating matches found" is shown and no report is made (9).
- **Draft.** `documentation/draft_REQUIREMENTS.md` now holds Requirements 165 to 188. "Game id" in answer 6 was read
  as the profile ID. As a selected AI player has no profile ID, "Report player" is disabled for it too (166).
- **Tests.** 130, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

### 15:28:51: filling in the support form looked into

#### What changed

- **Why.** It was asked whether the support form that a report opens could have its fields filled in for the user.
- **Found.** The form, ticket form 360001706471 on support.ageofempires.com, appears to be a Zendesk help centre,
  which as a rule fills fields from its address: `tf_subject`, `tf_description`, and `tf_` with a field's
  number for the form's own fields. Whether this form allows it is not known: its page answered a script with a
  Cloudflare check, and its field list could not be read. A file cannot be attached through the address, so
  `replay_files.zip` would still be added by hand.
- **Tests.** 130, unchanged; no code was changed.
- **Documents.** None but the log.

#### Questions

1. **Filling in the form.** Does the form fill in from its address? It can be tried in a browser by opening the
   form's address with `&tf_subject=Test&tf_description=Test` added. If it does, proposal: a requirement that the
   report opens the form with the subject and the body of `report.txt` filled in. The numbers of other fields,
   such as the player's profile ID, show in the browser's "Inspect" of each field, as
   `request[custom_fields][number]`.

### 15:32:17: the support form is not filled in

#### What changed

- **Answers.** Of the questions of [15:28:51](#152851-filling-in-the-support-form-looked-into): the support
  form cannot be filled in from its address, so a report opens it empty, as Requirement 188 of the draft says (1).
- **Tests.** 130, unchanged; no code was changed.
- **Documents.** `DECISIONS.md`.

### 15:43:13: reporting a player built

#### What changed

- **Why.** Requirements 165 to 188, "Report player", were added to `REQUIREMENTS.md`, and nothing of them was built.
- **Report.** The new folder `src/report/`, declared inline in `src/lib.rs`, as `src/` already held 7 files.
  `violations.rs`: `Violation`, "Elo deflation" or "Disconnect abuse", and `make_report`, which picks the recordings
  held in which the selected player played and that break the choice, sorts them oldest first, and writes the
  text of `report.txt` and the folder's name; with none it gives `NoViolations`, "no violating matches found".
  `writing.rs`: `Report::write`, which makes the folder, writes `report.txt`, and `replay_files.zip`, its recordings
  stored without compression. A Steam ID still being looked up is written as "N/A".
- **Held.** `Held` now keeps the recording's `path`, from which the zip reads it.
- **Window.** "Report player" stands to the right of the player card, enabled only for a selected player with a
  profile ID. The new `src/gui/dialogs/report.rs` shows the choice and "Make report", enabled once the Steam ID is no
  longer being looked up; then it writes the report in `reports` beside the program (`reports` in
  `src/gui/loader.rs`) and has `explorer` open the folder and the support form's address.
- **Tests.** 147, up from 130. New: Tests 129 to 145, in the new `tests/report/report_player.rs`, a `[[test]]`
  named `report`. Tests 130 and 131, of the rules, are now 146 and 147. Test 134 covers Requirements 174 and 175
  together: with no match included, `make_report` gives the message and no report to write.
- **Checked.** All 17 new tests failed first against stubs, then passed. All 147 tests passed, the 3 on real
  recordings included, and clippy. `replay_files.zip` was read by Python's `zipfile`, which found no error. crapper:
  the report's functions are under CRAP 10; `make` in `report.rs`, at first 30, was made one chain of results.
  mutator on `src/report/`: 22 killed, none survived. `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `TESTS.md`: the new tests, and the numbers of Tests 146 and 147. `MAINTAINER.md`: the table of
  files, the diagram, and "How a report is made". `TERMINOLOGY.md`: "Elo deflation" and "Disconnect abuse".
  `DECISIONS.md`.

#### Not done

- The window was not tried by hand: the button, the choice, and the opening of the folder and of the support form
  were not seen to work.
- dryer found `Stage::label` in `src/load.rs` and `Violation::name` like each other (0.89). They were left: each
  names its own enum's variants, and joining them would tie loading to reporting.
- While the program was open, its file could not be rebuilt, so a build was made in `target/alt`. That folder,
  2.9 GB, is not needed; `cargo clean` or deleting it by hand removes it.

### 15:56:28: requirements drafted for the text of a report

#### What changed

- **Why.** An example of how `report.txt` should read was written by hand into
  `target/debug/reports/🥲🥲🥲🥲🥲🥲😶 8908806/report.txt`: a paragraph on the win streak, one before the matches,
  and for each match its match ID, date, time and file name, filled in for the first match only.
- **Draft.** `documentation/draft_REQUIREMENTS.md` holds Requirements 189 to 199, which would replace Requirements
  181 and 183. The example's "n" was read as two numbers: the ranked games in the streak's span (n, as in "8/n"), and
  the matches listed (m). The report the example was written from listed 68 matches with no recorded winner.
- **Tests.** 147, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **Two numbers.** In "spans n ranked games ... 8/n", n is taken to be the ranked 1v1 Random Map matches in the
   streak's span, 96 for profile ID 8908806, counted from aoe2companion's match list, as "Current win streak"
   does, not from the recordings held, of which only 64 could be fetched. In "The following n matches", it is taken
   to be the matches listed, 68 in the example. Proposal: so, as m and n.
2. **Only within the streak.** "Disconnects within the span of the win streak" suggests that a disconnect abuse
   report takes only matches inside the current win streak (Requirement 194). Proposal: yes.
3. **No current win streak.** Proposal: "Make report" for "Disconnect abuse" says that the profile ID is not on a
   win streak, and makes no report (Requirement 195).
4. **"100%".** The example has a "win rate" of 100% in quotes, then w/n. Proposal: "100%" is fixed text, the win
   rate the streak claims, as written.
5. **"Date" without a colon.** The example has "Date 2026-10-31" but "Time:" and "Replay:". Proposal: "Date:", to
   match the others. Requirement 196 keeps the example as written until answered.
6. **The match ID of a local recording.** A fetched recording's name holds its match ID, such as
   `AgeIIDE_Replay_517632583.aoe2record`; the game's own names, such as `MP Replay v101.103... @2026.10.02 ...`, do
   not. Whether a recording holds its match ID inside is not known. Proposal: "N/A" for those (Requirement 198).
7. **Elo deflation's text.** The example is for disconnect abuse. Proposal: "Elo deflation" keeps its body as it is,
   with the match lines of Requirement 196, until its own text is given.
8. **Asking ageofempires.com.** A disconnect abuse report then needs the network, to read the win streak and count
   the matches. Proposal: while it reads them, the progress shows as for a fetch, and a failure says why.

### 16:02:48: the questions on the text of a report answered

#### What changed

- **Answers.** Of the questions of [15:56:28](#155628-requirements-drafted-for-the-text-of-a-report):
  - n is the number of matches whose recordings the report includes, and the text says "at least n" (1);
  - with a current win streak, a disconnect abuse report takes only the matches within it (2);
  - without one, the report is made all the same, with no word of a win streak (3);
  - the "win rate" reads 100% whatever the numbers, as the streak claims it (4);
  - "Date:" takes a colon like the other fields (5);
  - no field of a report is "N/A"; a field not known is left out (6);
  - "Elo deflation" is left as it is, its lines included (7);
  - a report asks no server for the win streak: it uses what "Current win streak" read, kept from then (8).
- **Draft.** `documentation/draft_REQUIREMENTS.md` now holds Requirements 189 to 203. Answer 1 was read as one
  number for both places the example had n: the matches included, the disconnects whose recordings are in
  `replay_files.zip`. Answer 6 was read as applying to both choices, so the Steam ID and the name are left out of
  "Reporting player" when not known (189, 190). The win streak is kept while the application runs (198), which is a
  question below.
- **Replaced.** Requirement 183's line for "Disconnect abuse", by Requirement 200; and the "N/A" of a Steam ID not
  yet known, of [15:43:13](#154313-reporting-a-player-built).
- **Tests.** 147, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **Keeping the win streak.** Read by "Current win streak", it is kept until the application closes. After a
   restart, recordings opened from "Previous downloads" have no win streak known, and the report says nothing of
   one. Keeping it between runs would let it go stale: "They currently have" would then be untrue. Proposal: kept
   while the application runs only (Requirement 198).
2. **The log over 1000 lines.** With this section, `DEVLOG1.md` has over 1000 lines, all of them the day
   2026-12-06, so Rule 18 (at most 1000 lines a part) and Rule 22 (a day never split) cannot both be kept; moving the
   whole day into `DEVLOG2.md` would leave it as long. The day was left whole in `DEVLOG1.md`, and
   `check-rules.sh` fails on it meanwhile. Proposal: Rule 22 lets a day that alone passes 1000 lines go on in the
   next part, split between two sections, the next part starting with the day's date again.
