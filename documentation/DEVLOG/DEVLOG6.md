# Development log, part 6

- [2026-12-12](#2026-12-12)
- [2026-12-14](#2026-12-14)
- [2026-12-15](#2026-12-15)
- [2026-12-17](#2026-12-17)
- [2026-12-18](#2026-12-18)
- [2026-12-19](#2026-12-19)
- [2026-12-20](#2026-12-20)

Part 6 of the development log. It follows [part 5](DEVLOG5.md). The decisions made in the log are listed in
[DECISIONS.md](../DECISIONS.md).

## 2026-12-12

### 19:11:53: the days of summer time checked against the time zone database

#### What changed

- **Answers.** Of the questions of
  [daylight saving time drafted for the "Global" tab](DEVLOG5.md#190809-daylight-saving-time-drafted-for-the-global-tab): the days were to be
  checked against a source (1), and whether HST has summer time was to be found out (2).
- **Checked.** The files `europe`, `northamerica` and `australasia` of the IANA time zone database, at
  data.iana.org/time-zones/tzdb, were read. Rule `EU`: the last Sunday of March and of October, at 01:00 UTC, for
  CET and EET alike. Rule `US`, from 2007: the second Sunday of March and the first Sunday of November, at 02:00
  by the clock, for Eastern, Central, Mountain, Pacific and Alaska time. Rule `AN`, Sydney: the first Sunday of
  October and of April, at 02:00 standard time. Rule `NZ`, Auckland: the last Sunday of September and the first
  Sunday of April, at 02:00 standard time. Honolulu has no rule since 1947: HST has no summer time. Halifax, AST,
  was not reached in the database's file; timeanddate.com lists 8 March and 1 November 2026, and 14 March and
  7 November 2027, at 02:00, which are the days of the rule `US`.
- **Requirements drafted.** Requirements 501 to 504 agree with the source and were not changed: 02:00 standard
  time at the end of summer is the 03:00 summer time they name. Requirement 502 rightly leaves HST out.
- **Documents.** `DEVLOG6.md` was started, as part 5 with this section would pass 1000 lines; the day alone is
  over 1000 lines, so its earlier sections stay in part 5 (Rule 22). `DECISIONS.md`.

#### Not done

- Nothing was built or tested.
- AST was checked against timeanddate.com only, not against the database.
- The questions of "Show seconds", in [its section](DEVLOG5.md#191000-requirements-drafted-for-show-seconds), are still open.

### 19:13:10: seconds cut off, and game times left alone by the time settings

#### What changed

- **Answers.** Of the questions of
  [requirements drafted for "Show seconds"](DEVLOG5.md#191000-requirements-drafted-for-show-seconds): the seconds
  are cut off, not rounded (1); a game length and the game's clock, as the time of a chat message, are never
  changed by the settings of time (2).
- **Requirements drafted.** `draft_REQUIREMENTS.md`: Requirement 513 now says "cut off and not rounded", and
  Requirements 515 and 516 are new: no choice under "Time" changes a game length or the time of a chat message.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.

#### Not done

- Nothing was built or tested.

### 19:55:10: recordings browsed, searched and ticked by value, and dates shown by the "Global" tab

#### What changed

- **Why.** Requirements 416 to 516 were added to `REQUIREMENTS.md` and were built.
- **Arrow keys (416 to 421, 453).** `Collection::step` in the new `src/table/browsing.rs` selects the recording
  below or above among those shown; `Window::browse` calls it for the down and the up arrow key, and the recording
  list scrolls to the row selected.
- **Win rate (422, 423).** `Chosen` in `src/averages.rs` holds `wins` and `decided`, and `win_rate_shown` writes
  "50% (1/2)"; the averages panel shows it.
- **Outcome order (424, 425).** `Column::order` sorts "Outcome" by `rank`: "Victory", "Defeat", "N/A".
- **Short recordings (426, 427).** `Recording::apm` is `None` for a recording shorter than 10,000 milliseconds.
- **"Report player" (428 to 430).** The button shows `Icon::of_report`, chosen by whether the pointer was over it
  or pressed it in the frame before, before its text.
- **Ticking by value (431 to 436).** `TickBy` is `Only`, `Except` or `Also`; `list.rs` reports a value clicked with
  Shift, Ctrl or both as `Choice::TickBy`, and `Collection::tick_by` ticks by the text of that cell.
- **Search bar (437 to 459).** `Collection::search` holds the text; `shown` gives the recordings whose `searched`
  text holds every word. The recording list, the averages panel, the arrow keys and the footer bar use `shown`;
  exports, "Remove selected" and reports still use every recording held.
- **"Global" tab (460 to 516).** `Time` in the new `src/table/clock.rs` writes a date played by the choices of
  hours, time zone, date, daylight savings and seconds; `Labels` and `Global` in the new `src/table/global.rs`
  give the cells of the recording list and the detail pane. `Options` holds a `Global`. The crate `chrono` was
  added for the computer's time zone. CSV files and reports do not pass through `Global`.
- **Tests.** 435, up from 335: Tests 334 to 433 are new, one for each of Requirements 416 to 516 save 500; the two
  maintainability tests are now Tests 434 and 435. The new files are `tests/gui/table_browsed.rs` and
  `tests/gui/global_tab.rs`; `Driver` gained `type_text`. Test 306 now asks `Global::match_cells`.
- **Checked.** `cargo test`: 431 passed, 4 ignored; `cargo test -- --ignored`: 4 passed; `cargo clippy
  --all-targets`: no warning; `check-rules.sh`: all checks passed. crapper: the highest score is 9.1
  (`parse::body::operation`), the highest of the new code 8.0 (`Window::browse`, `TickBy::ticks`). dryer: no
  duplicate found. mutator, on the three new files of `src/table/`: stopped before its
  first result, as the computer ran out of memory with 82 mutations chosen in `clock.rs`; nothing is known from it.
- **Documents.** `TESTS.md`: Tests 334 to 435. `MAINTAINER.md`: the three new files, the "Global" tab, the search
  bar, the new test files, and `draft_REQUIREMENTS.md` taken out of the table of files, as it was moved away.
  `TERMINOLOGY.md`: search bar, time zone, standard time, summer time. `DECISIONS.md`.

#### How the requirements were read

- **Arrow keys.** They do nothing while a text is being typed or a window of the program is open.
- **Short recordings.** "Shorter than 00:00:10" is the game length. One change in `Recording::apm` makes the APM
  "N/A" everywhere it is used: the player table, the column, the averages, the CSV files.
- **"Report player".** The button keeps its text after the icon, so that Requirement 165 still holds. A disabled
  button shows the normal icon.
- **Ticking by value.** Only recordings shown are ticked or unticked; one that the search bar hides is left as it
  was. Such a click does not select the row. A column of the selected player, an empty value and a value shown as
  an icon count like any other, by the text of the cell.
- **Search.** The texts searched are the brief ones, as "RM", also while "Verbose" is chosen.
- **"Verbose".** "RM", "DM" and "EW" are written out. "D3" is left as it is: what it stands for is not known.
  "APM" is written out in the headings of the recording list, the player table, the averages panel and the
  checkboxes of the "Table" tab.
- **"Local".** Its standard time is the lesser of the computer's offsets on 1 January and 1 July of the year of
  the date played. The checkbox of daylight savings stays enabled for "Local".
- **12 hours and no seconds.** A time is then written as "03:07 PM".

#### Not done

- Requirement 500 has no test: a report's text is made without the choice of labels, so nothing could fail.
- Tests 346 to 348 test which icon is chosen, not that the button draws it; Test 427 tests `has_summer`, which
  enables the checkbox, not the checkbox drawn disabled. Tests 406, 407 and 417 test the texts of files, which are
  made without the choices.
- The program was not tried by hand; only the tests ran.
- mutator gave no result for any of the new code, and its leftover processes had to be stopped by hand.
- `deletion/` still holds `zz_debug.rs` and `draft_REQUIREMENTS.md`; only a human deletes them.

#### Questions

1. **"D3".** What does the game type "D3" stand for, so that "Verbose" can write it out?
2. **Ticking by value and the search bar.** Should a click with Shift or Ctrl also tick or untick recordings that
   the search bar hides? They are left alone now; proposal: keep it so.
3. **Short recordings in files and averages.** The APM of a recording under ten seconds is now "N/A" in the CSV
   files and left out of the averages too. Proposal: keep it so, and add requirements that say it.
4. **"Report player".** The button shows its icon and its text. Should it show the icon alone?
5. **Arrow keys while typing.** They do nothing while the search bar has the keyboard. Proposal: keep it so.
6. **Search and "Verbose".** Should "random map" find a game of "RM" while "Verbose" is chosen? It does not now.

### 20:38:17: the search bar keeps the keyboard when the detail pane disappears, and the build folder emptied

#### What changed

- **Why.** A bug was reported: when a text typed in the search bar hid the selected recording, the detail pane
  disappeared, the search bar lost the keyboard and typing stopped.
- **Search bar.** The text field in `card` of `src/gui/window.rs` now has the fixed `Id` "search bar", made by
  `Id::unique`. Its `Id` was automatic before, and did not stay the same in the frame in which the detail pane went.
- **Tests.** 436, up from 435: Test 434 is a regression test in `tests/gui/table_browsed.rs`; the two
  maintainability tests are now Tests 435 and 436.
- **Checked.** Test 434 was written first and failed: "Arena" was still shown after "arena" and "zzz" were typed
  with a recording selected. With a fixed `Id` made by `Id::new` it passed. `Id::new` is deprecated, so it was
  changed to `Id::unique`; `cargo clippy --all-targets` then gave no warning. `check-rules.sh` was run.
- **Disk.** The run of mutator named in the section before this one copied the project for each of its workers
  into `target/mutation-workers/`, 28 GB, and went on building after it was stopped; `target/` grew to 75 GB and
  the drive from about 60 GB free to under 9 GB. The workers were stopped. The builds that followed failed with
  "can't find crate". The compiled parts of `target/` were moved to `deletion/target_junk/`; the programs built,
  `downloads/` and `reports/` were left in `target/`, which is now 585 MB.
- **Decided.** No tool may take more than 30 GB of the drive. Build junk goes to `deletion/`, and the project's
  folder is to stay at 1 GB at most.
- **Documents.** `TESTS.md`: Test 434, and the numbers of Tests 435 and 436. `MAINTAINER.md`: why the search bar
  has a fixed `Id`. `DECISIONS.md`.

#### Not done

- No test was run after the change to `Id::unique`, and the whole of the tests was not run after the fix: the
  build folder was damaged, and building it anew would pass 1 GB.
- The program was not tried by hand.
- Why the automatic `Id` changed in that frame was not found out; the fixed `Id` does not depend on it.
- crapper, dryer and mutator were not run for this change.

#### Questions

1. **Building within 1 GB.** The tests cannot be built in a `target/` of under 1 GB. May the tests be built, and
   the folder moved to `deletion/` afterwards, or is another place to be used for the build?

## 2026-12-14

### 22:24:58: no winner found in recordings that end without a resignation

#### What changed

- **Why.** A bug was reported: every recording fetched for profile ID 6434334 shows "Yes" under "Drop/Disconnect"
  and no outcome, though the game's site lists rating gained from those matches. The same was reported of two
  single-player recordings in `temp/` that were won with cheat codes.
- **Found, fetched recordings.** The 20 recordings in `target/release/downloads/` were read operation by
  operation. None holds a resignation (action 11) or a cheat. Their game lengths are 6 to 38 seconds. In each, the
  commands of the player with that profile ID stop within about 2 seconds, save one that stops after 6. The
  postgame block holds the game length and each player's rank and rating, and no winner. The match list of
  data.aoe2companion.com gives `won` for 18 of the 20 matches (17 won, 1 lost) and no result for 2.
- **Found, single-player recordings.** Neither holds a resignation. Each holds one cheat by player 1: action 103
  with command 6, and cheat number 105 in "SP Replay ... 222058" at 1086 of 2028 milliseconds, 114 in "SP Replay
  ... 222113" at the last of 2084 milliseconds. Nothing else in either file tells the two games apart.
- **Found, the program.** It does what Requirement 32 and the term "recorded winner" say: a winner is known only
  from a resignation. Nothing was changed in the code.
- **Decided.** The outcome is to be read from the recording itself, the same however the recording was opened;
  it is not to be taken from the match list at fetch time.
- **Documents.** `DECISIONS.md`.

#### Requirements drafted

- A. The application will decide a player's outcome from the recording alone.
- B. A player who used the cheat code that wins the game will have the outcome "Won".
- C. When a player used the cheat code that wins the game, every player of another team will have the outcome
  "Lost".

Requirement A cannot be met for the fetched recordings above with what is known now: see Question 1.

#### Not done

- Nothing was built or tested, and no test was run.
- Which cheat code each cheat number stands for was not found: the format notes of openage and of
  aoc-mgx-format describe the cheat action and give no table of numbers, and aoc-mgz has none.
- No recording of a game won by conquest was at hand, so it is not known whether such a game leaves any trace.
- The files that the look into the recordings used are outside the project, and were not kept.

#### Questions

1. **Fetched recordings with no resignation.** No operation in those 20 files names a winner or a loser. Is
   there a known place in a recording where the game writes the winner? If not, the only source is the match
   list. Proposal: keep "N/A" and "Yes" for them, or allow the match list as a second source in a requirement.
2. **Cheat numbers.** Which cheat code was typed in each of the two single-player recordings, and who won each?
   Cheat numbers 105 and 114 can then be named, and Requirements B and C built.
3. **Conquest.** Can a recording of a game won by destroying the opponent, with no resignation, be put in
   `temp/`? Without one it cannot be said whether the outcome can be read.
4. **"Drop/Disconnect".** When a winner is known without a resignation, should "Drop/Disconnect" be "No"?
   Requirement 32 says so as written, once "recorded winner" covers such a winner. Proposal: yes.

## 2026-12-15

### 02:01:46: no trace of the winner found in a recording of a game won by conquest

#### What changed

- **Answers.** Of the questions of
  [no winner found in recordings that end without a resignation](#222458-no-winner-found-in-recordings-that-end-without-a-resignation):
  a recording of a game won by conquest was put in `temp/` (3), "SP Replay ... @2026.12.15 015940".
- **Found.** The recording was read operation by operation: 284 actions, 1622 view locks, 3 checksums and the
  postgame block, with no byte of the body left unread. It holds no resignation. Player 1 used cheat number 117
  once, 118 once and 120 twenty-one times, then gave three orders to units; player 2, the computer player, goes
  on giving commands until 47838 of 48008 milliseconds. No action marks the end of the game or a defeated player.
  The postgame block has the same form as in the other recordings: the game length, and the rank and rating of
  player 1. The three checksums stand at 16795, 30726 and 44626 milliseconds, all before the end.
- **Concluded.** A recording holds the commands given, not what came of them. A win by conquest follows from
  playing the commands through, as the game does when it shows a recording, and is not written in the body. The
  program cannot read it as it reads a resignation.
- **Documents.** None but this section.

#### Not done

- Nothing was built or tested, and no test was run.
- The header was not searched for an outcome: it is taken to be written when the game starts.
- Questions 1, 2 and 4 of the section named above are still open.

#### Questions

1. **Conquest.** As no trace was found, how should a game that ends without a resignation be shown? Proposal:
   as now, "N/A", with "Drop/Disconnect" renamed or reworded, as it is also "Yes" for a game won by conquest.
2. **Cheat numbers.** The recordings now hold cheat numbers 105, 114, 117, 118 and 120. Which cheat codes were
   typed in each recording, in order? Only a cheat code that itself ends the game can give an outcome.

### 02:12:37: an outcome read from the cheat codes "black death" and "i r winner"

#### What changed

- **Answers.** Of the questions of
  [no trace of the winner found in a recording of a game won by conquest](#020146-no-trace-of-the-winner-found-in-a-recording-of-a-game-won-by-conquest):
  "black death" was typed in "SP Replay ... 222058" and "i r winner" in "SP Replay ... 222113" (2). So cheat
  number 105 is "black death" and 114 is "i r winner". The cheat codes of numbers 117, 118 and 120 are not known.
- **Why.** Both recordings were won by the player who typed the cheat code, and showed no outcome.
- **Body.** `Body` in `src/parse/body.rs` has a new field `victor`: the player of the first winning cheat code.
  `victor` reads it from an action of kind 103 with command 6 and cheat number 105 or 114.
- **Outcome.** `decide` in `src/parse/players.rs` takes the `victor`; the new `winners` gives the team of the
  `victor`, or else the one team with no resignation as before. Every player of another team lost.
- **"Drop/Disconnect" and "Winner".** Both follow `Recording::has_winner` and `winner` as before, so such a
  recording now shows "No" and the winner's name. No code of theirs changed.
- **Tests.** 440, up from 436: Tests 435 to 438 are new, in `tests/players_and_chat.rs`, with `cheat` in
  `tests/synthetic/mod.rs`; the two maintainability tests are now Tests 439 and 440.
- **Checked.** Tests 435 to 438 were written first and failed, each with "N/A" where "Won" or "Lost" was
  expected. After the change `cargo test` gave 436 passed and 4 ignored, `cargo test -- --ignored` 4 passed,
  and `cargo clippy --all-targets` no warning. The real recordings were read by a program outside the project:
  both recordings above give the player who typed the cheat code "Won" and the computer player "Lost";
  `sample2` and `sample3` give the outcomes they gave before; the recording won by conquest and a fetched
  recording of profile ID 6434334 still give "N/A". crapper, on the two files changed: the highest score is 9.1
  (`operation`), `winners` 4.0, `victor` 3.0, `decide` 3.0. dryer: no duplicate found. `check-rules.sh` passed.
- **Build.** The tests were built with `CARGO_TARGET_DIR` set to a folder outside the project, so that the
  project's folder stays under 1 GB.
- **Documents.** `TESTS.md`: Tests 435 to 438, and the numbers of Tests 439 and 440. `MAINTAINER.md`: the two
  rows of the table of files, and the cheat code among the actions. `TERMINOLOGY.md`: winning cheat code is new,
  and recorded winner now covers it. `DECISIONS.md`.

#### Requirements drafted

- B. A player who typed the cheat code "i r winner" will have the outcome "Won".
- C. When a player typed the cheat code "i r winner", every player of another team will have the outcome "Lost".
- D. A player who typed the cheat code "black death" will have the outcome "Won".
- E. When a player typed the cheat code "black death", every player of another team will have the outcome "Lost".

Requirements B and C replace those drafted on 2026-12-14. Requirement A of that day stands as drafted.

#### How the requirements were read

- **The first winning cheat code decides.** It comes before any resignation, as it ends the game.
- **Teams.** The team of the player who typed the cheat code won, team mates included. What "black death" does
  to a team mate was not tried.
- **Requirement 32.** "Drop/Disconnect" is "No" when a winning cheat code gave the winner, as the term recorded
  winner now covers that winner.

#### Not done

- The recordings of profile ID 6434334 and the recording won by conquest show "N/A" and "Yes" as before: no
  outcome can be read from them.
- mutator was not run: its last run filled the drive and ran out of memory.
- The program was not tried by hand; only the tests and the reading of the real recordings ran.
- No test uses the real recordings in `temp/`.
- Other cheat codes that end a game, such as "resign", "wimpywimpywimpy" and "torpedo" with a number, are not
  read: their cheat numbers are not known.
- The build folder outside the project, about 10 GB, was left where it is.

#### Questions

1. **Games that end with no resignation and no winning cheat code.** They stay "N/A" with "Drop/Disconnect"
   "Yes", a win by conquest included. Should "Drop/Disconnect" be renamed, or the match list allowed as a second
   source for recordings fetched? Proposal: decide once more recordings of such games have been compared.
2. **Team mates and "black death".** Does it kill team mates too? They are counted as winners now.
3. **Other cheat codes.** Should "resign", "wimpywimpywimpy" and "torpedo" give an outcome? A recording of each
   in `temp/`, named by its cheat code, would give their numbers.
4. **Build folder.** May the tests go on being built outside the project's folder, as was done here?

### 02:13:27: the outcome drafted to come first from ageofempires.com, then from resignations

#### What changed

- **Decided.** The winner of a match is to be taken first from ageofempires.com. When ageofempires.com has no
  result for the match, the winner is taken from the resignations in the recording.
- **Replaced.** The decision of
  [no winner found in recordings that end without a resignation](#222458-no-winner-found-in-recordings-that-end-without-a-resignation)
  that the outcome comes from the recording alone. Drafted Requirement A of that section is withdrawn.
- **Found.** `GetMatchDetail` of api.ageofempires.com, asked with a match ID and a profile ID, answers with a
  list of the match's players, each with a profile ID and "Win" or "Loss". Asked for match 527787923, it gave
  "Win" for profile ID 6434334 and "Loss" for the opponent. `GetMatchList`, which the win streak fetch already
  asks, gives "Win" or "Loss" for one profile ID only, by match ID.
- **Documents.** `DECISIONS.md`.

#### Requirements drafted

- F. When ageofempires.com gives a result for the match of a recording, each player's outcome will be the
  result that ageofempires.com gives for that player.
- G. When ageofempires.com gives no result for the match of a recording, each player's outcome will be decided
  from the resignations in the recording.
- H. The match of a recording fetched will be the match that was fetched.
- I. The match of a recording opened from a file named "AgeIIDE_Replay_" and a number will be the match of
  that number.

Requirement 32, the term recorded winner, the row "Winner" and the "Disconnect abuse" report all rest on the
recorded winner, and would need a new wording once these are requirements.

#### Not done

- Nothing was built for these drafts. The program still reads the outcome from the recording alone, by the
  winning cheat codes and the resignations, as the section before this one describes.
- Whether a recording holds its match ID was not found out; H and I take it from the fetch and the file's name.
- How long ageofempires.com keeps a match, and how many requests it allows, was not found out.

#### Questions

1. **Which match.** A recording with another file name, such as "MP Replay v101... @2026.11.07 155758", names
   no match. Proposal: such a recording is decided by its resignations, as drafted Requirement G says.
2. **Opening from disk.** Asking ageofempires.com for each file opened takes one request a recording and a
   network. Should the result instead be saved beside the recording when it is fetched, and asked for only when
   no saved result exists? Proposal: yes.
3. **No network.** When ageofempires.com cannot be reached, is the outcome decided by resignations, with or
   without a warning? Proposal: by resignations, with one warning for the batch.
4. **Winning cheat codes.** They are built. Should they stay, as a third source after ageofempires.com and before
   resignations, or be taken out? Single-player games are not on ageofempires.com. Proposal: keep them.
5. **"Drop/Disconnect".** When ageofempires.com gives a winner and the recording holds no resignation, is it
   "Yes" or "No"? The 20 recordings of profile ID 6434334 are such. Proposal: "Yes", defined as a recording with
   no resignation and no winning cheat code, so that the "Disconnect abuse" report still finds them.

### 11:28:46: requirements drafted for exporting a recording as readable text

#### What changed

- **Why.** A recording opened in a text editor shows only symbols. An export was asked for that writes the
  whole recording as text that can be read: its commands and its blocks, clearly listed.
- **Decided.** The header is written as the fields the program reads, and the rest of it is left out. An action
  is written with its game time, its player, the name of its kind and its bytes. The export is an item of the
  "File" menu for the selected recording. Every operation is written, syncs and view locks included.
- **Found.** A header is about 5 MB once unpacked, most of it the map and the units at the start, which the
  program does not read. The recording won by conquest, 48 seconds long, holds 1622 view locks and 284 actions.
- **Documents.** `DECISIONS.md`.

#### Requirements drafted

- J. The "File" menu will have the item "Export raw text".
- K. "Export raw text" will stand directly after "Export players".
- L. "Export raw text" will be disabled while no recording is selected.
- M. "Export raw text" will save a text file of the selected recording.
- N. The file dialog of "Export raw text" will propose the recording's file name with the ending ".txt".
- O. The text file will start with a part headed "Header".
- P. The part "Header" will give each row of the detail pane's match data, one a line.
- Q. The part "Header" will give each player of the player table, one a line.
- R. The part "Header" will say that the rest of the header is left out.
- S. After the part "Header", the text file will have a part headed "Body".
- T. The part "Body" will give every operation of the recording's body, one a line, in the order of the file.
- U. Each line of an operation will start with the game time of the operation, as hours, minutes, seconds and
  milliseconds.
- V. Each line of an operation will name the kind of the operation: action, sync, view lock, chat or postgame
  block.
- W. The line of an action will give the name of the player who gave it.
- X. The line of an action will give the name of the action's kind when the kind is known.
- Y. The line of an action will give the number of the action's kind when the kind is not known.
- Z. The line of an action will give the action's bytes as hexadecimal numbers separated by spaces.
- AA. The line of a cheat code will give the cheat code's text when its cheat number is known.
- AB. The line of a sync will give the milliseconds by which it moves the game's clock on.
- AC. The line of a chat will give the text of the chat.
- AD. The line of a view lock will give its bytes as hexadecimal numbers separated by spaces.
- AE. The line of the postgame block will give its bytes as hexadecimal numbers separated by spaces.

#### Not done

- Nothing was built or tested for these drafts.
- The lobby name is not among the fields of the header: the program does not read it. It was seen as plain text
  in the header of a lobby game, and empty in a ranked game.
- The names of the kinds of action are not listed here. The list of aoc-mgz names about 50 kinds, some of them
  only as unknown.

#### Questions

1. **Requirement 21.** It names the items of the "File" menu and would need "Export raw text" added.
2. **Lobby name.** Should the header's part give the lobby name? The program would first have to read it, for
   each version of the recording it supports.
3. **Checksums.** A sync may carry a checksum of 356 bytes. Should its bytes be written on the line of the sync?
   Proposal: yes, so that the text is the whole body.
4. **The start of the body.** The 32 bytes before the first operation are no operation. Proposal: one line of
   their bytes at the start of the part "Body".

### 11:31:09: the drafted requirements kept in draft_REQUIREMENTS.md and numbered

#### What changed

- **Decided.** Drafted requirements are always written in `documentation/draft_REQUIREMENTS.md`, which is made
  when it does not exist, and not in the log or a reply alone. A requirement is named by a number, never by a
  letter.
- **Drafts.** `documentation/draft_REQUIREMENTS.md` is new and holds the drafts of this day and the day before,
  numbered on from Requirement 516: B to E are now 517 to 520, F to I are 521 to 524, and J to AE are 525 to 546.
  Drafted Requirement A stays withdrawn and has no number.
- **Tests.** 440, as before. The entries of Tests 435 to 438 in `TESTS.md` now name Draft Req. 517 to 520.
- **Checked.** `check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`, `TESTS.md`, `MAINTAINER.md`: the table of files. `DECISIONS.md`: the
  decision above, and the numbers of the drafts in three earlier decisions.

#### Not done

- Nothing was built. Drafted Requirements 517 to 520 were built before; 521 to 546 are not built.
- The earlier sections of the log keep the letters, as no section is rewritten.

### 11:35:30: a cheat code heeded only in a match with cheats enabled, and a game length filter drafted

#### What changed

- **Decided.** Drafted Requirements 517 to 520 hold only for a match with cheats enabled.
- **Outcome.** `parse` in `src/parse.rs` passes the `victor` on to `decide` only when the recording's setting
  `cheats` is true. Without it the outcome is decided by resignations, as before the cheat codes were read.
- **Drafts.** In `draft_REQUIREMENTS.md`, Requirements 517 to 520 now start "In a match with cheats enabled",
  and 547 is new: without cheats enabled, a cheat code decides no outcome. Requirements 548 to 565 are new: a
  filter of game length, asked for as a button beside the search bar, with a slider of two knobs from 00:00:00
  to 100:00:00 and a text field at either side.
- **Tests.** 441, up from 440: Test 439 is new, in `tests/players_and_chat.rs`; Tests 435 to 438 now read a
  match with cheats enabled; the two maintainability tests are now Tests 440 and 441.
- **Checked.** Test 439 was written first and failed with "Won" where "N/A" was expected. After the change
  `cargo test` gave 437 passed and 4 ignored, `cargo test -- --ignored` 4 passed, and `cargo clippy
  --all-targets` no warning. The two real recordings with a winning cheat code have cheats enabled and still
  give "Won" and "Lost". `check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `TESTS.md`: Test 439, the lines and expectations of Tests 435 to 438,
  and the numbers of Tests 440 and 441. `TERMINOLOGY.md`: winning cheat code. `MAINTAINER.md`: the cheat code
  among the actions. `DECISIONS.md`.

#### How the filter was read

- "The player card filter" was read as the search bar, and the filter's button was named "Filter".
- The slider and its text fields were put in a window that the button opens.
- A recording that the filter hides was drafted to stay held, as with the search bar.

#### Not done

- Nothing was built for Requirements 521 to 546 and 548 to 565.
- crapper, dryer and mutator were not run for the change of one line in `parse`.
- Whether the game records a cheat code typed in a match without cheats enabled was not found out.

#### Questions

1. **Where the button stands.** Is "the player card filter" the search bar, and is "Filter" the button's text?
2. **Window or row.** Does the button open a window with the slider, or do the slider and its text fields
   appear in the main window?
3. **The slider's scale.** From 0 to 100 hours in even steps, a game of 30 minutes is half a hundredth of the
   slider's width. Should the scale be uneven, with more room for short games? Proposal: yes.
4. **The filter and the rest of the window.** Should the footer bar, the averages panel, the arrow keys and the
   selected recording follow the filter as they follow the search bar, by Requirements 450 to 453? Proposal: yes.
5. **Minimum over maximum.** What happens when the minimum is set above the maximum? Proposal: the other value
   is moved along with it.
6. **Text that is no game length.** What does a text field do with such a text? Proposal: keep the value it had.
7. **Kept between runs.** Should the two values be saved with the settings, or start anew each time, as drafted?

### 12:49:31: "Export raw text", the game length filter and the outcome from ageofempires.com built

#### What changed

- **Why.** Requirements 517 to 565 were added to `REQUIREMENTS.md`, and `draft_REQUIREMENTS.md` was taken away.
  Requirements 517 to 520 and 547 were built before; 521 to 546 and 548 to 565 were built now.
- **Answers.** Of the questions of
  [requirements drafted for exporting a recording as readable text](#112846-requirements-drafted-for-exporting-a-recording-as-readable-text),
  of [a cheat code heeded only in a match with cheats enabled, and a game length filter drafted](#113530-a-cheat-code-heeded-only-in-a-match-with-cheats-enabled-and-a-game-length-filter-drafted)
  and of
  [the outcome drafted to come first from ageofempires.com, then from resignations](#021327-the-outcome-drafted-to-come-first-from-ageofempirescom-then-from-resignations):
  none was answered; the requirements were adopted as drafted, and each proposal was carried out. They are asked
  again below where they still matter.
- **Body.** `src/parse/body.rs` now reads the body as `Operation`s: `operation` gives one, `Body::take` gathers
  what `parse` needs, and `operations` gives them all, with the 32 bytes before the first. `cheat_code` names a
  cheat code from `WINNING_CHEAT_CODES`, which replaces `victor`.
- **"Export raw text" (525 to 546).** `raw_text` in the new `src/raw/listing.rs` writes the part "Header", from
  `match_rows` and the new `player_values` of `src/export.rs`, and the part "Body", one line an operation.
  `kind_name` in the new `src/raw/kinds.rs` names 48 kinds of action after aoc-mgz. `Collection::raw_export`
  gives the name to propose and `RawExport::save` writes the file. An `Item` of the "File" menu has `enabled`.
- **Game length filter (548 to 565).** `LengthFilter` in the new `src/table/length_filter.rs` is held by
  `Collection::length`, and `Collection::shows` asks it. The new `src/gui/filters/length_window.rs` draws the
  "Filter" window: a text field, a slider with two knobs, a text field. `search_row` in `window.rs` draws the
  search bar and the button.
- **Outcome from ageofempires.com (521 to 524).** `decide_by_site` in the new
  `src/fetch/results/match_result.rs` asks `GetMatchDetail` and gives each player listed with "Win" or "Loss"
  that outcome. `keep` in `fetching.rs` asks for the match fetched; `load_decided`, which `parsing` in
  `src/gui/loader.rs` now uses, asks for the number in a name like `AgeIIDE_Replay_7.aoe2record`. `match_id`
  moved there from `src/report/text.rs`.
- **Recorded winner.** `Recording` has a new field `recorded_winner`, set by `parse` alone. `has_winner` and
  `winner` go by it, and `chosen` in `src/averages.rs` counts a win rate only over recordings that have one.
- **Tests.** 486, up from 441: Tests 440 to 484 are new, and the two maintainability tests are now Tests 485 and
  486. The new files are `tests/raw/raw_menu.rs`, `tests/raw/raw_text.rs`, `tests/filter/filter_by_length.rs`
  and `tests/outcome/site_outcome.rs`. `tests/fetch/server.rs` answers `GetMatchDetail`, with no result unless
  a test sets `detail`.
- **Checked.** `cargo test`: 482 passed, 4 ignored; `cargo test -- --ignored`: 4 passed; `cargo clippy
  --all-targets`: no warning; `check-rules.sh`: all checks passed. Tests 483 and 484 failed before
  `recorded_winner` was added. The real recordings were read by a program outside the project: the raw text of
  "SP Replay ... 222113" has 203 lines and names the cheat code "i r winner"; for
  `AgeIIDE_Replay_527787923.aoe2record` ageofempires.com gave "Won" to profile ID 6434334 and "Lost" to the
  opponent, and for 527784158, which has no result there, both stayed "N/A". crapper, on `src/`: the highest
  score is 9.0 (`Window::choose`), the highest of the new code 8.1 (`operation`) and 7.1 (`Listed::outcome`);
  `export_raw` in `window.rs` scored 12.0 and was split into `save_raw` and `RawExport::save`, and crapper was
  not run again after that. dryer: no duplicate found.
- **Documents.** `TESTS.md`: Tests 440 to 486. `MAINTAINER.md`: the new files and test folders, the game length
  filter, the outcome from ageofempires.com, the new chapter "The raw text of a recording", and the cheat codes
  among the actions. `TERMINOLOGY.md`: site result, raw text, game length filter. `DECISIONS.md`.

#### How the requirements were read

- **Recorded winner and site result.** Requirements 32, 88, 97, 161 to 164 and 173 speak of the recorded winner.
  A site result changes a player's outcome only: "Outcome" and the player table show it, while "Winner",
  "Drop/Disconnect", the win rate and the "Disconnect abuse" report go by the recorded winner as before. So the
  20 recordings of profile ID 6434334 show "Victory" and still "Yes" under "Drop/Disconnect".
- **Requirement 521.** A player whom ageofempires.com does not list, such as a computer player, keeps the outcome
  that the recording gave.
- **Requirement 522.** A winning cheat code still comes before resignations, by Requirements 517 to 520.
- **Requirement 524.** A file with another name is not asked about. A file opened costs one request, each time
  it is opened; nothing is saved beside it. When ageofempires.com gives no answer, nothing is shown.
- **Requirements 531 and 532.** A row is written as "label: value", a player as "Player: " and the values of
  the player table, team first, with " | " between them.
- **Requirement 535.** Before the operations stands one line, "Start of the body: ", with the 32 bytes that are
  no operation. A sync with a checksum gives the checksum's bytes after its milliseconds.
- **Requirement 551.** It has no test of its own: Tests 465 and 466 drag each knob.
- **Requirements 554 and 555.** The slider's scale is uneven, the place on it raised to the fourth power.
- **Requirements 563 and 564.** A game length is compared in whole seconds, as it is shown. The footer bar, the
  averages panel and the arrow keys follow the filter as they follow the search bar; the footer bar's count
  "shown/held" still appears only while the search bar holds a text.
- **Requirements 558 and 559.** A text that is no game length leaves the value as it was. A minimum above the
  maximum takes the maximum along, and the other way round.

#### Not done

- The program was not tried by hand: no window was opened and no file dialog was seen. Only the tests ran.
- mutator was not run: its last run filled the drive.
- No test was broken on purpose to see it fail, save Tests 483 and 484; the others were written before the code
  and could not be built without it.
- The lobby name is not in the raw text: the program does not read it.
- The values of the game length filter are not kept between runs.
- The build folder outside the project, about 16 GB, was left where it is.

#### Questions

1. **Recorded winner and site result.** Should "Winner", "Drop/Disconnect", the win rate and the "Disconnect
   abuse" report go by the site result too? They go by the recorded winner now, as their requirements say.
   Proposal: let "Winner" and the win rate follow the outcome, and leave the other two.
2. **Requests when opening.** Opening 500 files named as replays asks ageofempires.com 500 times, with no wait
   between. Should the result be saved beside the recording, and should a refusal (HTTP 429) be shown?
3. **The slider's scale.** Is the uneven scale wanted, or even steps from 0 to 100 hours?
4. **The footer bar.** Should it show "shown/held" while the game length filter hides a recording?
5. **The filter between runs.** Should the two game lengths be saved with the settings?
6. **Lobby name and checksums in the raw text.** Should the lobby name be read and written, and should the
   checksum's 360 bytes stay on the line of a sync?
7. **Build folder.** May the tests go on being built outside the project's folder?

### 13:22:39: "Drop/Disconnect" drafted to go by ageofempires.com

#### What changed

- **Decided.** A drop or disconnect is no longer told by the lack of a resignation. A match is a disconnect when
  ageofempires.com has registered neither an outcome nor a change of rating for it.
- **Found.** `GetMatchDetail` of api.ageofempires.com was asked for three matches of profile ID 6434334. For
  527787923 it answered "Win" and "Loss" for the two players. For 527784158 and 527783860, the two matches for
  which data.aoe2companion.com gives no result and a change of rating of 0, it answered HTTP 204 with nothing.
  Its field `elo` was empty for every player, so it gives no change of rating; `GetMatchList` listed 10 matches,
  with "Win" or "Loss" and no rating, and neither of the two matches. Of the 20 recordings fetched for that
  profile ID, 18 would so be "No" and 2 "Yes".
- **Drafts.** `documentation/draft_REQUIREMENTS.md` was made anew, with Requirements 566 to 570.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.

#### How the decision was read

- "No outcome nor change of rating registered" was read as: ageofempires.com gives no result for the match. Its
  answers hold no change of rating to look at.
- A recording whose match is not known, as a single-player game or a file not named as a replay, cannot be
  asked about; "N/A" was drafted for it.

#### Not done

- Nothing was built. The program still tells "Drop/Disconnect" by the recorded winner, as Requirement 32 says.
- Requirements 32, 88, 97, 161 to 164, 173 and 321 speak of the recorded winner; only 32 and 173 have a draft
  that would replace them.

#### Questions

1. **Change of rating.** ageofempires.com's answers hold no change of rating; data.aoe2companion.com gives one.
   Is "no result on ageofempires.com" enough, as drafted, or is the change of rating to be asked for elsewhere?
2. **A match that is not known.** Is "N/A" right for a recording that names no match, or should such a
   recording go on being told by its recorded winner?
3. **The report.** With Requirement 570, a "Disconnect abuse" report for profile ID 6434334 would hold 2 of the
   20 matches, not 20. Is that meant?
4. **The other requirements.** Should "Winner" (161 to 164), the win rate (88) and the tooltip of Requirement 321
   also leave the recorded winner for the result of ageofempires.com?
5. **Build.** Should Requirements 566 to 570 be built as drafted?

### 13:24:44: three answers of ageofempires.com told apart

#### What changed

- **Why.** It was asked whether HTTP 204 says that a match exists, or is also the answer for a match that does
  not.
- **Found.** `GetMatchDetail` was asked for 16 match IDs. A match with a result, 527787923 and 527787922, gave
  HTTP 200 with the players and "Win" or "Loss". A match ID that names no match, 0, 1, 123456 and 999999999,
  gave HTTP 200 with the text `null`. The two matches of profile ID 6434334 with no result, 527784158 and
  527783860, gave HTTP 204 with nothing, each time they were asked and for either player's profile ID. Eight
  IDs next to the three matches also gave `null`. So 204 is not the answer for a match that does not exist.
- **Drafts.** Requirements 566 and 568 of `draft_REQUIREMENTS.md` fit as they stand: no result is the answer
  204, and a match that is not known is the answer `null`.
- **Documents.** None but this section.

#### Not done

- Nothing was built. `decide_by_site` treats 204 and `null` alike, as no result; a build of Requirements 566 to
  569 would have to tell them apart.
- What 204 means is known from two matches only, and what the IDs next to them are is not known: they may be
  matches of another kind, which ageofempires.com answers with `null` too.

### 13:26:49: a disconnect is the answer HTTP 204 of ageofempires.com

#### What changed

- **Decided.** "Drop/Disconnect" goes by the answer of ageofempires.com for the match: HTTP 204 with no content
  is "Yes"; HTTP 200 with the text `null` is "N/A"; HTTP 200 with a result, "Win" or "Loss", is "No".
- **Answers.** Of the questions of
  ["Drop/Disconnect" drafted to go by ageofempires.com](#132239-dropdisconnect-drafted-to-go-by-ageofempirescom):
  no change of rating is asked for (1). Questions 2 to 5 are still open.
- **Drafts.** `draft_REQUIREMENTS.md` was written anew: Requirements 566 to 568 name the three answers, 569 and
  570 are "N/A" for a recording that names no match and for any other answer or none, and 571 is the report,
  which was 570 before.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.

#### Not done

- Nothing was built. The program still tells "Drop/Disconnect" by the recorded winner, as Requirement 32 says.

#### Questions

1. **A recording that names no match, and no answer.** Requirements 569 and 570 were drafted as "N/A" and not
   decided. Are they right?
2. **Build.** Should Requirements 566 to 571 be built as drafted?

## 2026-12-17

### 16:33:36: a menu of a recording and a report "Chat messages" drafted

#### What changed

- **Why.** Two features were asked for as drafts: a menu shown by right-clicking a match in the recording list,
  with "Open containing folder", "View match in ageofempires.com", "View match in aoe2insights.com" and "View
  match in aoe2companion.com"; and a new choice of report, "Chat messages", that lists the reported player's chat
  messages from every match with chat, each with a checkbox, and quotes the ticked ones with their matches.
- **Drafts.** Requirements 572 to 583, the menu, and 584 to 600, the report, were added to
  `draft_REQUIREMENTS.md`. Requirement 584 would replace Requirement 167.
- **Documents.** `draft_REQUIREMENTS.md`.

#### How the request was read

- "Open containing folder" opens the folder and selects the file in it (579), as such an item does in Windows.
- The three "View match in" items need a match ID, so they are disabled without one (583).
- "Chat log of the reported player" was read as the chat messages that the reported player sent, not those of
  the other players of the same matches (585).
- The checkboxes start unticked (592), the messages are grouped by match, oldest first (586 to 588), and a ticked
  message is quoted under its match's line (598). The report's subject is "Chat messages", by Requirement 180.
- A report for "Chat messages" has no least number of matches (599), as a report for "Custom" has none.
- Requirement 297 already gives the three "View match in" items the icon "external.ico".

#### Not done

- Nothing was built.
- The addresses of a match's page on the three sites were not looked up; they are left out of the drafts.

#### Questions

1. **Whose messages.** Should "Chat messages" list only the reported player's messages, as drafted, or every
   message of the matches in which the reported player chatted, so that the others' messages give context?
   Proposal: as drafted, with the others' messages perhaps shown greyed and without a checkbox.
2. **Which matches.** Should the report take every recording held, as drafted, or only ranked matches, as
   "Disconnect abuse" does (Requirement 312)?
3. **Subject.** Is "Subject: Chat messages" right, or should the subject name the offence, such as "Abusive
   chat"?
4. **Kind of message.** Should a quoted message say whether it was sent to all, to the team or to one player, as
   the detail pane does (Requirement 73)? Proposal: yes, as "hh:mm:ss [All] "text"".
5. **Disabled items.** Should "View match in" be disabled without a match ID, as drafted, or hidden?
6. **Build.** Should Requirements 572 to 600 be built as drafted?

### 16:46:00: the report "Chat messages" redrafted with the answers

#### What changed

- **Answers.** Of the questions of
  [a menu of a recording and a report "Chat messages" drafted](#163336-a-menu-of-a-recording-and-a-report-chat-messages-drafted):
  the reported player's messages are listed with a checkbox, and the other players' messages of the same matches
  are shown in grey with none (1); every recording held is taken, not only ranked matches (2); the subject is
  "Inappropriate chat messages" (3); a quoted message says whether it was sent to all, to the team or to one
  player (4); the "View match in" items are disabled without a match ID (5); Requirements 572 to 608 are not to
  be built yet (6).
- **Drafts.** In `draft_REQUIREMENTS.md`, Requirement 598 quotes a message as 'hh:mm:ss [k] "text"', and
  Requirements 601 to 608 were added: k (601), the kind of message in the report window (602), the other
  players' messages in grey with no checkbox (603 to 606), and the subject (607, 608).
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.

#### How the answers were read

- The answer "y" to question 1 was read as the proposal: the reported player's messages as drafted, and the
  others' messages shown in grey with no checkbox. Requirements 603 to 606 hold the second part.
- The choice in the report window stays "Chat messages"; only the subject is "Inappropriate chat messages".

#### Not done

- Nothing was built.

## 2026-12-18

### 12:30:29: "Drop/Disconnect" by ageofempires.com, the menu of a recording and the report "Chat messages" built

#### What changed

- **Why.** Requirements 566 to 608 were added to `REQUIREMENTS.md`, Requirement 167 was rescinded for 584, and
  `draft_REQUIREMENTS.md` was taken away. All of them were built.
- **Answers.** Of the questions of
  [a disconnect is the answer HTTP 204 of ageofempires.com](#132649-a-disconnect-is-the-answer-http-204-of-ageofempirescom):
  Requirements 569 and 570 were adopted as drafted (1), and the requirements were to be built (2).
- **"Drop/Disconnect" (566 to 571).** `Recording` has a new field `dropped`. `status_failure` in
  `src/fetch/http.rs` turns HTTP 204 into the new `Failure::NoContent`, and `dropped` in
  `src/fetch/results/match_result.rs` reads the answer of `GetMatchDetail`: no content is `Some(true)`, a result
  `Some(false)`, anything else `None`. `dropped` in `src/table/columns.rs` shows "Yes", "No" or "N/A", the last
  with the icon `not_available.png`. `Violation::DisconnectAbuse` takes ranked matches whose `dropped` is
  `Some(true)`.
- **The menu of a recording (572 to 583).** The new `src/fetch/results/match_pages.rs` holds `Site`, with the
  item and the page of each of the three sites, and `reveal`, the command that shows a file in its folder. The
  new `src/gui/menus/row_menu.rs` draws the menu; `row` in `src/gui/list.rs` gives it to every cell of a row.
  `Table` has the external icon, which `Window::central` makes when it is first needed.
- **The report "Chat messages" (584 to 608).** `Violation::ChatMessages` stands before `Custom`. `Held` has a
  new field `quoted`, the places of the quoted chat messages in `Recording::chat`. The new
  `src/report/chat_log.rs` holds `chat_log`, the groups and lines to show, and `quotes`, the quoted lines of a
  match; `chat_messages` in `src/report/text.rs` writes the body. The new `src/gui/reporting/chat_list.rs`
  draws the list in the report window and keeps the ticks in `Quoted`; `report::show` takes an `About` with
  the recordings held and the selected player.
- **Tests.** 520, up from 486. Tests 485 to 489 are new in `tests/outcome/site_outcome.rs`, Tests 490 to 499 in
  the new `tests/menu/recording_menu.rs`, Tests 500 to 518 in the new `tests/report/chat_report.rs`; the two
  maintainability tests are now Tests 519 and 520. Test 97 now checks "N/A" for a recording that names no match
  (Requirement 569), Test 173 Requirement 571, and Tests 15, 301 and 302 expect the new values. The helpers of
  `report_player.rs`, `report_steps.rs` and Test 214 mark their recordings as dropped. The window driver has
  `right_click`.
- **Checked.** `cargo test`: 516 passed, 4 ignored; `cargo test -- --ignored`: 4 passed; `cargo clippy
  --all-targets`: no warning; `check-rules.sh`: all checks passed. Tests 485 to 489 could not be built before
  the code. With one line broken on purpose, Test 486 failed (no content read as "N/A"), Test 497 (another
  address) and Test 507 (every match shown); each breakage was undone. The program's own HTTP code was run
  against ageofempires.com for four match IDs of profile ID 6434334: 527784158 and 527783860 gave
  `NoContent`, 527787923 a result, 999999999 `null`. The page of a match was looked up: the script of
  ageofempires.com links to `/stats/match-details/?matchId=...&profileId=...&game=...`, which answered 200;
  `https://www.aoe2companion.com/matches/527787923` answered 200 and two other forms 404; aoe2insights.com
  refused the request with 403, and a web search listed its pages as `https://www.aoe2insights.com/match/<n>/`.
  crapper, on `src/`: the highest score was 20.0, `group` in `chat_list.rs`, which no test ran; Test 518 was
  added, which draws the list and clicks a message, and crapper, run again on that file, gave `group` 4.0. The
  next highest is 9.0 (`Window::choose`), and of the new
  code 8.0 (`Violation::broken_by`). dryer: no duplicate found.
- **Documents.** `TESTS.md`: Tests 485 to 520, the changed Tests 15, 97, 173, 301 and 302, and the lines of every
  test in a changed file. `MAINTAINER.md`: the new files and folders, the table of answers and "Drop/Disconnect",
  the menu of a recording, the chat list of the report window, the diagram. `TERMINOLOGY.md`: Drop/Disconnect,
  Disconnect abuse and report subject changed; menu of a recording, Chat messages and quote added.
  `DECISIONS.md`.
- **Replaced.** "A site result is no recorded winner" of
  [12:49:31](#124931-export-raw-text-the-game-length-filter-and-the-outcome-from-ageofempirescom-built) no
  longer holds for "Drop/Disconnect" and the "Disconnect abuse" report; it still holds for "Winner" and the
  win rate.

#### How the requirements were read

- **Requirements 32 and 173.** `REQUIREMENTS.md` says that 566 to 570 "would replace" 32, and 571 173; neither
  is marked as rescinded. They were taken as replaced.
- **Requirement 321.** The tooltip of "Disconnect abuse" still speaks of "no recorded winner", as it is written.
- **Requirement 567.** A result is at least one player listed with "Win" or "Loss".
- **Requirements 569 and 570.** A recording is asked about only when it is fetched or its file is named
  `AgeIIDE_Replay_<number>.aoe2record`, and has a player with a profile ID. Any other recording is "N/A", so a
  recording opened from the savegame folder, named "MP Replay ...", is always "N/A". An answer of HTTP 200 that
  is empty, or lists players without a result, is "another answer".
- **Requirement 571.** With Requirement 312, a match is taken when it is ranked and its "Drop/Disconnect" is
  "Yes".
- **Requirements 578 and 579.** One command, `explorer /select,` with the file's path, does both.
- **Requirement 580.** The page of ageofempires.com needs a profile ID: that of the first player of the
  recording who is no computer player is given. With none, the address has no profile ID.
- **Requirement 583.** A disabled item is still shown. Its tooltip is the same as when enabled.
- **Requirements 585 and 603.** A match is listed when the selected player sent at least one chat message in
  it; then every chat message of the match is listed, in the order sent. A chat message is the selected
  player's when its sender has the name that the player has in that recording.
- **Requirements 589, 590, 602 and 604.** Every line is written as the detail pane writes a chat message, as
  "[00:00:01] Alice (All): gg".
- **Requirement 592.** The ticks are cleared when the report window closes.
- **Requirement 596.** n is the number of quoted chat messages over all matches; with one it still reads "1 chat
  messages". With several zip files they are named as in the other reports.
- **Requirement 598.** A quote is not indented.
- **Requirement 605.** Grey is egui's weak text colour.
- **Tooltips.** By Requirement 310 the items of the menu and the checkboxes have tooltips: "Show the recording's
  file in its folder.", "Open the match's page in the web browser." and "Quote this chat message in the report."

#### Not done

- The program was not tried by hand: no menu was seen opening a folder or a page, and the report window was not
  seen with its chat list. Only the tests ran.
- No test draws the report window itself, as reaching it needs a selected player with a profile ID, whose Steam
  ID the window then looks up on the network. Requirements 592 and 605 have no test, and Requirement 583 is
  tested by the page being none, not by the item drawn disabled.
- mutator was not run.
- crapper's coverage build grew `target/` from 9.5 GB to 21 GB; it was left where it is. The file
  `examples/probe.rs`, written for the check against ageofempires.com, was moved to `deletion/`.

#### Questions

1. **Requirements 32 and 173.** Are they rescinded, as they were taken to be? They are still written as before.
2. **The tooltip of "Disconnect abuse".** Requirement 321 still says "with no recorded winner". Should it say
   something like "Report every ranked match found that ageofempires.com has no result for in which the reported
   player played."?
3. **Recordings of the savegame folder.** They name no match, so their "Drop/Disconnect" is always "N/A". Is
   that meant, or should the match of such a recording be looked for, as by its date played in the match list?
4. **"Winner" and the win rate.** They still go by the recorded winner (Requirements 88 and 161 to 164), so a
   match can show "Victory", "No" under "Drop/Disconnect" and "N/A" as "Winner". Should they follow the site
   result? Proposal: yes.
5. **Requests when opening.** Every file named as a replay still costs one request each time it is opened, with
   no wait and no message when ageofempires.com refuses. Should the answer be saved, and a refusal shown?
6. **Matches listed in the chat list.** Should a match in which only the other players chatted be listed too?
   Proposal: no, as built.

## 2026-12-19

### 22:02:48: coverage build output moved to deletion

#### What changed

- **Why.** A cleanup of unused and unimportant files was ordered, `temp/` left out.
- **Moved.** `target/llvm-cov-target` (8.9 GB) and `target/coverage`, both left by crapper's coverage build, are
  now in `deletion/coverage_build_2026-12-19/`. `target/` went from 21 GB to 12 GB.
- **Looked at and kept.** No file of `src/` is outside the module tree, every test file is named in `Cargo.toml`
  or used as a module, and every picture in `assets/` is embedded by `build/resources.rs` or named in the code.
  `target/debug`, `target/release` and `target/tmp` are used by the builds and the tests.
- **Checked.** No test was run; no file that Git follows was moved.

#### Not done

- Nothing was deleted, so no disk space is free until `deletion/` is emptied by a human.

#### Questions

1. **`.metrics/mutate`.** Mutator's results there are from 2026-12-06 and name modules that no longer exist.
   Whether mutator reads them again is not known. Should they be moved to `deletion/` too?

## 2026-12-20

### 13:12:12: old mutator results moved to deletion

#### What changed

- **Answers.** Of the question of 22:02:48, in
  [coverage build output moved to deletion](#220248-coverage-build-output-moved-to-deletion): the old results of
  mutator are moved as well (1).
- **Moved.** `.metrics/mutate` is now in `deletion/mutator_results_2026-12-06/`. `.metrics/` keeps `crap.edn` and
  `dry.edn`.
- **Checked.** No test was run; Git ignores `.metrics/`, so no file that Git follows was moved.
- **Documents.** `DECISIONS.md`.

### 13:18:02: draft requirements for loading at startup, no folder "downloads" and a column "Match ID"

#### What changed

- **Drafts.** `documentation/draft_REQUIREMENTS.md` was made again, with drafts 609 to 626: the recordings of the
  savegame folder loaded when the application starts, with a checkbox "Open local recs on app startup" in the
  "Global" tab (609 to 615); no folder "downloads", so no "Previous downloads" in "Open" and no "Downloads" in
  "Save fetched recordings in", which starts as "Local" (616 to 622); a column "Match ID" (623 to 626).
- **Checked.** `check-rules.sh` passed. No code was changed and no test was run.

#### Not done

- Nothing of the drafts was built.

#### Questions

1. **The drafts.** Eleven questions stand at the end of `draft_REQUIREMENTS.md`: which recordings are loaded at
   startup, requests to ageofempires.com at startup, a missing savegame folder, the header of the checkbox, files
   already in "downloads", the reading of "Custom" and "Explore...", several savegame folders, and the heading,
   place, empty value and first showing of "Match ID".

### 13:20:49: draft requirements for a report without zip files

#### What changed

- **Drafts.** `documentation/draft_REQUIREMENTS.md` gained drafts 627 to 634: a checkbox "Skip compression when
  possible" in the report window, unticked at first, with which a report of 5 or fewer matches included holds
  the recordings themselves and no zip file.
- **Checked.** `check-rules.sh` passed. No code was changed and no test was run.

#### Not done

- Nothing of the drafts was built.

#### Questions

1. **The drafts.** Questions 12 to 16 at the end of `draft_REQUIREMENTS.md`: the sentence of "report.txt" that
   names the zip files, the progress line, whether the choice is kept between runs, a size limit for a recording
   on its own, and the names of the files.
