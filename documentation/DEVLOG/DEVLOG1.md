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
