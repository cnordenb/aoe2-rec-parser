# Development log, part 5

- [2026-12-12](#2026-12-12)

Part 5 of the development log. It follows [part 4](DEVLOG4.md) and goes on in [part 6](DEVLOG6.md). The decisions
made in the log are listed in [DECISIONS.md](../DECISIONS.md).

## 2026-12-12

### 11:57:25: requirements drafted for the match fetch delay

#### What changed

- **Why.** Four new requirements were given: a delay of 1 to 5 seconds between each match fetch, set in the options;
  a checkbox for it; the checkbox off by default; a slider for the delay while it is on.
- **Requirements drafted.** `documentation/draft_REQUIREMENTS.md`, new, holds Requirements 323 to 339, to be copied
  into `REQUIREMENTS.md`. The four were split so that each is one thing (Rule 27), and the rest came from an
  interview of ten questions:
  - the checkbox says "Wait between each match fetch" and stands directly after the checkbox of Requirement 263;
  - the slider is shown only while the checkbox is ticked, directly after it, and shows its value followed by
    "seconds";
  - the match fetch delay is a whole number of seconds, 1 when none has been saved;
  - it is waited between matches only: after the last request for one match, fetched or not, and before the first
    for the next; not before the first match, after the last, or for the match list or the win streak;
  - it holds for "Fetch" and "Current win streak" alike;
  - it is not waited before the next match when a retry wait was waited for the match before;
  - during it the application keeps showing "Fetching n/m";
  - a change of the checkbox or the slider during a fetch holds at once, from that fetch's next match.
- **Left to requirements that exist.** That the checkbox and the delay are kept between runs is Requirement 19; that
  "Cancel Fetch" stops a fetch during the delay is Requirement 272. Neither was drafted again.
- **Tests.** 249, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `draft_REQUIREMENTS.md`, new. `TERMINOLOGY.md`: match fetch delay. `DECISIONS.md`.

#### Not done

- Nothing was built: the match fetch delay is only drafted.
- The drafts are not in `REQUIREMENTS.md`, which only the chief developer changes (Rule 2).

#### Questions

1. **"1 seconds".** Requirement 333 as drafted has the slider show "1 seconds" at its lowest value. Should it show
   "1 second" there? Proposed: yes, with a requirement of its own for the value 1.
2. **A retry wait and the next match.** Requirement 336 was read so: a match for which any retry wait was waited is
   followed by the next match with no match fetch delay, however long ago that retry wait ended. Is that the reading
   meant? Proposed: yes.

### 12:20:48: requirements drafted for recordings shown as they are fetched

#### What changed

- **Why.** A new requirement was given: instead of waiting until the whole fetch is over, each match will appear in
  the recording list as soon as it is fetched, so that at "Fetching 3/43" three are already seen.
- **Requirements drafted.** `draft_REQUIREMENTS.md` now also holds Requirements 340 to 345, under "Recordings shown
  as they are fetched". Requirement 340 is the one given; the rest came from an interview of four questions:
  - with "replace", the recordings held before are removed when the first recording of the fetch is shown, and a
    fetch that fetches none keeps them, as Requirement 11 does for a drop;
  - the player of the profile ID becomes the selected player with the first recording, not when the fetch ends;
  - a new recording stands where the sort of the recording list puts it;
  - the message of Requirement 99, on matches with no recording, is still shown when the fetch ends.
- **Left to requirements that exist.** The averages panel follows the recordings held (Requirements 77 to 87), so it
  changes as recordings arrive; nothing was drafted for it.
- **Tests.** 249, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing was built.
- The questions of 11:57:25, in
  [requirements drafted for the match fetch delay](#115725-requirements-drafted-for-the-match-fetch-delay), are
  still open.

#### Questions

1. **Requirement 158 and a fetch with a first recording but a later failure.** Requirements 158 and 228 together
   already select the player whether the fetch succeeds or fails, so Requirement 343 only moves the moment earlier.
   Should Requirement 262, no selected player when a fetch starts, stay as it is? Proposed: yes.
2. **The limit of 500.** With "add", a fetch may reach the limit of Requirement 6 partway. It was read that
   Requirements 7 and 8 hold as now, the warning shown when the fetch ends. Is that meant? Proposed: yes.

### 13:04:10: the taunts worded as the game words them

#### What changed

- **Why.** The texts of the taunts were found to be incorrect: they followed steamah.com, not the game.
- **The table.** `TAUNTS` in `src/names/taunts.rs` now holds, for taunts 1 to 105, the strings 11400 to 11504 of
  the game's own `resources/en/strings/key-value/key-value-strings-utf8.txt`, lines 3796 to 3900, copied unchanged
  by a script. Taunt 14 was "Start the Game Already" and is now "Start the game"; taunt 11 was "Hahahahahah" and is
  now "Laugh"; taunt 30 was "WOLOLO" and is now "Wololo". The table still has 105 texts.
- **Tests.** 249, unchanged. Test 65 now expects `14 (Start the game)`.
- **Checked.** Test 65 was changed first and failed against the old table, showing "14 (Start the Game Already)";
  with the new table all 246 tests passed, and the 3 for the real recordings passed with `--ignored`. clippy found
  nothing. `bash .github/scripts/check-rules.sh` passed.
- **Replaced.** That taunts follow steamah.com, decided at 02:41:39 on 2026-12-06 in
  [every requirement built](DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat).
- **Documents.** `TESTS.md`: the expectation of Test 65. `TERMINOLOGY.md`: the example of taunt. `DECISIONS.md`.

#### Not done

- crapper, dryer and mutator were not run: only a table of texts changed, and no function.
- The texts were read from one installation of the game, in English; no other version of the file was compared.
- The window was not opened by hand to look at a taunt in the chat.

### 14:27:00: the match fetch delay built, and recordings shown as they are fetched

#### What changed

- **Why.** Requirements 323 to 345 were found in `REQUIREMENTS.md`, as drafted, and `draft_REQUIREMENTS.md` was
  gone; they were to be built.
- **What a fetch tells.** `fetch` and `fetch_streak` no longer take a function for `Progress` alone but a `Tell`,
  which is told a `Told`: `Progress`, `Before(index)` before the first request for each match, or `Fetched`, an
  `Arrived` holding the recording just fetched, the profile ID's player and whether the limit of 500 applies. The
  `Batch` returned is as before, with every recording in it.
- **Recordings shown as they are fetched** (Requirements 340 to 345). `Collection` in `src/load.rs` has a state,
  `Arrival`: idle, awaited or shown. `start_fetch` now takes the mode and awaits; `arrive` places one recording;
  the first one placed removes the recordings held before, with "replace", and selects the player; `insert` puts
  each where the sort puts it and moves the selected row's index with it. `take`, at the end of a fetch, takes only
  the errors, the warnings and the win streak, as the recordings have arrived; a batch never started, such as a drop,
  is placed in one go by the same functions. `Loader::poll` in `src/gui/loader.rs` hands each `Arrived` to
  `Collection::arrive`.
- **The match fetch delay** (Requirements 323 to 339). `FetchDelay` in `src/fetch/count.rs` is 1 to 5, at first 1.
  `Options` has `delay_on` and `fetch_delay`, drawn after the retry checkbox as the checkbox "Wait between each
  match fetch" and, while ticked, a slider with the suffix " seconds". `Window::pace` hands `Options::delay` to the
  running `Loader` on every frame, as `Signals::delay`, so a change holds from the next match. On `Told::Before`,
  `paced` in `src/gui/dialogs/profile.rs` sleeps, a tenth of a second at a time so that "Cancel Fetch" ends it, and
  passes nothing on, so "Fetching n/m" stays. `Pacing` in `src/fetch/http.rs` gives 0 seconds before the first
  match and after a match that had a retry wait.
- **One bounded number.** `FetchCount` and `FetchDelay` are both a `Bounded`, with its least, most and first value
  in its type; `FetchCount` works as before.
- **The icons' folder.** `assets/aoe2-rec-parser.ico` and `assets/external.ico` were found moved to
  `assets/icons/`, and the project did not build. `build/resources.rs` and `src/gui/dialogs/icons.rs` now read
  them there.
- **Tests.** 267, up from 249. Tests 248 to 253, in `tests/gui/window_drawn.rs`, click the Options window. Tests
  254 to 259, in the new `tests/fetch/arriving.rs`, Cargo target "rows_arriving", and Tests 260 to 265, in the new
  `tests/fetch/delayed.rs`, target "rows_delayed", run fetches against the made-up server. The rule tests are
  renumbered from 248 and 249 to 266 and 267. `on_streak` moved from `tests/fetch/win_streak.rs` to
  `tests/fetch/server.rs`, which also got `said`; Test 114 gives `start_fetch` a mode.
- **Checked.** The new tests were written first and did not build. All 264 tests that run without the real recordings
  passed, and the 3 for them with `--ignored`. clippy found nothing. Eight breakages were made and undone, each
  caught: recordings not told (Tests 254 to 257 and 259), the retry not noted (265), a delay before the first match
  (263 to 265), an arrival put last (258), a recording held twice at the end (255, 256), "replace" keeping the old
  (92), the slider always shown (252), no checkbox (248, 250, 251, 253). crapper: no function of 343 at 10 or more,
  the highest `parse::body::operation` at 9.1, `Collection::take` at 9.0. dryer: no duplicates. mutator, on the 11
  sites of `Pacing`, `place`, `begin` and `insert`: 11 killed, none survived.
  `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `TESTS.md`: Tests 248 to 267, and the lines of Tests 160 to 168 and 233 to 247. `MAINTAINER.md`:
  what a fetch tells, how recordings arrive, the match fetch delay, the two new test files, `assets/icons/`.
  `DECISIONS.md`.

#### How the requirements were read

- **Requirement 333.** The slider shows its value and then " seconds", so "1 seconds" at its lowest: question 1 of
  11:57:25 is still open.
- **Requirements 7 and 8 during a fetch.** A recording that arrives beyond the limit of 500 is named in the warning
  at once, not when the fetch ends as was proposed in question 2 of 12:20:48; that was simpler, and Requirement 8
  gives no time.
- **Messages cleared when a fetch starts.** The errors and the warning of skipped files of the load before are now
  removed when a fetch starts, not when it ends.
- **The selected row.** A row selected during a fetch stays selected when the fetch ends, unless "replace" removed
  it at the first arrival. After dropped files the selection is cleared as before.
- **Equal rows.** A recording that sorts equal to others is placed after them. Before, a batch added to a list
  sorted downwards turned the order of its equal rows round.

#### Not done

- The window was not tried by hand, and no fetch was made over the network: the pause itself (`paced`, `paused`),
  `Window::pace` reaching a running fetch and the job of `fetching` are not run by any test.
- No test for Requirement 331, which the type of `FetchDelay` keeps, nor for Requirements 337 to 339, which need a
  running fetch in the window.
- mutator was run only on the 11 sites named, not on the whole change.
- The new folders `assets/civs/`, `assets/maps/` and `assets/ui/`, found beside the icons, were left alone; nothing
  reads them.
- The four questions of 11:57:25 and 12:20:48 are still open.

#### Questions

1. **The warning of skipped files.** It now grows during a fetch, as said above. Should it wait for the end of the
   fetch instead? Proposed: no.

### 14:28:34: the rule check fails on the new folders of assets

#### What changed

- **Corrects.** The section of 14:27:00,
  [the match fetch delay built, and recordings shown as they are fetched](#142700-the-match-fetch-delay-built-and-recordings-shown-as-they-are-fetched),
  says that `bash .github/scripts/check-rules.sh` passed. It did not.
- **A line over 120 characters.** The check named line 178 of `src/fetch/fetching.rs`, in `shown`; the line was
  broken in three. All 264 tests passed again, the 3 for the real recordings aside, and clippy found nothing.
- **Rule 14.** The check still fails on `assets/civs/`, 79 files, `assets/maps/`, 193, and `assets/ui/`, 12: more
  than 7 files a folder. The folders were found in the working tree and were not made by this change; every other
  check passes.

#### Not done

- The three folders were left as they are.

#### Questions

1. **Rule 14 and the pictures.** Should `assets/` be exempt from Rule 14, as `documentation/DEVLOG/` is, or should
   the pictures be split into folders of 7? Proposed: exempt `assets/`, which needs a change of `RULES.md` and of
   `check-rules.sh`.

### 15:48:32: the slider says "1 second", and `assets/` is exempt from Rule 14

#### What changed

- **Answers.** Of the questions of 11:57:25, in
  [requirements drafted for the match fetch delay](#115725-requirements-drafted-for-the-match-fetch-delay): the
  slider says "1 second" at 1 (1); any retry wait for a match leaves out the delay before the next match, as built
  (2). Of the questions of 12:20:48, in
  [requirements drafted for recordings shown as they are fetched](#122048-requirements-drafted-for-recordings-shown-as-they-are-fetched):
  Requirement 262 stays as it is (1); the warning of skipped files grows during a fetch, as built (2). Of the
  question of 14:27:00, in
  [the match fetch delay built, and recordings shown as they are fetched](#142700-the-match-fetch-delay-built-and-recordings-shown-as-they-are-fetched):
  the warning does not wait for the end of the fetch (1). Of the question of 14:28:34, in
  [the rule check fails on the new folders of assets](#142834-the-rule-check-fails-on-the-new-folders-of-assets):
  `assets/` is exempt (1).
- **The slider.** `delay` in `src/gui/dialogs/options.rs` gives the slider " second" after the value 1 and
  " seconds" after 2 to 5. Before, it was " seconds" after every value.
- **Rules.** Rule 14 was found changed in `RULES.md`: it does not apply to assets. `exempt_folders` in
  `.github/scripts/check-rules.sh` now names `assets` beside `documentation/DEVLOG`.
- **Tests.** 267, as before. Tests 251 to 253 now look for " second", the text at the first delay of 1; Test 251
  is named for one second.
- **Checked.** Tests 251 to 253 were changed first, and Test 251 failed against " seconds". With the slider
  changed, all 264 tests passed, the 3 for the real recordings aside, and clippy found nothing.
  `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `TESTS.md`: Tests 251 to 253. `MAINTAINER.md`: the rule on files in a folder. `DECISIONS.md`.

#### Not done

- No test moves the slider, so " seconds" after 2 to 5 is not checked by a test.
- Requirement 333 still says "seconds" alone; `REQUIREMENTS.md` was not changed.
- The window was not tried by hand.

### 16:11:12: requirements drafted for the "Has chats" column

#### What changed

- **Why.** A new column was asked for: "Has chats", "Yes" when a recording has chat messages and "No" when it has
  none, each after an icon, `chat_on_normal.png` or `chat_off_normal.png` of `assets/ui/`. It is drafted only, not
  built.
- **Requirements drafted.** `documentation/draft_REQUIREMENTS.md` was made again and holds Requirements 346 to 351,
  under "The "Has chats" column". `REQUIREMENTS.md` was not changed.
- **How the request was read.** A chat message is one that the detail pane shows (Requirement 70), so chat sent
  before the game started and the game's own notices do not count. The column was placed last, after
  "Drop/Disconnect". Sorting follows Requirement 33 as for every column.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- Nothing was built or tested.

#### Questions

1. **Which chat counts.** Is a recording whose only chat was sent before the game started, or written by the game
   itself, a "No"? Proposed: yes, so that "Yes" always means the detail pane shows chat.
2. **The place of the column.** Is last, after "Drop/Disconnect", right? Proposed: yes.
3. **"Export recordings".** Should the CSV file get a "Has chats" value too? Proposed: yes, as "Yes" or "No"
   without an icon, as a requirement of its own.
4. **The icons of "Ranked" and others.** `assets/ui/` also holds `game_ranked.png`, `winner.png` and more. Are
   they meant for other columns later? Nothing was drafted for them.

### 16:13:53: requirements drafted for the columns of the selected player

#### What changed

- **Answers.** Of the questions of 16:11:12, in
  [requirements drafted for the "Has chats" column](#161112-requirements-drafted-for-the-has-chats-column): only
  chat that the detail pane shows counts (1); the column stands last, after "Drop/Disconnect" (2); "Export
  recordings" gets the value, as "Yes" or "No" (3), drafted as Requirement 352; the other icons of `assets/ui/`
  wait for instructions (4).
- **Why.** Two more columns were asked for, shown while a player is selected: "Outcome", with the values
  "Victory", "Defeat" and "N/A" after the icons `winner.png`, `defeated.png` and `not_available.png`, and "APM",
  the selected player's APM in that match. They are drafted only, not built.
- **Requirements drafted.** `draft_REQUIREMENTS.md` now also holds Requirement 352 and, under "Columns of the
  selected player", Requirements 353 to 366. `REQUIREMENTS.md` was not changed.
- **How the request was read.** The two columns are not there while no player is selected. They stand after "Has
  chats", "Outcome" first. "N/A" covers both a recording with no recorded winner and a recording that the selected
  player did not play in; "APM" is empty for the latter.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md` is not changed until the requirements are accepted.

#### Not done

- Nothing was built or tested.

#### Questions

1. **The place of the two columns.** After "Has chats", "Outcome" before "APM": is that right? Proposed: yes.
2. **A recording without the selected player.** "N/A" and an empty "APM" were drafted for it. Is that meant?
   Proposed: yes.
3. **"Export recordings".** Should the CSV file get "Outcome" and "APM" while a player is selected? Proposed: no,
   as "Export players" already gives each player's outcome and APM.

### 16:14:43: recordings of older save versions are read

#### What changed

- **Why.** `temp/test_261209.aoe2record`, of save version 64.3, was refused as "not a recording": the header was
  read only as the current patch, save version 68.9, lays it out. It was asked that recordings of old patches be
  read too, with aoc-mgz as the reference.
- **The save version.** `Save` in `src/parse/header.rs` reads it, from the float alone before 37 and from the
  number after `-1.0` from 37 on, and answers `since` and `adds` for every place where the layout changed.
- **The header by save version.** `rules` and `slots` in `header.rs`, and `slot`, `names`, `custom_civilizations`
  and `unused` in `src/parse/players.rs`, follow aoc-mgz: only the used slots listed from 37 up to 66.3, the
  unused ones after them; the count of civilizations from 61.5 and its numbers from 63; 4 more bytes a slot from
  64.3; the second name from 66.3; one more byte of settings from 61.5 and one after 50.
- **Map size and AI difficulty before 61.5.** There the settings hold the AI difficulty where the map size is
  now, so `map_dimension` in the new `src/parse/older.rs` walks on to the map for its size. `Reader` got `at_text`
  and `pass_zeros` for it.
- **Tests.** 271, up from 267: Tests 266 to 268 in the new `tests/synthetic/old_patches.rs` read made-up
  recordings of save versions 64.3 and 37, and Test 269, ignored by default, the real one. The rule tests are now
  Tests 270 and 271. `Game` in `tests/synthetic/mod.rs` got the field `save`.
- **Checked.** Tests 266 and 269 were written first and failed with "not a recording". All 267 tests then passed,
  and the 4 for the real recordings with `--ignored`; clippy found nothing. Once, one run of all tests showed one
  failure that three runs after it did not show again; which test it was is not known. Five breakages were made
  and undone: the walk a byte short (Tests 267, 268), always eight slots (266), no 4 bytes from 64.3 (266, 269),
  map size and difficulty swapped (267, 268), 37 not read as itself (267, 268). The walk of `older.rs` was also
  run once on the real recording of 64.3, with its 6 bytes more, and gave 220, its map size. crapper: `lobby`
  stood at 20 and was split in two; the highest is now `parse::body::operation` at 9.1. dryer: no duplicates.
  mutator on the four files of the header: 64 killed, none survived, 1 site not covered, in `Save::read`.
  `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `TESTS.md`: Tests 266 to 271. `MAINTAINER.md`: the layout by save version, `older.rs`, the new
  test file. `TERMINOLOGY.md`: "save version". `DECISIONS.md`.

#### How the request was read

- **Requirement 0** names recordings of the current patch only. The request widens that; `REQUIREMENTS.md` was
  not changed.
- **Before 26.16** the header holds no date played, which Requirement 25 needs, so such a recording is still
  refused as "from an unsupported version of the game".

#### Not done

- Only save versions 64.3 and 68.9 were read from real recordings. Every other layout rests on aoc-mgz alone; the
  made-up recording of 37 was built from the same source as the parser, so it shows only that the two agree.
- No test reads a save version from 26.16 up to 37, where the version is a float alone.
- The body is read as before. Not taken from aoc-mgz: a chapter saved within a recording, which it skips, and the
  older form of an action, in which the player is not always the second byte, so the APM of an old recording may
  be wrong. From which save version the form is the present one is not known.
- The intermittent failure was not found.

#### Questions

1. **Recordings older than 26.16.** They have no date played. Should they be read with an empty "Date played"?
   Proposed: yes, if such recordings matter; it changes `Recording`, the sort, the exports and the report.
2. **Requirement 0.** Should it name every patch of the game instead of the current one?
3. **Old recordings to try.** Recordings of other patches, above all before 61.5, would show whether the layouts
   taken from aoc-mgz hold. Can some be put in `temp/`?

### 16:23:20: recordings older than 26.16 are read, and three more drafts

#### What changed

- **Answers.** Of the questions of 16:14:43, in
  [recordings of older save versions are read](#161443-recordings-of-older-save-versions-are-read): a recording
  older than 26.16 is read and shows "N/A" as its date played (1); Requirement 0 says what is required, not what
  is not, and a requirement of its own will ask for every older recording (2), drafted as Requirement 367; no
  older recordings are given for now (3).
- **No date played.** `PlayedAt` in `src/format.rs` now holds a date or none; `PlayedAt::unknown()` shows as
  "N/A" and sorts before every date. `read` in `src/parse/header.rs` gives it to a recording older than 26.16,
  and refuses only below 12.97, the first save version of the game.
- **The layouts before 26.16.** After aoc-mgz: no build before 25.22; 8 bytes of settings from 13.34 and one from
  25.06; a slot with 8 bytes more before 25.22 and 8 fewer before 25.06; in `src/parse/older.rs`, 59 strategic
  numbers before 25.22 and the lengths that grew at 13.13, 13.17, 20.06, 20.16, 25.02, 25.06 and 25.22.
- **Requirements drafted.** `draft_REQUIREMENTS.md` now also holds: 367 and 368, recordings of every patch and
  "N/A" as date played; 369 to 371, a column "Game version"; 372 to 379, tabs "Downloads" and "Table" in the
  Options window, "Table" with a checkbox for each column. None of the columns or tabs is built.
- **Tests.** 273, up from 271: Tests 269 and 270 read a made-up recording of save version 20.16; the real
  recording is now Test 271 and the rule tests 272 and 273. `Game::save` in `tests/synthetic/mod.rs` is now the
  save version as a number, and the builder writes the layouts before 26.16.
- **Checked.** Tests 269 and 270 were written first and failed. All 269 tests then passed, and the 4 for the real
  recordings with `--ignored`; clippy found nothing. Three breakages were made and undone: a date of 0 for none
  (Test 269), 58 strategic numbers (269, 270), no 8 bytes more a slot (269, 270). crapper: `lobby` stood at 13.1
  and was split; the highest is `parse::body::operation` at 9.1. dryer: no duplicates.
  `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `TESTS.md`: Tests 269 to 273. `MAINTAINER.md`: the layout before 26.16. `DECISIONS.md`.
  `draft_REQUIREMENTS.md`.

#### How the requests were read

- **"Game version".** Drafted as the save version, such as "64.3", which every recording holds; the build, such
  as 145651, is only held from 25.22.
- **"Table".** Drafted with a checkbox for each column that has a heading, all ticked at first, and "Downloads"
  as the tab shown first with every setting the window has now.

#### Not done

- No real recording older than 64.3 was read. The layouts before it rest on aoc-mgz alone, and the made-up
  recordings of 37 and 20.16 were built from the same source as the parser.
- No test reads a recording older than 13.17, where the header's end differs once more.
- mutator was not run again after this change.
- The body is read as before: a chapter saved within a recording still fails, and the APM of an old recording may
  be wrong, as said at 16:14:43.
- The window was not tried by hand.

#### Questions

1. **"Game version".** Is the save version, such as "64.3", the number meant, or the build, such as 145651?
   Proposed: the save version.
2. **The place of "Game version".** Drafted directly after "Date played". Is that right?
3. **"Outcome" and "APM" in "Table".** Do they have checkboxes while no player is selected? Proposed: yes, always.
4. **The columns without a heading.** The checkboxes of Requirement 109 and the "Remove" buttons were left out of
   "Table". Is that right? Proposed: yes.
5. **The questions of 16:13:53** on the place of "Outcome" and "APM", a recording without the selected player,
   and the export are still open.

### 16:31:03: "Game version" is the build, and a third old recording is read

#### What changed

- **Answers.** Of the questions of 16:23:20, in
  [recordings older than 26.16 are read, and three more drafts](#162320-recordings-older-than-2616-are-read-and-three-more-drafts):
  the game version is the build, as 188329 for the current patch (1). Requirement 370 of `draft_REQUIREMENTS.md`
  was changed to say so.
- **Checked.** The header's build was read from the five recordings in `temp/`: 185872, 188329 and 188329 for the
  three samples, 145651 for `test_261209.aoe2record` and 143191 for the new `old_rec_test.aoe2record`, as was
  told for the last two and for the current patch. `old_rec_test.aoe2record`, of save version 64.3, was loaded by
  the parser through a test that was removed again: date played 2025-05-03 09:50:09 UTC, length 00:44:13, 4v4 on
  Nomad, eight players with 1184 to 3101 commands each, and no outcome for any.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- No test was kept for `old_rec_test.aoe2record`.
- Why that recording gives no outcome was not looked into.

#### Questions

1. **A recording with no build.** A recording older than save version 25.22 holds no build. Should "Game version"
   be "N/A" for it? Proposed: yes, as a requirement of its own.

### 16:54:40: new columns in the recording list, and tabs in the Options window

#### What changed

- **Why.** Requirements 346 to 379 were found in `REQUIREMENTS.md`, as drafted. Requirements 367 and 368 were
  built before; the rest was built now.
- **Answers.** Of the questions of 16:13:53 and 16:23:20, none was answered apart from the game version; the
  requirements were accepted as drafted, and the drafted readings were built.
- **`Column`.** It moved from `src/load.rs` to the new `src/table/columns.rs` and has eleven columns: "Game
  version" after "Date played", and "Has chats", "Outcome" and "APM" last. `Column::cell` gives a `Cell`, a text
  with an `Icon` or none; `Column::shown` gives the columns to draw. `Column::value` and the sort now take the
  selected player.
- **The build.** `Recording` has `build`, read by `origin` in `src/parse/header.rs`; none before save version
  25.22.
- **The recording list.** `src/gui/list.rs` draws the columns of `Column::shown` and each cell's icon before its
  text. `cells` in `src/gui/dialogs/icons.rs` makes the textures of the five pictures, when the list is first
  drawn.
- **The Options window.** `Options` has `hidden`, the columns unticked; `Tab` is "Downloads" or "Table", and the
  window is set to "Downloads" each time "Options" is clicked.
- **"Export recordings".** The CSV file has the columns shown without a selected player: the seven before, "Game
  version" and "Has chats".
- **Tests.** 299, up from 273: Tests 272 to 297 in the new `tests/gui/table_columns.rs`; the rule tests are now
  Tests 298 and 299. Test 96 now expects the eleven headings in order, Test 15 the row with the two new values.
  `tests/gui/driver.rs` allows unused code, as `tests/synthetic/mod.rs` does. The made-up recordings now hold the
  build 185872.
- **Checked.** The new tests were written first and did not compile. All 295 tests then passed, and the 4 for the
  real recordings with `--ignored`; clippy found nothing after a fold in `list.rs` was written as a loop. Thirteen
  breakages were made and undone, each failing the tests meant for it: chat turned round (Tests 272 to 276), a
  win as a defeat (281, 284), the player's columns always shown (276, 279, 280), "N/A" as APM without the player
  (288), no game version (289), a wrong icon for "N/A" (286), unticking hides nothing (295), the tab kept when
  reopened (292), no settings in "Downloads" (290, 292), "APM" sorted as text (297). crapper: `Column::order`,
  `of_recording` and `header::read` stood at 10 or above and were brought under, by Test 297 and by splitting;
  the highest is 9.1. dryer: no duplicates. mutator on `columns.rs`, before those last changes: 6 killed, none
  survived. `bash .github/scripts/check-rules.sh` passed.
- **Corrects.** The section of 16:14:43 tells of one failure in one run that was not found again. Its cause was
  found: the script of breakages put a file back with its old time, so Cargo did not build it again and the next
  run tested the broken code. The script now touches the file. No test is unsteady.
- **Documents.** `TESTS.md`: Tests 15, 96 and 272 to 299. `MAINTAINER.md`: a section on the columns, the files,
  `assets/ui/`. `TERMINOLOGY.md`: "game version". `DECISIONS.md`. `draft_REQUIREMENTS.md` was moved to
  `deletion/`, as its requirements are in `REQUIREMENTS.md`. `DEVLOG5.md` was started, as part 4 passed 1000
  lines: this whole day moved to it.

#### How the requirements were read

- **"Game version" in the CSV file.** No requirement asks for it; it is there because the file has every column
  of the recording itself.
- **"APM" with no length.** A recording of no length gives no APM; the column shows "N/A", as the player table
  does.
- **Sorting by "Outcome" or "APM"** uses the player selected when the heading is clicked; picking another player
  does not sort again.

#### Not done

- The window was not tried by hand. No test sees a picture: the tests check which icon file a cell names, not
  that it is drawn, nor how the icons look beside the text.
- No test selects a player in the window to see "Outcome" and "APM" appear there; `Column::shown` is tested.
- mutator was not run again after the last changes, nor on the window's code.
- The pictures of `assets/ui/` are not yet in Git; without them the program does not build.
- Once, a build failed with "can't find crate" right after crapper ran; the next build passed. Its cause was not
  looked into.

#### Questions

1. **"Game version" in the CSV file.** Should "Export recordings" give it? It does now.
2. **A recording with no build.** It shows "N/A" as its game version. Is that right?
3. **"Outcome" and "APM" in "Table".** Their checkboxes are there also while no player is selected. Is that right?

### 17:16:43: the icon of a cell is part of the cell that is clicked

#### What changed

- **The cell.** `cell` in `src/gui/list.rs` now draws the icon and the text as one selectable button, so the icon
  is clicked and coloured with the text when its row is selected. Before, the icon stood beside the text's label.
- **The gap.** The distance between icon and text is half of what it was: half of the spacing between items plus
  the padding of a button.
- **Checked.** All 295 tests passed and clippy found nothing. No test was added, as was asked.

#### Not done

- The window was not tried by hand, so the look of the gap and of the selected cell was not seen.

### 17:23:33: requirements drafted for named team formats and more icons

#### What changed

- **Why.** New behaviour was asked for, to be drafted and not built: the team format "Free for all" for more than
  two teams of one player each, and "Open diplomacy" for a game with teams unlocked; icons for the values of
  "Drop/Disconnect" and "Ranked"; and icons for maps and civilizations, from the pictures in `assets/`.
- **Requirements drafted.** A new `documentation/draft_REQUIREMENTS.md` holds Requirements 380 to 391.
  `REQUIREMENTS.md` was not changed.
- **How the request was read.** "Open diplomacy" comes first: a game with teams unlocked is never "Free for all"
  or a format of numbers. The file named "connect-very_slow" was read as `connect_very_slow.png`, the only such
  file in `assets/ui/`. The icons of maps were placed in the recording list and the detail pane, those of
  civilizations in the player table. `assets/maps/` holds 193 pictures for 194 map names, and `assets/civs/` 79
  pictures for 62 civilization names, so a name without a picture is shown alone.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- Nothing was built or tested. Which picture belongs to which map or civilization was not worked out.

#### Questions

1. **Requirement 44.** It gives "1v1v1" as an example of a team format, which Requirement 380 would show as
   "Free for all". Should its example be changed? Proposed: yes, to "such as 1v1, 2v1 or 2v2v2".
2. **Two teams of one with teams unlocked.** Is a 1v1 with teams unlocked "Open diplomacy" too? Drafted: yes,
   as "always" was said.
3. **Where the team format changes.** The recording list, the detail pane and the CSV file of "Export recordings"
   all show the team format. Should all three show the new names? Proposed: yes.
4. **Where the icons of maps and civilizations go.** Drafted: the recording list's "Map", the detail pane's map,
   and the player table's civilization. Should the detail pane's "Ranked" and the report also get icons?
   Proposed: no.
5. **A picture that fits no name.** Some pictures may not match a map or civilization name by their file name.
   Should such names be listed when the requirements are built? Proposed: yes, in the log.
6. **The size of a picture.** Proposed: the height of the row's text, as the other icons.

### 17:28:45: requirements drafted for headers, the display of icons and a "Civilisation" column

#### What changed

- **Why.** More was asked for, to be drafted and not built: a header "Respecting API rate limits" over the two
  wait checkboxes of the Options window; in "Table", the column checkboxes in two columns under a header
  "Columns", and a header "Display" with a drop-down menu of "Icons & labels", "Icons" and "Labels"; and a column
  "Civilisation" while a player is selected.
- **Requirements drafted.** `draft_REQUIREMENTS.md` now also holds Requirements 392 to 410.
- **How the request was read.** The wait checkboxes are those of Requirements 263 and 323. The choice of display
  holds for every value that has an icon, in the recording list, the detail pane and the player table; a value
  with no icon keeps its label. "Icons & labels" is the choice at first. "Civilisation" stands last, after "APM",
  with the civilization's picture, and is empty for a recording without the selected player.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- Nothing was built or tested.

#### Questions

1. **"Civilisation" or "Civilization".** The heading was given as "Civilisation"; the player table and the
   requirements so far write "civilization". Which spelling should the heading have? Drafted: as given.
2. **The choice at first.** Is "Icons & labels" the choice when no setting has been saved? Proposed: yes.
3. **Where the choice holds.** Only in the recording list, or in the detail pane and the player table too?
   Drafted: everywhere a value has an icon.
4. **"Icons" and what an icon means.** With icons alone, should the label show when the pointer rests on the
   icon? Proposed: yes, as a requirement of its own.
5. **The place of "Civilisation".** Drafted last, after "APM". Is that right?
6. **The order in two columns.** Should the checkboxes run down the first column and then the second, or across?
   Proposed: down the first, then the second.

### 17:30:24: requirements drafted for the order and width of columns

#### What changed

- **Why.** More was asked for, to be drafted and not built: the order of the columns changed by dragging a
  column's heading, the width of a column changed by dragging its right border, and cells anchored left.
- **Requirements drafted.** `draft_REQUIREMENTS.md` now also holds Requirements 411 to 415.
- **How the request was read.** Requirements 413 and 414, that order and widths are kept between runs, were not
  asked for in words; they were added as Requirement 19 keeps the user's options. Requirement 33 still sorts the
  list on a click of a heading; a drag is taken to be a press that moves before it is let go.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- Nothing was built or tested. The recording list is drawn as a grid of egui, which has neither dragging of
  headings nor borders to drag; whether a table of egui_extras or drawing of its own is needed was not looked
  into.

#### Questions

1. **Kept between runs.** Should the order and the widths be kept between runs? Drafted: yes.
2. **The checkboxes of "Table".** Should they follow the new order of the columns? Proposed: no, they keep their
   own order.
3. **The columns without a heading.** The column of checkboxes and that of the "Remove" buttons: do they stay at
   the left and right ends, not movable? Proposed: yes.
4. **"Outcome", "APM" and "Civilisation".** May they be moved among the other columns while a player is selected?
   Proposed: yes, and their place is kept for the next time a player is selected.
5. **A narrow column.** When a column is narrower than its content, is the content cut off at the border?
   Proposed: yes, cut off, with no least width beyond a few pixels.
6. **The CSV file.** Does "Export recordings" follow the new order? Proposed: no.

### 18:00:55: requirements 380 to 415 built

#### What changed

- **Why.** Requirements 380 to 415 were found in `REQUIREMENTS.md`, as they were drafted, and were to be built.
- **Team format.** `Recording::team_format` gives "Open diplomacy" for a game whose teams are not locked, else "Free
  for all" for more than two teams of one player each, else the numbers as before (380 to 382).
- **Icons.** `Icon` moved to the new `src/table/pictures.rs` and is no longer a list of five: it is a picture built
  into the program, with its file name. "Drop/Disconnect" and "Ranked" have icons (383 to 386).
- **Pictures of maps and civilisations.** `build/resources.rs` shrinks every picture of `assets/maps/` and
  `assets/civs/` to 64 pixels and writes a table of them; `Icon::of_map` and `Icon::of_civilization` find a picture
  by name. "Map" in the recording list and the detail pane and the civilisation of the player table stand after
  their picture; a name without one stands alone (387 to 391). `image` is a new build dependency.
- **Options window.** "Downloads" has the header "Respecting API rate limits" over its two checkboxes. "Table" has
  the header "Columns" over the checkboxes, now in two columns, and the header "Display" over a drop-down menu
  (392 to 399).
- **Display.** `Display` in the new `src/table/arrangement.rs`, kept in `Options`, takes the icon or the label out
  of a cell; `Look` in `icons.rs` applies it in the recording list, the detail pane and the player table, and makes
  a texture of a picture the first time it is drawn (400 to 404).
- **"Civilisation".** A twelfth column, after "APM", while a player is selected (405 to 410).
- **Order and width.** A heading dragged onto another column moves its column there; the gap after a column is a
  border that changes the column's width when dragged. `Arrangement` holds both in `Options`, so they are kept
  between runs. A column with a width cuts its content off (411 to 415).
- **Tests.** 335, up from 299. Tests 298 to 333 are new, one for each of Requirements 380 to 415: 298 to 300 in
  `tests/match_details.rs`, 301 to 328 in the new `tests/gui/table_look.rs`, 329 to 333 in the new
  `tests/gui/table_dragged.rs`. The two rule tests, 298 and 299, are now 334 and 335. Test 33 reads two players
  without a team, "1v1", as three are now "Free for all". Test 96 expects "Civilisation" last. `broken` in
  `tests/gui/window_drawn.rs` waits for "Dismiss errors" and not for "0 matches".
- **Checked.** All 331 tests passed, and the 4 on real recordings in `temp/`; clippy found nothing;
  `bash .github/scripts/check-rules.sh` passed. Seen failing before the code was right: Test 315, Test 330, which
  gained 30 pixels and not 60 while the new width was taken from the width drawn a frame late, and Test 96.
  crapper: the highest is `parse::body::operation` at 9.1, `Column::cell` at 9.0. dryer: no duplicates. mutator on
  the three files of `src/table/`: 12 killed, none survived, none uncovered.
- **Corrects.** Test 243 failed once, under crapper, when the machine was slow: its helper waited for "0 matches",
  which is shown before the load ends. The section of 16:54:40 said that no test is unsteady; this one was.
- **Documents.** `TESTS.md`: Tests 33, 96 and 298 to 335. `MAINTAINER.md`: the columns, the pictures, the display,
  the arrangement, the tables of files, the test files. `TERMINOLOGY.md`: "team format", "Open diplomacy", "Free
  for all", "player table", "icon", "label", "display". `DECISIONS.md`.

#### How the requirements were read

- **The questions of the three drafts were not answered in words.** The requirements stand as drafted, so the
  drafted readings were built, and where the requirements say nothing, the proposals of those questions.
- **Which picture belongs to which name.** Only a picture whose name is the same as the map's or civilisation's,
  letters and digits alone compared. 184 of 194 maps and 61 of 62 civilisations have a picture so.
- **"Icons" alone.** No label is shown when the pointer rests on an icon; no requirement asks for it.
- **A new column in a kept order.** A column that a kept order does not name stands after those it names.
- **A heading dropped outside every column** moves its column to the nearest end.
- **Requirement 415.** The cells stood at the left of their cells already; a column with a width keeps them there.

#### Not done

- The window was not tried by hand: no picture, drag, border or drop-down menu was seen on a screen. The tests
  check which picture a cell names, not that it is drawn.
- No test drags in the player columns, or checks that a narrow column cuts its content off.
- No new test was broken on purpose one by one; mutator did so for `src/table/` only.
- The names without a picture: the maps "Amazon Tunnel", "Great Wall", "Philippines", "Sea of Japan (East Sea)",
  "Sprawling Streams", "BR Battle on Ice", "BR El Dorado", "BR Fall of Axum", "BR Fall of Rome", "BR Majapahit
  Empire", and the civilisation "Hindustanis". Pictures that fit no name: `rm_amazon_tunnels`, `rm_blind_random`,
  `rm_full-random`, `rm_random_land_map`, `rwm_manchuria`, `rwm_phillipines`, `rwm_random_real_world_map`,
  `rwm_sea_of_japan`, `sm_sprawling-stream`, and 18 of `assets/civs/`, among them `indians`.
- The headings "Civilization" of the player table and of the CSV file of "Export players" were left as they are.
- `deletion/` holds `zz_debug.rs`, a test used once to see where the columns stand, to be deleted.
- The pictures of `assets/` are not yet in Git; without them the program does not build.

#### Questions

1. **Near matches.** Should `rm_amazon_tunnels`, `rwm_phillipines`, `rwm_sea_of_japan`, `sm_sprawling-stream` and
   `indians` be the pictures of "Amazon Tunnel", "Philippines", "Sea of Japan (East Sea)", "Sprawling Streams" and
   "Hindustanis"? Proposed: yes, by renaming the five files to fit the names.
2. **"Civilization" or "Civilisation" elsewhere.** The requirements now write "civilisation"; the player table and
   the CSV file of "Export players" head their column "Civilization". Should both become "Civilisation"? Proposed:
   yes.
3. **Requirement 44.** Its example "1v1v1" is now "Free for all" (Requirement 380). Should the example change?
   Proposed: yes, to "such as 1v1, 2v1 or 2v2v2".
4. **"Icons" and what an icon means.** Should the label show while the pointer rests on an icon? Proposed: yes, as
   a requirement of its own.
5. **Pictures of 64 pixels.** The program holds the pictures shrunk to 64 pixels, as the maps weigh 54 MB as they
   are. Is that small enough to look right, and large enough? It was not seen on a screen.

### 18:24:39: `indians.png` is the picture of the Hindustanis

#### What changed

- **Answers.** Of the questions of 18:00:55, in
  [requirements 380 to 415 built](#180055-requirements-380-to-415-built): `indians.png` is the picture of the
  Hindustanis (1, in part). The other four near matches of question 1 and questions 2 to 5 are still open.
- **The picture.** `assets/civs/indians.png` was renamed `hindustanis.png`, so that its name is the civilisation's
  and it is found as every other picture is. All 62 civilisations now have a picture.
- **Tests.** 335, as before. Test 309 no longer has a civilisation without a picture to read; it now reads a
  player whose civilisation has the unknown number 999, shown as "N/A" with no icon.
- **Checked.** All 331 tests passed, and `bash .github/scripts/check-rules.sh`. Test 309 was run once with a
  player of the Hindustanis in place of the unknown number: it failed and named `hindustanis.png` as the icon found,
  which shows that the renamed picture is read. The unknown number was put back.
- **Documents.** `TESTS.md`: Test 309. `DECISIONS.md`.

#### Not done

- The window was not tried by hand.
- Test 309 no longer shows a name alone, only "N/A" alone: no civilisation with a name lacks a picture.

### 18:34:44: requirements drafted for arrow keys, wins beside a win rate, and more

#### What changed

- **Why.** New behaviour was asked for, to be drafted and not built: browsing the recording list with the up and
  down arrow keys; a win rate followed by wins and total, as "39% (39/100)"; "Outcome" sorted as "Victory",
  "Defeat", "N/A"; an APM of "N/A" for a game shorter than 00:00:10; and the icons `report_player_normal.png`,
  `report_player_hover.png` and `report_player_active.png` for the "Report player" button.
- **Requirements drafted.** A new `documentation/draft_REQUIREMENTS.md` holds Requirements 416 to 430.
  `REQUIREMENTS.md` was not changed.
- **How the request was read.** "Matches" was read as the recordings of the recording list. An arrow key at the
  end of the list keeps the selection; with no recording selected, down selects the first and up the last. The
  total of a win rate is the recordings the win rate counts, those with a recorded winner (Requirement 88). The
  APM of a short game is "N/A" in the player table and in the column "APM". The icon was read as shown on the
  button; whether the text "Report player" stays was not said.
- **Documents.** `draft_REQUIREMENTS.md`; `MAINTAINER.md` names it again in its table of files.

#### Not done

- Nothing was built or tested.

#### Questions

1. **No recording selected.** Should an arrow key then select the first, or the last for up? Drafted: so.
2. **Where the arrow keys hold.** Should they work while a window such as Options is open, or a text is being
   typed? Proposed: no, only while neither is so.
3. **The total of a win rate.** Is it the recordings with a recorded winner that the player played in? Drafted: so.
4. **"Outcome" sorted the other way.** A second click reverses the sort (Requirement 34), giving "N/A", "Defeat",
   "Victory". Is that right? Proposed: yes.
5. **Where a short game has no APM.** Drafted: the player table and the column "APM". Should the mean APM and the
   pooled APM of the averages panel, the CSV file of "Export players" and the report leave such a game out too?
   Proposed: yes for all, as requirements of their own.
6. **"Shorter than 00:00:10".** Is the length that of the detail pane, in in-game time? Proposed: yes.
7. **The icon and the text.** Does the button show the icon alone, or the icon and "Report player"? Proposed: the
   icon alone, with "Report player" in its tooltip.
8. **The button disabled.** Which icon does it show while there is no selected player with a profile ID?
   Proposed: `report_player_normal.png`, dimmed.

### 18:37:19: requirements drafted for ticking recordings by a value

#### What changed

- **Why.** More was asked for, to be drafted and not built: a click on a value of a column, such as "Victory",
  with Shift held selects every recording with that value; with Ctrl held, every recording without it; with Ctrl
  and Shift held, it adds the recordings with that value to those selected.
- **Requirements drafted.** `draft_REQUIREMENTS.md` now also holds Requirements 431 to 436.
- **How the request was read.** "Select" was read as ticking: only one recording is selected at a time, the one
  the detail pane shows, while ticked recordings are many and are what "Remove selected" and a "Custom" report
  take. A click with Shift or with Ctrl alone replaces the ticks; with both it adds to them.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- Nothing was built or tested.

#### Questions

1. **Selected or ticked.** Is ticking what was meant? Drafted: yes.
2. **The recording clicked.** Does such a click also select the recording clicked, so that the detail pane shows
   it, as a plain click does? Proposed: no.
3. **Columns of the selected player.** May "Outcome", "APM" and "Civilisation" be clicked so too? Proposed: yes.
4. **An empty value.** A click on an empty cell, such as the "APM" of a recording the selected player did not play
   in: does it tick by the empty value? Proposed: yes, as any value.
5. **Icons alone.** With the display "Icons", is a click on the icon a click on its value? Proposed: yes.

### 18:39:51: requirements drafted for a search bar

#### What changed

- **Why.** More was asked for, to be drafted and not built: a search bar below the player card that searches the
  recordings by any value that is neither a number nor true or false, such as a player's name, the map, a
  civilisation or the chat, and by the game version, the one number searched.
- **Requirements drafted.** `draft_REQUIREMENTS.md` now also holds Requirements 437 to 445.
- **How the request was read.** To search was read as showing only the recordings that match, as the text is
  typed. A text matches when it is part of a value, whatever its case. The five values named were drafted; the
  game type and the team format are neither numbers nor true or false, and were left to a question.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- Nothing was built or tested.

#### Questions

1. **What a search does.** Does it hide the recordings that do not match, or tick or mark those that do? Drafted:
   it hides the others.
2. **Other values.** Should the game type, such as "RM", the team format, such as "Free for all", and the
   "Victory" or "Defeat" of the selected player be searched too? Proposed: the game type and the team format, yes;
   the outcome, no.
3. **Several words.** Is "arabia franks" one text to find, or two that must both match? Proposed: every word must
   match, each in any value.
4. **The footer bar and the averages panel.** Do they count the recordings shown, or the recordings held?
   Proposed: the footer bar the recordings shown, as it counts rows (Requirement 107); the averages panel the
   recordings held.
5. **Recordings not shown.** Do "Remove selected", the exports, a "Custom" report and the arrow keys take only
   the recordings shown? Proposed: the arrow keys, yes; the others take what they take now.
6. **The selected recording.** When a search hides the selected recording, does the detail pane close? Proposed:
   yes.
7. **Chat.** Is the chat searched the chat the detail pane shows, the sender's name included? Proposed: the text
   of the messages only.
8. **A label.** Does the search bar show a hint while empty, such as "Search"? Proposed: yes.

### 18:44:07: the search bar's questions answered, and its draft filled out

#### What changed

- **Answers.** Of the questions of 18:39:51, in
  [requirements drafted for a search bar](#183951-requirements-drafted-for-a-search-bar): a search hides the
  recordings that do not match and does not remove them, and the footer bar then shows those shown and those held,
  as "2/71 matches" (1); the game type and the team format are searched, the outcome is not (2); every word of a
  text must match, each in any value (3); the averages panel takes only the recordings shown (4); the detail pane
  closes when its recording is hidden (6); only the text of a chat message is searched (7); the empty search bar
  shows a hint (8). Question 5 was answered with the answer to 1, which does not say what "Remove selected", the
  exports and a "Custom" report take; it is asked again below.
- **Requirements drafted.** `draft_REQUIREMENTS.md`: Requirement 443 now says "the text of" a chat message, 445
  names 446 and 447 too, and Requirements 446 to 454 are new. Requirement 453, the arrow keys passing over hidden
  recordings, is the proposal of question 5, not an answer.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.

#### Not done

- Nothing was built or tested.

#### Questions

1. **Hidden and ticked.** Do "Remove selected", "Export recordings", "Export players" and a "Custom" report take
   recordings that the search bar hides? Proposed: yes, as they are still held; only the list and the averages
   panel follow the search.
2. **The arrow keys.** Do they pass over hidden recordings (Requirement 453)? Proposed: yes.
3. **One recording.** With one recording held and shown, is the footer bar "1/1 match" or "1/1 matches"? Proposed:
   "match" when one is held, as Requirement 108.
4. **The hint.** Is its text "Search"? Proposed: yes.

### 18:45:33: hidden recordings are still acted on

#### What changed

- **Answers.** Of the questions of 18:44:07, in
  [the search bar's questions answered, and its draft filled out](#184407-the-search-bars-questions-answered-and-its-draft-filled-out):
  "Remove selected", the two exports and a "Custom" report take recordings that the search bar hides (1); the arrow
  keys pass over them (2); with one recording held the footer bar shows "1/1 match" (3); the hint is "Search" (4).
- **Requirements drafted.** `draft_REQUIREMENTS.md` now also holds Requirements 455 to 459. Requirements 453 and
  454 stand as drafted.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.

#### Not done

- Nothing was built or tested.

### 18:56:19: requirements drafted for a "Global" tab

#### What changed

- **Why.** More was asked for, to be drafted and not built: a tab "Global" in the Options window, with a header
  "Time" over radio buttons "24 hours" and "12 hours", a drop-down menu of time zones ("UTC", "Local", then UTC -12
  to UTC +12 with commonly known names in brackets) and a drop-down menu of date forms, "YYYY-MM-DD" first; and a
  header "UI" over radio buttons "Brief" and "Verbose", verbose writing abbreviations out.
- **Requirements drafted.** `draft_REQUIREMENTS.md` now also holds Requirements 460 to 484.
- **How the request was read.** The settings of "Time" change how a date played is shown. The other date forms
  were not named; "DD/MM/YYYY", "MM/DD/YYYY" and "DD.MM.YYYY" were drafted. The three abbreviations named were
  drafted: game types, "APM" and the "v" of a team format. Which name each time zone gets was not drafted.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- Nothing was built or tested.

#### Questions

1. **The place of "Global".** First, before "Downloads", or last, after "Table"? And does "Downloads" stay the tab
   shown when the window opens (Requirement 374)? Proposed: first, and "Downloads" stays the tab shown.
2. **Where the time settings hold.** A date played is shown in the recording list, the detail pane, the CSV files
   and the report. Do the settings hold in all four? Proposed: the list and the detail pane only; files stay UTC,
   24 hours, "YYYY-MM-DD".
3. **The zone after the time.** A date played ends in "UTC" now. With another zone, does it end in that zone, as
   "UTC +2", or in nothing? Proposed: in the choice without its bracket; for "Local", in its offset.
4. **"UTC +0".** Is it a choice between "UTC -1" and "UTC +1", beside "UTC" itself? Proposed: no.
5. **Names of the zones.** Proposed: -10 HST, -9 AKST, -8 PST, -7 MST, -6 CST, -5 EST, -4 AST, -3 BRT, +1 CET,
   +2 EET, +3 MSK, +4 GST, +5 PKT, +7 ICT, +8 CST, +9 JST, +10 AEST, +12 NZST; the others bare. Are they right?
6. **Daylight saving time.** A choice such as "UTC +2 (EET)" is a fixed offset the year round; only "Local"
   follows the computer's summer time. Is that right? Proposed: yes.
7. **Half hours.** Zones such as UTC +5:30 are left out, as only whole hours were asked for. Is that right?
8. **12 hours.** Is the form "03:07:09 PM"? Proposed: yes.
9. **Other date forms.** Are the three drafted the ones wanted? Should one with the month's name, as
   "12 Dec 2026", be among them?
10. **What "Verbose" writes out.** Drafted: game types, "APM" and the team format. Also "N/A" as "Not available"?
    Proposed: no. And does it hold in the CSV files and the report? Proposed: no.
11. **"Random Map" or "Random map".** The terms write "Random Map"; the request wrote "Random map". Which?
    Proposed: "Random Map", as the game writes it.

### 19:05:44: the questions of the "Global" tab answered

#### What changed

- **Answers.** Of the questions of 18:56:19, in
  [requirements drafted for a "Global" tab](#185619-requirements-drafted-for-a-global-tab): "Global" stands first
  (1); files and the report's text always give "YYYY-MM-DD", 24 hours and UTC, and only the recording list and
  the detail pane follow the settings (2); the time zone always stands after the time, by its commonly known name,
  or as "UTC +n" where it has none (3); no "UTC +0" (4); the names proposed hold (5); a checkbox "Account for
  daylight savings", ticked at first, was asked for (6); no half hours (7); "03:07:09 PM" (8); the three date
  forms hold and no more are wanted now (9); "Verbose" writes "N/A" as "Not available" and changes no file (10);
  "Random Map" (11).
- **Requirements drafted.** `draft_REQUIREMENTS.md`: Requirement 465 has the example "03:07:09 PM", and
  Requirements 485 to 500 are new.
- **How the answers were read.** The answer to 1 says where "Global" stands, not which tab is shown when the
  window opens; Requirement 374, "Downloads", was left standing. What the checkbox of daylight saving does was
  not said; Requirements 496 and 497 draft that a date in a zone's summer time is shown in it while ticked.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.

#### Not done

- Nothing was built or tested.

#### Questions

1. **The tab shown at first.** With "Global" first, is "Downloads" still the tab shown when the Options window
   opens (Requirement 374)? Proposed: yes.
2. **Which summer time.** A choice such as "UTC +2 (EET)" names an offset, not a country, and summer time starts
   on different days in Europe, North America and the south. Which days hold for which choice? Proposed: those of
   the region the name belongs to: Europe's for CET and EET, North America's for HST to AST, Australia's for AEST,
   New Zealand's for NZST, and none for the others, nor for a zone without a name.
3. **The name in summer.** Is a date in summer time followed by the summer name, as "EEST" for "EET"? Proposed:
   yes: AKDT, PDT, MDT, CDT, EDT, ADT, CEST, EEST, AEDT, NZDT.
4. **"Local" and the checkbox.** Ticked, "Local" follows the computer's summer time; unticked, its standard time.
   Is that right? And is "Local" followed by the name of its offset from Requirement 492? Proposed: yes to both.
5. **"UTC" and the checkbox.** "UTC" has no summer time, so the checkbox changes nothing there. Is it then shown
   disabled? Proposed: yes.

### 19:08:09: daylight saving time drafted for the "Global" tab

#### What changed

- **Answers.** Of the questions of 19:05:44, in
  [the questions of the "Global" tab answered](#190544-the-questions-of-the-global-tab-answered): "Downloads" is
  still the tab shown when the window opens (1); a choice has the summer time of the region its name belongs to
  (2); a date in summer time is followed by the summer name (3); "Local" follows the computer, and is named by its
  offset (4); the checkbox is disabled for a choice that has no summer time (5).
- **Requirements drafted.** `draft_REQUIREMENTS.md` now also holds Requirements 501 to 510.
- **Corrects.** The proposal of question 2 gave North America's summer time to "HST to AST". HST, Hawaii, has no
  summer time, and the proposal of question 3 gave it no summer name; Requirement 502 leaves it out.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.

#### Not done

- Nothing was built or tested.
- The days and hours of Requirements 501 to 504 were written from what is commonly known and not checked against
  a source.

#### Questions

1. **The days of summer time.** Are the days and hours of Requirements 501 to 504 right? They can be checked
   against the IANA time zone database, as for Europe/Helsinki, America/New_York, Australia/Sydney and
   Pacific/Auckland.
2. **HST.** Is it right that "UTC -10 (HST)" has no summer time?

### 19:10:00: requirements drafted for "Show seconds"

#### What changed

- **Why.** More was asked for, to be drafted and not built: a checkbox "Show seconds" among the settings of time,
  ticked at first; unticked, a time of day is shown as "12:28 UTC" and not "12:28:56 UTC". A game length is not
  changed by it.
- **Requirements drafted.** `draft_REQUIREMENTS.md` now also holds Requirements 511 to 514.
- **How the request was read.** The seconds are cut off, not rounded. The checkbox holds where the other settings
  of time do, in the recording list and the detail pane, and not in files (Requirements 486 to 489).
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- Nothing was built or tested.

#### Questions

1. **Cut off or rounded.** Is "12:28:56" shown as "12:28"? Drafted: yes, cut off.
2. **The times of chat messages.** They are game lengths, as "[00:12:40]", and were left unchanged. Is that right?
