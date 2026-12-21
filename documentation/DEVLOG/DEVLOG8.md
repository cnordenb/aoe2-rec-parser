# Development log, part 8

- [2026-12-21](#2026-12-21)

Part 8 of the development log. It follows [part 7](DEVLOG7.md). The decisions made in the log are listed in
[DECISIONS.md](../DECISIONS.md).

## 2026-12-21

### 14:29:53: the rate limit settings drafted to hold for every request

#### What changed

- **Why.** It was asked what happens when many recordings are asked about at ageofempires.com and it answers HTTP
  429. It was then said that the two settings under "Respecting API rate limits" are to hold for the whole
  application and not for a fetch alone, and that the delay of 1 to 5 seconds is to stand between every two
  requests and not between two matches of a fetch.
- **What the code does now.** `Asker` in `src/fetch/results/site_asker.rs` asks about one match after another with
  the plain `getter`, without `retrying` and without the match fetch delay. `Query::ask` in
  `src/fetch/results/match_result.rs` keeps only "no content" and a result, so an HTTP 429 gives "N/A" for
  "Drop/Disconnect", no message, and the next request at once. `Retry-After` is read and not used. The lookup of a
  Steam ID in `src/gui/steam_ids.rs` and of an account's player name in `src/gui/starting/startup.rs` use the plain
  `getter` too. "Check for drops" marks every recording with a match ID and a profile ID as awaited again, those
  already answered too.
- **Drafts 708 to 723.** `draft_REQUIREMENTS.md` was made anew, as the earlier drafts were adopted. Drafts 708 to
  713: after an HTTP 429 every request is made again once after the wait while the checkbox is ticked, and not
  again while it is unticked or when the second answer is HTTP 429 too. Drafts 714 to 718: when a request for the
  match of a recording is not made again, the asking stops for every recording awaited, they show "N/A", and a
  message says so. Drafts 719 to 723: the request delay stands between every two requests. They would replace
  Requirements 265, 266, 334 to 336, 338 and 339 and the labels of Requirements 263 and 323.
- **Tests.** 284, unchanged. Nothing was built, as the requirements are not in `REQUIREMENTS.md`.
- **Checked.** What the code does now was read from the code; it was not run against ageofempires.com.
  `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.
- **Replaced.** "Requests after loading are not paced, and HTTP 429 shows as "N/A"" of
  [the other six features built: startup, accounts, "Check for drops", asking after loading, the winner](DEVLOG7.md#172704-the-other-six-features-built-startup-accounts-check-for-drops-asking-after-loading-the-winner).
  The code still does so until the drafts are built.

#### Not done

- Nothing of the drafts is built.
- `TERMINOLOGY.md` was not changed: "request" and "request delay" are words of the drafts, and "match fetch delay"
  and "retry wait" still say what the code does.

#### Questions

1. **How long the wait after HTTP 429 lasts.** (a) Always 60 seconds. (b) As now: as long as the answer's
   "Retry-After" header says, and 60 seconds when the answer has none. Proposal: (b).
2. **The two labels.** "Automatically wait and retry after HTTP 429" and "Wait between each API call" are proposed,
   in place of "Automatically wait and retry fetch for remaining recordings after HTTP 429" and "Wait between each
   match fetch".
3. **What is dropped when asking about matches meets HTTP 429.** (a) The whole asking: every recording still
   waiting shows "N/A", no more requests are sent for them, and one message says so. (b) Only that one recording
   shows "N/A", and the next is asked about as usual. Proposal: (a).
4. **One wait for the whole application, or one for each task.** While recordings are fetched, each fetched
   recording is asked about at ageofempires.com at the same time. (a) One request delay and one wait after HTTP
   429 for everything the application sends, so the fetch and the asking take turns. (b) Each task waits by
   itself. (c) One for each site. Proposal: (a).
5. **What shows during a wait after HTTP 429 outside a fetch.** (a) The spinners stay and nothing more is shown.
   (b) "Retrying in n seconds..." is shown too, for instance in the footer bar. Proposal: (a).
6. **"Check for drops" clicked again after a stop.** It asks about every recording held, those already answered
   too, from the first on, so it may meet HTTP 429 again before it reaches the ones left. (a) As now. (b) It asks
   only about recordings that have no answer yet. Nothing is drafted for it.

### 14:43:31: a wait of 60 seconds, a match data fetch asked for by a checkbox, and its progress, drafted

#### What changed

- **Answers.** Of the questions of 14:29:53, in
  [the rate limit settings drafted to hold for every request](#142953-the-rate-limit-settings-drafted-to-hold-for-every-request):
  the wait after HTTP 429 always lasts 60 seconds (1); the two labels are as proposed (2); with automatic retry
  off, the whole batch is dropped (3); match data is fetched only after its batch is loaded, and automatically
  only while a new checkbox is ticked (4); a match data fetch shows "Fetching match data... (n/m)" beside the
  spinner at the top left, and a fetch of recordings "Fetching recs... (n/m)" in place of "Fetching n/m" (5);
  "Check for drops" is hidden while that checkbox is ticked and disabled during a match data fetch (6, in part).
  It was also said that "Cancel Fetch" is to be there for a match data fetch.
- **Drafts 708 to 723** stand as they were written, with their numbers.
- **Drafts 724 to 741** in `draft_REQUIREMENTS.md`. 724: the wait lasts 60 seconds, which would replace
  Requirements 267 to 269. 725 to 730: the checkbox "Automatically fetch outcome data on loaded rec" under
  "Startup" in the "Global" tab, unticked at first; ticked, the match data of a batch is fetched once the whole
  batch is loaded, and unticked, none is fetched for a batch loaded. 731 to 736: the two progress texts, and
  "Retrying in n seconds..." during the wait of a match data fetch. 737 to 739: "Cancel Fetch" for a match data
  fetch. 740 and 741: "Check for drops" hidden and disabled.
- **Words of the drafts.** "Match data" is a recording's "Drop/Disconnect" and, where the recording holds no
  winner, its winner, as ageofempires.com answers; a "match data fetch" asks for it, one recording after another.
- **Tests.** 284, unchanged. Nothing was built.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.

#### How the answers were read

- **Recordings loaded at startup are asked about too** while the new checkbox is ticked, so draft 728 would replace
  Requirement 618. The checkbox was asked for under "Startup", and "Check for drops" is hidden while it is ticked,
  so nothing else could ask about them. It is question 8.
- **A second HTTP 429 after the wait drops the whole batch too,** as a fetch of recordings does by Requirement
  274. The answer spoke of automatic retry off only. It is question 7.
- **One wait for everything stays drafted,** drafts 711 and 720, for requests that can still meet, such as the
  lookup of a Steam ID during a fetch.
- **The message of a fetch stopped for HTTP 429** still shows the date and time that "Retry-After" gave
  (Requirements 276 and 277), though the wait no longer follows that header.
- **"Retrying in n seconds..."** is drafted for a match data fetch as a fetch of recordings shows it. The lookup of
  a Steam ID and of an account's player name show nothing new during their wait.
- **A match data fetch stopped by "Cancel Fetch"** leaves its recordings at "N/A" and shows no message.
- **The spinners in the rows** of the recording list and in the detail pane stay.

#### Not done

- Nothing of the drafts is built.
- `TERMINOLOGY.md` was not changed.

#### Questions

6. **"Check for drops" clicked again after a stop.** Still open: should it ask (a) about every recording held,
   also those already answered, as now, or (b) only about recordings that have no answer yet?
7. **A second HTTP 429 after the wait of 60 seconds, with automatic retry on.** (a) The whole batch is dropped, as
   when automatic retry is off. (b) The application waits 60 seconds again and retries, for as long as it takes or
   until "Cancel Fetch". Proposal: (a), as drafted.
8. **Recordings loaded at startup.** With the new checkbox ticked: (a) their match data is fetched too, after they
   are loaded, or (b) still not? Proposal: (a), as drafted.
9. **The label of the new checkbox.** "Automatically fetch outcome data on loaded rec", as it was given, or
   "Automatically fetch outcome data on loaded recs"? Drafted as given.
10. **Asking again while the new checkbox is ticked.** "Check for drops" is hidden then. After a stop for HTTP 429
    or by "Cancel Fetch" the recordings left show "N/A", and only loading them again asks about them. (a) Leave it
    so. (b) Show "Check for drops" after such a stop, also while the checkbox is ticked.

### 14:53:26: "Check for drops" drafted to ask only where a value is "N/A", and the last answers on the drafts

#### What changed

- **Answers.** Of the questions of 14:43:31, in
  [a wait of 60 seconds, a match data fetch asked for by a checkbox, and its progress, drafted](#144331-a-wait-of-60-seconds-a-match-data-fetch-asked-for-by-a-checkbox-and-its-progress-drafted):
  "Check for drops" asks only about recordings with an "N/A", and one whose "Drop/Disconnect" and outcome are
  both known is not asked about (6); a second HTTP 429 after the wait drops the whole batch (7); recordings
  loaded at startup get their match data too while the new checkbox is ticked (8); the checkbox is labelled
  "Automatically fetch outcome data on loaded recs" (9); while it is ticked, nothing asks again after a stop
  but loading the recordings again (10).
- **Drafts 742 to 744** in `draft_REQUIREMENTS.md`: "Check for drops" fetches the match data of each recording
  held whose "Drop/Disconnect" is "N/A" or whose "Winner" is "N/A", and of no recording that has both. They would
  replace Requirement 680.
- **Draft 725** has the label "... on loaded recs". Drafts 713, 714 and 728 stand as written.
- **Tests.** 284, unchanged. Nothing was built.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.

#### How the answers were read

- **"Outcome" in the answer to question 6 is the winner.** The column "Outcome" shows a value only for the
  selected player; whether a match has an outcome is whether its recording has a winner.

#### Not done

- Nothing of drafts 708 to 744 is built.

#### Questions

11. **A dropped match that has no winner.** For a match with "Drop/Disconnect" "Yes", ageofempires.com gives no
    result, so a recording of it that holds no winner keeps "N/A" as its winner, and "Check for drops" asks about
    it again at every click, with the same answer. (a) Leave it so. (b) Do not ask again about a recording whose
    "Drop/Disconnect" is already "Yes". Proposal: (a), as drafted.

### 14:57:31: a dropped match drafted not to be asked about again

#### What changed

- **Answers.** Of the question of 14:53:26, in
  ["Check for drops" drafted to ask only where a value is "N/A", and the last answers on the drafts](#145326-check-for-drops-drafted-to-ask-only-where-a-value-is-na-and-the-last-answers-on-the-drafts):
  a match with "Drop/Disconnect" "Yes" necessarily has no result at ageofempires.com, so there is no use in
  asking about it again (11).
- **Draft 743** now leaves out a recording whose "Drop/Disconnect" is "Yes", and **draft 745** is new: "Check for
  drops" fetches no match data for such a recording. No question on drafts 708 to 745 is open.
- **Tests.** 284, unchanged. Nothing was built.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.

#### Not done

- Nothing of drafts 708 to 745 is built: they are not in `REQUIREMENTS.md`, and it was not asked that they be
  built as drafts.

### 15:01:35: the standing requirements that the drafts replace or change, listed

#### What changed

- **Why.** It was asked which requirements are to be rescinded and which changed once drafts 708 to 745 are taken
  in.
- **The list** stands in `draft_REQUIREMENTS.md` before its questions. To rescind: Requirements 101, 265 to 269,
  334 to 336, 338, 339, 618 and 680. To change: 263, 270, 274, 323, 326, 329 to 333, 337, 657, 672, 674, 675 and
  679. To look at: 276 and 277.
- **Found while listing.** Requirements 657, 674 and 675 show a spinner "while ageofempires.com has not yet
  answered"; a recording that is never asked about would then show it for good, so they are listed to be
  reworded.
- **Corrects.** The draft file said, since 14:43:31, that Requirements 656 and 677 would hold only while the new
  checkbox is ticked. They hold either way: a recording is shown before any answer. The note now names 672 alone.
- **Tests.** 284, unchanged. Nothing was built.
- **Checked.** Every requirement that names HTTP 429, a wait, a delay, the progress, "Cancel Fetch", "Check for
  drops", a spinner or an answer of ageofempires.com was read again. `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`.

### 16:01:47: Rule 31: requirements in the order of their numbers

#### What changed

- **Why.** Requirements 677 to 680 were looked for after 676 and not found there: each stands in the section of
  its subject. A rule was asked for, to be added to `RULES.md` at once.
- **Rules.** Rule 31 is new: "Requirements must be in order of their numbers."
- **Order before headings.** It was said with the rule that where categories and headings cannot be kept without
  going out of order, there will be no categories and headings.
- **The draft file.** Draft 724, the wait of 60 seconds, stood after draft 713; it now stands after draft 723,
  under a heading of its own. Drafts 708 to 745 are in order and keep their headings.
- **`REQUIREMENTS.md` breaks the rule in 7 places,** where a number is lower than the one before it: 521 after
  547, 619 after 680, 621 after 678, 653 after 666, 656 after 667, 671 after 677, and 694 after 707. It was not
  changed (Rule 2).
- **Tests.** 284, unchanged. No code was changed.
- **Checked.** The numbers at the start of the lines of `REQUIREMENTS.md` and `draft_REQUIREMENTS.md` were read in
  turn by a command. `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `RULES.md`. `draft_REQUIREMENTS.md`. `DECISIONS.md`. `DEVLOG8.md` was started, as this section
  would have taken part 7 past 1000 lines: the day 2026-12-21 moved whole from `DEVLOG7.md`, and the links to its
  sections in `DECISIONS.md` were mended.

#### Not done

- `REQUIREMENTS.md` is not in order; only the chief developer may change it.
- `check-rules.sh` does not check Rule 31.

#### Questions

1. **A check for Rule 31.** Should `check-rules.sh` fail where a requirement's number is not higher than the one
   before it? It would fail now, at the 7 places above, until `REQUIREMENTS.md` is in order. Proposal: yes, added
   once the file is in order.

### 16:05:04: every requirement in the draft file, in order, without headings

#### What changed

- **Why.** It was asked that `draft_REQUIREMENTS.md` hold every requirement, all in order. It was asked why the
  order had been broken, and said that categories and headings were never asked for.
- **Why the order was broken.** Each time requirements were drafted, they were put under a heading of their
  subject, and a later draft on a subject that had a heading already was put under it, among lower numbers. The
  headings were chosen while drafting; nothing asked for them.
- **The draft file** is now one list: Requirements 0 to 745, each in the place of its number, with no heading but
  the title. It is meant to take the place of the whole of `REQUIREMENTS.md`. It was made by a command from
  `REQUIREMENTS.md` as it stands, with the requirements rescinded there today, and from drafts 708 to 745.
- **Kept beside the requirements.** A few lines at the top on what the file is and on four words of Requirements
  708 to 745, and the two lines before Requirement 310 that say what a button is.
- **Left out.** The 94 headings, and three notes of earlier drafts: on what Requirements 566 to 571 would
  replace, on the rule that the winner by the recording replaced, and on a team with one player who resigned.
  The questions on the drafts and their answers, which the file held, stand in the sections of today.
- **Changed against `REQUIREMENTS.md`,** as listed at
  [15:01:35](#150135-the-standing-requirements-that-the-drafts-replace-or-change-listed): 263 and 323 have the new
  labels, so 708 and 719, which only gave those labels, are marked rescinded; 270 and 274 name the wait of
  Requirement 709; 326, 329 to 333 and 337 say "request delay"; 657, 674 and 675 show the spinner while a
  recording is awaited; 672 is asked for by a match data fetch; 679 has the button while the checkbox of
  Requirement 725 is unticked; 680 is marked rescinded.
- **Tests.** 284, unchanged. Nothing was built.
- **Checked.** A command read the numbers of the file in turn: 744 requirements, none out of order, the only gap
  from 661 to 664. No line but the title starts with `#`. `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.
- **Replaced.** "Order before headings" of
  [16:01:47](#160147-rule-31-requirements-in-the-order-of-their-numbers): requirements have no categories and
  headings at all.

#### Not done

- `REQUIREMENTS.md` is as it was: out of order in 7 places, and with its headings.
- Numbers 662 and 663 are not in the list. They were drafts withdrawn on 2026-12-20 and never requirements.
- One line of the list is 123 characters long, as it is in `REQUIREMENTS.md`.

#### Questions

2. **Numbers 662 and 663.** Should the list hold them as "(RESCINDED.)", so that no number is missing? Proposal:
   no, as they never were requirements.
3. **Requirements 708 and 719.** They only gave the new labels of the two checkboxes, which Requirements 263 and
   323 now give themselves. Is "(RESCINDED.)" right for them, or should 263 and 323 keep the old labels and 708
   and 719 stand?

### 16:05:55: the draft file holds requirements only, 0 to 745 with no number missing

#### What changed

- **Why.** It was asked that everything that is not a requirement be taken out of `draft_REQUIREMENTS.md`: open
  questions, comments, remarks, headings and categories; and that all 745 requirements stand there, in order.
- **The draft file** has 746 numbered requirements, 0 to 745, and no other line: no title, no heading, no note.
- **Answers.** Of the questions of
  [16:05:04](#160504-every-requirement-in-the-draft-file-in-order-without-headings): numbers 662 and 663 stand in
  the list as "(RESCINDED.)", as all 745 were asked for (2). Question 3, on Requirements 708 and 719, was not
  answered; they stand as "(RESCINDED.)".
- **Taken out.** The lines at the top on what the file is and on the words "request", "request delay", "match
  data" and "match data fetch", and the two lines that say what a button is, which `TERMINOLOGY.md` says too.
- **Tests.** 284, unchanged. Nothing was built.
- **Checked.** A command read the file: each numbered line holds the number after the one before it, from 0 to
  745, and no line is other than a requirement or the rest of one. `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.

#### Not done

- "Request", "request delay", "match data" and "match data fetch" are defined nowhere now; they belong in
  `TERMINOLOGY.md` once Requirements 708 to 745 are taken in.
- `REQUIREMENTS.md` is as it was.

#### Questions

3. **Requirements 708 and 719.** Still open: they only gave the new labels of the two checkboxes, which
   Requirements 263 and 323 now give themselves. Is "(RESCINDED.)" right for them?

### 17:03:15: every requirement of the draft file read against Requirements 696 to 745

#### What changed

- **Why.** It was asked that the changes recommended on account of the new Requirements 696 to 745 be applied to
  every requirement of `draft_REQUIREMENTS.md`.
- **The draft file was not changed.** Those changes stood in it already, since
  [16:05:04](#160504-every-requirement-in-the-draft-file-in-order-without-headings): 680, 708 and 719 rescinded,
  and 263, 270, 274, 323, 326, 329 to 333, 337, 657, 672, 674, 675 and 679 reworded.
- **Every requirement was read again.** The 191 standing requirements before 696 that speak of a fetch, a request,
  a wait, a delay, progress, "Cancel Fetch", a spinner, "Drop/Disconnect", "Winner", "Outcome", startup, the
  Options window or one of the two sites were read against 696 to 745. No other one is contradicted by them.
  Requirements 696 to 707, on events and colours in the chat, contradict no earlier requirement.
- **Answers.** Of question 3 of
  [16:05:55](#160555-the-draft-file-holds-requirements-only-0-to-745-with-no-number-missing): the recommended
  changes are to stand, so Requirements 263 and 323 carry the new labels and 708 and 719 are rescinded.
- **Tests.** 284, unchanged. Nothing was built.
- **Checked.** A command listed each requirement that names a rescinded one: only 180 and 207, which name 167,
  rescinded before today. `bash .github/scripts/check-rules.sh` was run.

#### Not done

- Contradictions among requirements before 696 were seen and left as they are, as they do not come from 696 to
  745: 543 and 545 against 694 and 695; 105, 115, 122 and 249 against 624 to 629; 32 against 566 to 570; 521
  against 671; 180 and 207 name the rescinded 167.

### 19:02:39: every request passes one gate, and match data is fetched as a job of its own

#### What changed

- **Why.** Requirements 709 to 745 were taken into `REQUIREMENTS.md`, with the rewording of 263, 270, 274, 323,
  326, 329 to 333, 337, 657, 672, 674, 675 and 679, and were to be built by `ub-mode`: every new requirement
  built, no function with a CRAP score over 10, no duplication of 0.8 or more, mutator run, no dead code, every
  test passing.
- **The gate.** `Gate` in `src/fetch/http.rs` is the one place every request passes through: the requests of a
  fetch, of a match data fetch, for a Steam ID and for the player name of an account. It lets one request through
  at a time. Before a request it sleeps until the request delay has passed since the answer before it
  (Requirements 720 to 723). A request answered with HTTP 429 is made again after 60 seconds while the checkbox is
  ticked, once, and no other request is sent meanwhile (709 to 713, 724). The window hands the gate the two
  settings on every frame. `retrying`, `Pacing`, `Told::Before`, `Stage::Retrying` and the seconds of `RetryAt`
  are gone; the time of "Retry-After" is still shown in the message of a fetch that stopped.
- **The wait is shown whichever request waits.** `Gate::retrying` gives "Retrying in n seconds..." and the window
  shows it beside a spinner, also when no fetch runs, as during the lookup of a Steam ID (270, 736).
- **The match data fetch.** `fetch_match_data` in `src/fetch/results/match_data.rs`, which takes the place of
  `site_asker.rs`, asks about one recording after another as a job of `loader.rs`: it shows "Fetching match
  data... (n/m)" where a fetch shows its progress, has "Cancel Fetch", and stops at an HTTP 429 that is not made
  again, with the message "Fetching match data stopped, as the server received too many requests (HTTP 429).
  Recordings not asked about: n." (714 to 718, 732 to 739). When it ends, every recording still awaited shows
  "N/A". A job of `loader.rs` ends as a `Done`: a batch loaded, or a match data fetch ended.
- **When match data is fetched.** `Options::match_data` is the checkbox "Automatically fetch outcome data on
  loaded recs", directly after "Open local recs on app startup", unticked at first (725 to 727). Ticked, the
  recordings of each batch loaded are awaited once the whole batch is held, startup included, and the fetch
  starts when no other job runs (728 to 730); "Check for drops" is then not shown (740). Unticked, the button
  awaits each recording whose "Drop/Disconnect" is "N/A", or "No" with no winner held (742 to 745), and is
  disabled while any recording is awaited (741). A fetch of recordings no longer asks about matches itself.
- **Texts.** A fetch shows "Fetching recs... (n/m)" (731). The checkboxes read "Automatically wait and retry
  after HTTP 429" and "Wait between each API call" (263, 323).
- **Settings kept.** `Options::fetch_delay` is now `request_delay`; a saved `fetch_delay` is still read.
- **Tests reach the window through one seam.** `Window::on` takes a `Net`: the gate, the function that makes a
  sender of requests and the function that sleeps. It takes the place of `Window::asking`.
- **Five functions scored over 10 before anything was built,** in code this change did not touch, and were
  mended: `Window::choose` has one arm less, as a column moved and a column widened are one `Choice::Arrange`,
  carried out by `Arrangement::arrange`; the CRC table of `writing.rs` is made when first used, so that the tests
  run it, and has no branch; `Making::poll`, `read` in `steam.rs` and `Column::order` got a test each, Tests 311,
  308 and 309.
- **Simpler after the mutation run.** Where a fault put in on purpose went unnoticed, the code was made smaller
  before a test was added: the message counts "Recordings not asked about: n." and has no singular;
  `fetch_match_data` tells the progress after each answer, so that only `asking` in `loader.rs` says where it
  starts; `Gate::retrying` reads the seconds left as a `NonZeroU64`; `Collection::answered` goes by the path
  alone; `noticed` in `window.rs` is the one place that makes the notice from its lines.
- **Dead code.** `Step::working` and `load_decided` were called by tests only and are gone; the tests call
  `Step::working_for` and `load_held`.
- **Tests.** 319, up from 284. Changed in place: Test 58 (the new progress text), 70 to 72 (the wait of 60
  seconds, its text and no second request while unticked, now by the gate), 93 to 95 (`working_for`), 122 and
  125 to 128 (the request delay; 128 tested the rescinded Requirement 336), 146 (the new label), 234 and 236
  (their helper), 267 (the checkbox ticked), 269 (a fetch sends no request about a match), 271 (Requirement
  742) and 275 (Requirement 730). New: Tests 283 to 287 on the gate, 288 to 294 on the match data fetch and
  "Check for drops", 295 to 302 on the match data fetch in the window, 303 to 305 on the checkbox, 306 and 307
  on a request other than a fetch's, 308 to 311 as named above, and 312 to 317, which the mutation run asked
  for: the wait no longer shown when over, no spinner after an answer that does not say, a request of a match
  data fetch made again, no delay while unticked, and the progress of loading at its start and counted. Test 310
  checks the CRC-32 a zip file holds against the known value for "123456789". The rule tests are Tests 318 and
  319.
- **Checked.** `cargo test`: 315 passed, 4 ignored; `cargo test -- --ignored`: 4 passed. `cargo clippy
  --all-targets`: no warning. crapper on `src`: 574 functions, the highest score 9.4, of `Window::choose`. dryer
  on `src` and `tests` at 0.8: no duplicate. mutator on the code this change wrote or moved, which is `http.rs`,
  `match_data.rs`, `match_result.rs` and `loader.rs` whole and the changed lines of `window.rs`, `options.rs`,
  `list.rs` and `writing.rs`: 56 faults, 52 noticed by a failing test, 4 that do not compile, none unnoticed.
  The copies were tested one at a time at low priority, with every proxy set to 127.0.0.1, and no line that
  opens a dialog or starts a program was changed. The tools took about 9 GB of disk. `TESTS.md` was compared
  with the tests by a command: 319 tests, no gap, every file and line right. `bash
  .github/scripts/check-rules.sh` passed.
- **Documents.** `TESTS.md`: every test above, and the lines of the tests in the files changed. `MAINTAINER.md`:
  the match data fetch, the gate, the 429, `Done`, `Choice::Arrange`, the test files, the table of files, and
  how crapper and mutator must be run on this project. `TERMINOLOGY.md`: "match data", "match data fetch",
  "request", "request delay" and "gate" added, "awaited" and "retry wait" changed, "match fetch delay" removed.
  `DECISIONS.md`. `Cargo.toml`: the test file `tests/asking/data_fetch_shown.rs`.
- **Replaced.** The match fetch delay between matches, and the retry wait as "Retry-After" says, of
  [2026-12-12 14:27:00](DEVLOG5.md#142700-the-match-fetch-delay-built-and-recordings-shown-as-they-are-fetched)
  and
  [2026-12-07 19:50:57](DEVLOG3.md#195057-the-save-folder-too-few-matches-the-player-card-cleared-and-the-retry-wait);
  the asking on a thread of its own after every load, of
  [2026-12-20 17:27:04](DEVLOG7.md#172704-the-other-six-features-built-startup-accounts-check-for-drops-asking-after-loading-the-winner).

#### How the requirements were read

- **The recording whose request was refused counts as not asked about** (718): with 3 recordings and a 429 for
  the second, the message says 2.
- **A cancelled match data fetch shows no message;** its recordings show "N/A" (739).
- **n of the progress** (734) is the number of recordings answered about; it is 0 during the first request.
- **A match data fetch waits for every batch that is waiting.** Files dropped while a batch loads are loaded
  first; then one match data fetch asks about all of them (729).
- **A match data fetch follows a fetch of recordings that a 429 stopped** (728). Its own message, if it stops
  too, is shown under the message of the fetch.
- **Ticked, every recording of a batch is asked about,** also one that holds a winner, as its "Drop/Disconnect"
  is "N/A" until ageofempires.com has answered (728). A recording with no match ID or no profile ID is not.
- **A wait of a lookup cannot be cancelled:** "Cancel Fetch" is shown only for a fetch and a match data fetch.
- **Requirements 656, 673 and 677,** which have a recording shown before ageofempires.com has answered, hold of
  themselves now, as nothing is asked before the batch is shown.

#### Obstacles met, and how they were solved

- **crapper and mutator walk `deletion/`,** where old copies of the project lie. The first run of crapper built
  three of them with coverage and scored their functions too. Both tools were then given `src` alone.
- **The first mutation run reported every fault as noticed, and none was.** mutator leaves the folder `build/`
  out of the copy it tests in, so the copy did not compile, which counts as a test failing. One fault was put
  into the real file by hand, and every test passed; that showed it. The run was made again with a test command
  that first copies `build/resources.rs` into the copy, and each fault's result was read: 4 of the faults do not
  compile by themselves, every other one counted as noticed was noticed by a failing test.
- **14 faults went unnoticed in that second run.** 5 were removed by the smaller code named above, 6 by the new
  Tests 312 to 317, and 3 by tests that checked too little: Test 128 rounded the sleep to whole seconds, Test
  288 refused the first request, where a count that adds and one that subtracts agree, and Test 302 passed with
  a button that was disabled all along. A third run found Test 306 to depend on which of two requests came
  first; it now checks both names.
- **A build of every test at once ran out of memory** once, with 16 jobs. The builds after it ran with 6 jobs.
- **A disabled button is told by its colour** in the tests: egui fades what it draws for it and marks it in no
  other way, so `Driver::faded` reads the text's colour.
- **The report's progress window could be tested without making Explorer open,** as `progress::show` only hands
  the report over; it is `finished` in `report.rs` that opens the folder and the support page.

#### Not done

- The tests were written with the code or after it, not before it. They were seen to fail only as far as the
  faults of mutator reach them.
- The window was not looked at by hand, and no request was sent to a real server.
- 4 faults stand on lines that no test runs, as before this change: `now`, `checked` and `getter` in `http.rs`,
  which send the real request, and the line of `Window::report_player` that says whether the Steam ID is still
  looked up.
- mutator was not run on the files this change did not touch.
- `make_report`, `Window::with`, `Window::on` and `Window::starting_in` are still called by tests only: the
  first by an earlier decision, the others as the way the tests reach the window.
- The first run of crapper left about 3 GB of builds in `deletion/prune-scratch-2026-12-20/`, in `tool/target/`
  and `work/target/`. `target/` holds 3.1 GB in `llvm-cov-target/` and 2.4 GB in `mutation-target/` from the
  runs. Nothing was deleted.
- The question whether `check-rules.sh` is to check Rule 31 is still open.

#### Questions

1. **The number in the message of a match data fetch that stopped.** It counts the recording whose request was
   answered with HTTP 429 too: with 3 recordings and a 429 for the second, it says "Recordings not asked about:
   2." Should that recording count, as nothing is known of it, or only the recordings no request was sent for,
   which would give 1? It is proposed to keep counting it.
2. **A wait that no button ends.** When the lookup of a Steam ID or of an account's player name is answered with
   HTTP 429, "Retrying in n seconds..." is shown for 60 seconds, a fetch started meanwhile waits behind it, and
   "Cancel Fetch" is not shown until that fetch has its turn. Should a button end such a wait? It is proposed to
   leave it, as a lookup sends one request.
3. **Functions that only tests call.** `Window::with`, `Window::on` and `Window::starting_in` give the tests a
   window with made-up options, servers and folders, and `make_report` lets a report be tested with fewer than 5
   matches. Do they count as dead code, to be removed with the tests that need them? It is proposed that they
   stay.
4. **The code that sends the real request.** `getter`, `checked` and `now` in `http.rs` are run by no test, as
   no test reaches the network. Should tests run them against a server on 127.0.0.1 that the test itself
   starts? It is proposed to leave them, as they have not changed.
