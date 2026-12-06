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
