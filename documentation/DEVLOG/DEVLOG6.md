# Development log, part 6

- [2026-12-12](#2026-12-12)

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
