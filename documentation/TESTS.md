# Tests

This project strives to have sensible testing. The goal is not to have 100% test coverage but to have tests which _sufficiently_ ensure the functional completeness, functional correctness, maintainability, and accessibility of aoe2-rec-parser. For more guidelines on software quality and accessibility, see [ISO/IEC 25010:2011](https://cdn.standards.iteh.ai/samples/35733/2ca18b477b7845a5b8cae39d6de0c098/ISO-IEC-25010-2011.pdf), [ISO/IEC 25010:2023](https://cdn.standards.iteh.ai/samples/78176/13ff8ea97048443f99318920757df124/ISO-IEC-25010-2023.pdf) and [WCAG 2.2](https://www.w3.org/TR/WCAG22/).

This document lists each test, its purpose, and in which test file it resides. This document is an effort to mitigate redundant tests and ensure test quality. It is intended as an aid in the trouble-shooting of potential false positives.

Test descriptions must remain brief and parameters (eg. Purpose) may not exceed 120 characters. Tests are ordered in order of their execution.

The test report names each test by its number here, such as "Test 15 failed": a test's number is its place in the order
the tests run. So when a test is added, removed or moved, renumber this document to match.

<!--
Each test has an entry of this form, after the table of contents, in the order the tests run:

## Test N

### File residence:
`path/to/test_file`, lines 24-26

### Purpose:
Verify that ... (Req. 3, 4).

### Assertion expectation:
What must hold for the test to pass.
-->

## Table of contents per category


Functional completeness & correctness tests:

- [Test 1](#test-1): pooled APM without a chosen player
- [Test 2](#test-2): a player in several recordings can be picked
- [Test 3](#test-3): win rates leave out games without a winner
- [Test 4](#test-4): exported values are separated by commas
- [Test 5](#test-5): the text of Support
- [Test 6](#test-6): the link of Support
- [Test 7](#test-7): Donate opens Ko-fi
- [Test 8](#test-8): About's first line
- [Test 9](#test-9): About's second line
- [Test 10](#test-10): the link of the Game Content Usage Rules
- [Test 11](#test-11): the link of the source
- [Test 12](#test-12): the link of aoc-mgz
- [Test 13](#test-13): no text of the Help windows overlaps
- [Test 14](#test-14): the victory condition is shown
- [Test 15](#test-15): the starting age is shown
- [Test 16](#test-16): the starting resources are shown
- [Test 17](#test-17): the population limit is shown
- [Test 18](#test-18): the game speed is shown as a number
- [Test 19](#test-19): the map size is shown
- [Test 20](#test-20): the reveal map setting is shown
- [Test 21](#test-21): the AI difficulty is shown
- [Test 22](#test-22): locked teams are shown
- [Test 23](#test-23): locked speed is shown
- [Test 24](#test-24): the treaty length is shown
- [Test 25](#test-25): allowed cheats are shown
- [Test 26](#test-26): the full tech tree setting is shown
- [Test 27](#test-27): a player's civilization is named
- [Test 28](#test-28): a player's rating is read
- [Test 29](#test-29): chat on channel 1 was sent to all
- [Test 30](#test-30): chat on channel 0 was sent to the team
- [Test 31](#test-31): a taunt is shown as its text in brackets after its number
- [Test 32](#test-32): chat before the game started is left out
- [Test 33](#test-33): the selected player's name is shown
- [Test 34](#test-34): the selected player's profile ID is shown
- [Test 35](#test-35): a Steam ID not found is N/A
- [Test 36](#test-36): "Winner" is shown after "Ranked"
- [Test 37](#test-37): the first sample gives its date and length
- [Test 38](#test-38): the second sample gives its date and length
- [Test 39](#test-39): the third sample gives its date and length
- [Test 40](#test-40): date played is shown as ISO date and time in UTC
- [Test 41](#test-41): game length is the in-game time of every sync
- [Test 42](#test-42): skipped recordings are named
- [Test 43](#test-43): new recordings replace by default
- [Test 44](#test-44): loading shows its progress
- [Test 45](#test-45): the window has its title
- [Test 46](#test-46): Clear removes every recording
- [Test 47](#test-47): Remove selected removes the ticked recordings
- [Test 48](#test-48): "Dismiss errors" removes the skipped warning
- [Test 49](#test-49): the selected player cleared by Clear
- [Test 50](#test-50): the selected player cleared as a fetch starts
- [Test 51](#test-51): a saved "Downloads" is "Local"
- [Test 52](#test-52): Custom saves in its folder
- [Test 53](#test-53): Local by default
- [Test 54](#test-54): Local with no savegame folder says so
- [Test 55](#test-55): the match list asked for is that of ranked 1v1 Random Map
- [Test 56](#test-56): another player's recording when the player's is missing
- [Test 57](#test-57): a match with no recording is named
- [Test 58](#test-58): fetching shows its progress
- [Test 59](#test-59): the number to fetch is 50 at first
- [Test 60](#test-60): a number typed below 1 is 1
- [Test 61](#test-61): a number typed above 100 is 100
- [Test 62](#test-62): the number to fetch is kept as saved
- [Test 63](#test-63): a 429 names the matches not fetched
- [Test 64](#test-64): a fetch selects the profile ID's player
- [Test 65](#test-65): a fetched player's name is ageofempires.com's
- [Test 66](#test-66): HTTP status 429 is too many requests
- [Test 67](#test-67): a failed fetch selects its player
- [Test 68](#test-68): a fetch says it reads the match list
- [Test 69](#test-69): waiting and retrying is on by default
- [Test 70](#test-70): the wait lasts 60 seconds
- [Test 71](#test-71): the wait shows the seconds left
- [Test 72](#test-72): unticked, a 429 is not made again
- [Test 73](#test-73): a Retry-After date in the message
- [Test 74](#test-74): no win streak is told
- [Test 75](#test-75): a streak is held beyond the limit
- [Test 76](#test-76): a loss within the streak is named
- [Test 77](#test-77): the win streak read is kept
- [Test 78](#test-78): a win streak fetch says it reads the streak
- [Test 79](#test-79): a report takes only the player's recordings
- [Test 80](#test-80): Elo deflation takes matches under 10 minutes
- [Test 81](#test-81): no violating match says so
- [Test 82](#test-82): forbidden characters become "_"
- [Test 83](#test-83): the matches are listed oldest first
- [Test 84](#test-84): replay_files.zip holds each recording
- [Test 85](#test-85): disconnect abuse tells of the win streak
- [Test 86](#test-86): the disconnects within the streak are told
- [Test 87](#test-87): with no win streak, the disconnects are told
- [Test 88](#test-88): the body starts with the player
- [Test 89](#test-89): zip files filled oldest first
- [Test 90](#test-90): zip files no longer made are removed
- [Test 91](#test-91): more than 5 zip files are warned of
- [Test 92](#test-92): disconnect abuse names each zip file
- [Test 93](#test-93): the first progress line
- [Test 94](#test-94): the second progress line
- [Test 95](#test-95): the third progress line
- [Test 96](#test-96): the progress lines in order
- [Test 97](#test-97): finding the matches is done first
- [Test 98](#test-98): the zip step is done once the zip is written
- [Test 99](#test-99): the draft step is done once the body is made
- [Test 100](#test-100): fewer than 5 matches are not enough data
- [Test 101](#test-101): custom names the zip files
- [Test 102](#test-102): custom with nothing ticked says so
- [Test 103](#test-103): custom leaves the subject empty
- [Test 104](#test-104): the tooltip of elo deflation
- [Test 105](#test-105): the tooltip of disconnect abuse
- [Test 106](#test-106): the tooltip of custom
- [Test 107](#test-107): ranked 1v1 by default
- [Test 108](#test-108): the kind of matches is kept as saved
- [Test 109](#test-109): a cancelled fetch asks for no more recordings
- [Test 110](#test-110): fetch by profile ID shows its window
- [Test 111](#test-111): "+" raises the number to fetch
- [Test 112](#test-112): "-" lowers the number to fetch
- [Test 113](#test-113): a second heading click reverses the sort
- [Test 114](#test-114): "Remove" removes its row
- [Test 115](#test-115): "Remove selected" removes the ticked
- [Test 116](#test-116): a selected row is shown in the detail pane
- [Test 117](#test-117): a file not loaded is named
- [Test 118](#test-118): "Dismiss errors" removes the messages
- [Test 119](#test-119): Ctrl+O shows where to open from
- [Test 120](#test-120): "Options" shows its window
- [Test 121](#test-121): a picked player is counted
- [Test 122](#test-122): the slider stands after the delay checkbox
- [Test 123](#test-123): "replace" removes those held when the first is shown
- [Test 124](#test-124): an arriving recording stands where the sort puts it
- [Test 125](#test-125): the request delay is at least 1 second
- [Test 126](#test-126): the request delay is at most 5 seconds
- [Test 127](#test-127): the request delay starts at 1 second
- [Test 128](#test-128): a request waits the request delay
- [Test 129](#test-129): save version 64.3 gives its players
- [Test 130](#test-130): save version 37 gives its map size
- [Test 131](#test-131): save version 37 gives its AI difficulty
- [Test 132](#test-132): a real recording of save version 64.3 is read
- [Test 133](#test-133): exported recordings give "Has chats"
- [Test 134](#test-134): "Outcome" is "Victory" for a win
- [Test 135](#test-135): "Outcome" is "Defeat" for a loss
- [Test 136](#test-136): "Outcome" is "N/A" with no outcome
- [Test 137](#test-137): "APM" shows the selected player's APM
- [Test 138](#test-138): "Downloads" is shown when the window opens
- [Test 139](#test-139): an unticked column is not shown
- [Test 140](#test-140): "Game version" is hidden at first
- [Test 141](#test-141): more than two teams of one are "Free for all"
- [Test 142](#test-142): a "Ranked" has its icon
- [Test 143](#test-143): the map of the detail pane has its picture
- [Test 144](#test-144): a civilisation of the player table has its picture
- [Test 145](#test-145): a map without a picture is shown by name
- [Test 146](#test-146): the retry checkbox stands under that header
- [Test 147](#test-147): the column checkboxes stand under "Columns"
- [Test 148](#test-148): the column checkboxes stand in two columns
- [Test 149](#test-149): "Table" has the header "Display"
- [Test 150](#test-150): the drop-down menu has its three choices
- [Test 151](#test-151): a dragged heading moves its column
- [Test 152](#test-152): a dragged border changes the width
- [Test 153](#test-153): the order of the columns is kept
- [Test 154](#test-154): a cell's content stands at its left
- [Test 155](#test-155): the down arrow key selects the recording below
- [Test 156](#test-156): the up arrow key selects the recording above
- [Test 157](#test-157): a win rate is followed by wins and recordings counted
- [Test 158](#test-158): sorting by "Outcome" puts "Victory" before "Defeat"
- [Test 159](#test-159): sorting by "Outcome" puts "Defeat" before "N/A"
- [Test 160](#test-160): the APM of the player table is "N/A" under ten seconds
- [Test 161](#test-161): "Report player" has its normal icon
- [Test 162](#test-162): "Report player" has its hover icon
- [Test 163](#test-163): "Report player" has its active icon
- [Test 164](#test-164): a click with Shift unticks every other recording
- [Test 165](#test-165): a click with Ctrl unticks the recordings with that value
- [Test 166](#test-166): a click with Ctrl and Shift leaves the others as they were
- [Test 167](#test-167): the search bar stands below the player card
- [Test 168](#test-168): a recording matches part of a civilisation
- [Test 169](#test-169): a recording matches part of its game version
- [Test 170](#test-170): a recording matches part of its game type
- [Test 171](#test-171): a recording matches part of its team format
- [Test 172](#test-172): a hidden selected recording is unselected
- [Test 173](#test-173): one recording held is "1/1 match"
- [Test 174](#test-174): "Time" has "24 hours" and "12 hours"
- [Test 175](#test-175): "24 hours" is the choice at first
- [Test 176](#test-176): "12 hours" shows AM or PM
- [Test 177](#test-177): "Time" has the menu "Time zone"
- [Test 178](#test-178): the first time zone is "UTC"
- [Test 179](#test-179): the second time zone is "Local"
- [Test 180](#test-180): then the whole hours in their order
- [Test 181](#test-181): a known name follows in brackets
- [Test 182](#test-182): "UTC" is the choice at first
- [Test 183](#test-183): "Local" is the computer's time zone
- [Test 184](#test-184): "Time" has the menu "Date"
- [Test 185](#test-185): the first date form is "YYYY-MM-DD"
- [Test 186](#test-186): then the three other forms
- [Test 187](#test-187): "YYYY-MM-DD" is the choice at first
- [Test 188](#test-188): a date played is shown in the form chosen
- [Test 189](#test-189): "Global" has the header "UI"
- [Test 190](#test-190): "Brief" and "Verbose" stand after "Labels"
- [Test 191](#test-191): "Brief" is the choice at first
- [Test 192](#test-192): "Verbose" writes a game type out
- [Test 193](#test-193): "Verbose" writes "APM" out
- [Test 194](#test-194): "Verbose" joins a team format by " vs "
- [Test 195](#test-195): the time choices hold in the detail pane
- [Test 196](#test-196): a report's text gives a date played in UTC
- [Test 197](#test-197): a time zone without a name is shown by its offset
- [Test 198](#test-198): the time zones have their known names
- [Test 199](#test-199): "Time" has the checkbox of daylight savings
- [Test 200](#test-200): "Verbose" writes "N/A" as "Not available"
- [Test 201](#test-201): Europe's summer time runs between its last Sundays
- [Test 202](#test-202): North America's summer time runs between its Sundays
- [Test 203](#test-203): the summer time of AEST runs over the new year
- [Test 204](#test-204): the summer time of NZST runs over the new year
- [Test 205](#test-205): a summer date is followed by the summer name
- [Test 206](#test-206): "Local" follows the computer's summer time while ticked
- [Test 207](#test-207): daylight savings is disabled without summer time
- [Test 208](#test-208): "Time" has the checkbox "Show seconds"
- [Test 209](#test-209): a time of day is shown without seconds while unticked
- [Test 210](#test-210): a player who typed "black death" won
- [Test 211](#test-211): the opponent of a player who typed "black death" lost
- [Test 212](#test-212): a cheat code decides no outcome in a match without cheats
- [Test 213](#test-213): "Export raw text" stands last in the menu
- [Test 214](#test-214): the raw text is named as the recording with the ending ".txt"
- [Test 215](#test-215): the raw text starts with the part "Header"
- [Test 216](#test-216): the part "Header" gives each row of the match data
- [Test 217](#test-217): the part "Header" gives each player on a line
- [Test 218](#test-218): the part "Header" says that the rest is left out
- [Test 219](#test-219): a line starts with the game time of its operation
- [Test 220](#test-220): a line names the kind of its operation
- [Test 221](#test-221): the line of an action names its player
- [Test 222](#test-222): the line of an action names a known kind
- [Test 223](#test-223): the line of an action gives the number of an unknown kind
- [Test 224](#test-224): the line of a cheat code gives its text
- [Test 225](#test-225): the line of the postgame block gives its bytes
- [Test 226](#test-226): the button "Filter" opens a window titled "Filter"
- [Test 227](#test-227): the left knob sets the minimum game length
- [Test 228](#test-228): the right knob sets the maximum game length
- [Test 229](#test-229): the left end of the slider is no game length
- [Test 230](#test-230): a game length typed left of the slider becomes the minimum
- [Test 231](#test-231): the minimum game length is none at the start
- [Test 232](#test-232): the maximum game length is 100 hours at the start
- [Test 233](#test-233): a recording shorter than the minimum is not shown
- [Test 234](#test-234): "Winner" shows the winner of a site result
- [Test 235](#test-235): HTTP 204 is told apart as no content
- [Test 236](#test-236): Drop/Disconnect is "No" for a result
- [Test 237](#test-237): the items of the menu stand in their order
- [Test 238](#test-238): "Open containing folder" selects the file
- [Test 239](#test-239): the page of a match on ageofempires.com
- [Test 240](#test-240): the page of a match on aoe2insights.com
- [Test 241](#test-241): the page of a match on aoe2companion.com
- [Test 242](#test-242): the report window offers its four choices
- [Test 243](#test-243): the groups are oldest first
- [Test 244](#test-244): Chat messages with nothing ticked says so
- [Test 245](#test-245): Chat messages lists each match
- [Test 246](#test-246): a ticked message is quoted under its match
- [Test 247](#test-247): Chat messages has its tooltip
- [Test 248](#test-248): Chat messages has its subject
- [Test 249](#test-249): clicking a chat message of the player ticks it
- [Test 250](#test-250): Chat messages for a player without chat says so
- [Test 251](#test-251): a team that lost one player still wins
- [Test 252](#test-252): "Match ID" is hidden at first
- [Test 253](#test-253): the save folder offers "Local" and "Custom"
- [Test 254](#test-254): one of two duplicates dropped together is loaded
- [Test 255](#test-255): a duplicate replaced gives no message
- [Test 256](#test-256): a recording fetched replaces its duplicate
- [Test 257](#test-257): the "Table" tab has "Allow duplicate matches in the table"
- [Test 258](#test-258): another date played is no duplicate
- [Test 259](#test-259): "Skip compression when possible" is unticked at first
- [Test 260](#test-260): "Skip compression when possible" is kept
- [Test 261](#test-261): a recording as a file keeps its name
- [Test 262](#test-262): more than 5 matches are zipped all the same
- [Test 263](#test-263): no zip file: the replay files are attachments
- [Test 264](#test-264): no zip file: the progress line names files
- [Test 265](#test-265): a recording over 50 MB gets a zip file of its own
- [Test 266](#test-266): a zip file over 50 MB gives a warning
- [Test 267](#test-267): "Drop/Disconnect" shows the answer when it comes
- [Test 268](#test-268): an export writes N/A for a spinner of "Drop/Disconnect"
- [Test 269](#test-269): a fetch does not ask about the matches
- [Test 270](#test-270): "Winner" shows a spinner meanwhile
- [Test 271](#test-271): "Check for drops" asks where the drop is "N/A"
- [Test 272](#test-272): the window has "Check for drops"
- [Test 273](#test-273): the recordings played last are picked
- [Test 274](#test-274): the checkbox stands under "Startup"
- [Test 275](#test-275): unticked, no match data for a batch loaded
- [Test 276](#test-276): the first start asks which account
- [Test 277](#test-277): the chosen account's savegame folder is used
- [Test 278](#test-278): every player colour has its picture
- [Test 279](#test-279): events and chat messages stand in the order of their times
- [Test 280](#test-280): the first advance is to the age after the starting age
- [Test 281](#test-281): the player a message was sent to is in that player's colour
- [Test 282](#test-282): the detail pane draws an event in its chat
- [Test 283](#test-283): a 429 is answered by asking again
- [Test 284](#test-284): a second 429 is not asked a third time
- [Test 285](#test-285): no other request during the wait
- [Test 286](#test-286): a changed request delay holds from the next request
- [Test 287](#test-287): a changed retry checkbox holds from the next request
- [Test 288](#test-288): the message counts the recordings not asked about
- [Test 289](#test-289): a match data fetch shows its progress
- [Test 290](#test-290): the progress counts the recordings asked about
- [Test 291](#test-291): "Check for drops" asks where the winner is "N/A"
- [Test 292](#test-292): "Check for drops" skips a recording that is known
- [Test 293](#test-293): "Check for drops" skips a dropped match
- [Test 294](#test-294): no spinner once the match data fetch has ended
- [Test 295](#test-295): the fetch starts when the batch is loaded
- [Test 296](#test-296): the wait is shown in a match data fetch
- [Test 297](#test-297): "Cancel Fetch" is shown for a match data fetch
- [Test 298](#test-298): "Cancel Fetch" stops a match data fetch
- [Test 299](#test-299): a 429 not made again is shown
- [Test 300](#test-300): a 429 not made again ends the match data fetch
- [Test 301](#test-301): "Check for drops" is not shown while ticked
- [Test 302](#test-302): "Check for drops" is disabled meanwhile
- [Test 303](#test-303): the outcome data checkbox stands after it
- [Test 304](#test-304): the outcome data checkbox starts unticked
- [Test 305](#test-305): ticked, a batch loaded at startup is asked about
- [Test 306](#test-306): a request for a name is made again after a 429
- [Test 307](#test-307): a request for a name waits the request delay
- [Test 308](#test-308): a Steam ID found is shown
- [Test 309](#test-309): sorting by "Date played" puts the oldest first
- [Test 310](#test-310): a zip file holds the CRC-32 of a recording
- [Test 311](#test-311): the progress window gives the report made
- [Test 312](#test-312): the wait is not shown when it is over
- [Test 313](#test-313): no spinner once an answer has come
- [Test 314](#test-314): a request of a match data fetch is made again
- [Test 315](#test-315): unticked, a request is not delayed
- [Test 316](#test-316): the progress of loading starts at 0
- [Test 317](#test-317): the progress of loading counts each recording

Maintainability tests:

- [Test 318](#test-318): no function is longer than 60 lines
- [Test 319](#test-319): the code has no comments

## Test 1

### File residence:
`tests/averaging.rs`, lines 23-28

### Purpose:
Verify that pooled APM is shown when there is no chosen player (Req. 84).

### Assertion expectation:
Four players with APMs 1, 2, 1 and 0 and no player in both recordings give a pooled APM of 1.0.

## Test 2

### File residence:
`tests/averaging.rs`, lines 30-36

### Purpose:
Verify that the user can pick a player who occurs in more than one recording held (Req. 85).

### Assertion expectation:
Of three recordings, Alice and Carol (2 recordings each) can be picked; Bob and Dan (1 each) cannot.

## Test 3

### File residence:
`tests/averaging.rs`, lines 38-42

### Purpose:
Verify that a win rate leaves out the recordings that have no recorded winner (Req. 88).

### Assertion expectation:
One win and one game without a recorded winner give a win rate of 1.0.

## Test 4

### File residence:
`tests/exporting.rs`, lines 16-20

### Purpose:
Verify that an exported CSV file separates values with commas (Req. 92).

### Assertion expectation:
The row is `"a,b",N/A,1970-01-01 00:00:00 UTC,185872,Arabia,00:00:01,1v1,RM,Unranked,N/A,No`, the name quoted.

## Test 5

### File residence:
`tests/help/help_menu.rs`, lines 6-13

### Purpose:
Verify that "Support" shows its text (Req. 280).

### Assertion expectation:
`SUPPORT.text()` is the text of Requirement 280, word for word.

## Test 6

### File residence:
`tests/help/help_menu.rs`, lines 15-18

### Purpose:
Verify that "nordenbrink.fi/contact" links its page (Req. 281).

### Assertion expectation:
`SUPPORT`'s link is `nordenbrink.fi/contact`, to `https://nordenbrink.fi/contact`.

## Test 7

### File residence:
`tests/help/help_menu.rs`, lines 20-23

### Purpose:
Verify that "Donate" opens the Ko-fi page (Req. 284).

### Assertion expectation:
`DONATE` is `https://ko-fi.com/hjoerleif`.

## Test 8

### File residence:
`tests/help/help_menu.rs`, lines 25-28

### Purpose:
Verify that "About" starts with the name and version (Req. 285).

### Assertion expectation:
The first line of `about()` starts with `AoE2 Rec Parser, version `; Test 24 checks the version itself.

## Test 9

### File residence:
`tests/help/help_menu.rs`, lines 30-33

### Purpose:
Verify that "About" names its creator (Req. 286).

### Assertion expectation:
The second line of `about()` is `Created by Carl Nordenbrink, alias "Hjörleif".`.

## Test 10

### File residence:
`tests/help/help_menu.rs`, lines 35-39

### Purpose:
Verify that "Game Content Usage Rules" links its page (Req. 289).

### Assertion expectation:
`USAGE_RULES`'s link is `Game Content Usage Rules`, to `https://www.xbox.com/en-US/developers/rules`.

## Test 11

### File residence:
`tests/help/help_menu.rs`, lines 41-45

### Purpose:
Verify that the source's address is a link to itself (Req. 299).

### Assertion expectation:
`SOURCE`'s link and address are both `https://github.com/cnordenb/aoe2-rec-parser`.

## Test 12

### File residence:
`tests/help/help_menu.rs`, lines 47-50

### Purpose:
Verify that "aoc-mgz" links its repository (Req. 302).

### Assertion expectation:
The first link of `THANKS` is `aoc-mgz`, to `https://github.com/happyleavesaoc/aoc-mgz`.

## Test 13

### File residence:
`tests/help/help_menu.rs`, lines 89-94

### Purpose:
Prevent text drawn over other text in a Help window (regression).

### Assertion expectation:
Drawn headless at 1280 by 720, no two rows of text of "Support" or "About" overlap.

## Test 14

### File residence:
`tests/match_details.rs`, lines 15-18

### Purpose:
Verify that an unranked game shows its victory condition (Req. 46).

### Assertion expectation:
Victory condition 1 is shown as `Conquest`.

## Test 15

### File residence:
`tests/match_details.rs`, lines 20-23

### Purpose:
Verify that an unranked game shows its starting age (Req. 47).

### Assertion expectation:
Starting age 4 is shown as `Castle`.

## Test 16

### File residence:
`tests/match_details.rs`, lines 25-28

### Purpose:
Verify that an unranked game shows its starting resources (Req. 48).

### Assertion expectation:
Starting resources 3 are shown as `High`.

## Test 17

### File residence:
`tests/match_details.rs`, lines 30-33

### Purpose:
Verify that an unranked game shows its population limit (Req. 49).

### Assertion expectation:
A population limit of 150 is shown as `150`.

## Test 18

### File residence:
`tests/match_details.rs`, lines 35-38

### Purpose:
Verify that an unranked game shows its game speed as a number (Req. 50).

### Assertion expectation:
A speed of 1.69 is shown as `1.7x`.

## Test 19

### File residence:
`tests/match_details.rs`, lines 40-43

### Purpose:
Verify that an unranked game shows its map size (Req. 51).

### Assertion expectation:
A map of 144 tiles a side is shown as `Small`.

## Test 20

### File residence:
`tests/match_details.rs`, lines 45-48

### Purpose:
Verify that an unranked game shows its reveal map setting (Req. 52).

### Assertion expectation:
Reveal map 1 is shown as `Explored`.

## Test 21

### File residence:
`tests/match_details.rs`, lines 50-53

### Purpose:
Verify that an unranked game shows its AI difficulty (Req. 53).

### Assertion expectation:
Difficulty 1 is shown as `Hard`.

## Test 22

### File residence:
`tests/match_details.rs`, lines 55-58

### Purpose:
Verify that an unranked game shows whether teams were locked (Req. 54).

### Assertion expectation:
Unlocked teams are shown as `No`.

## Test 23

### File residence:
`tests/match_details.rs`, lines 60-63

### Purpose:
Verify that an unranked game shows whether speed was locked (Req. 55).

### Assertion expectation:
Locked speed is shown as `Yes`.

## Test 24

### File residence:
`tests/match_details.rs`, lines 65-68

### Purpose:
Verify that an unranked game shows its treaty length (Req. 56).

### Assertion expectation:
A treaty of 20 minutes is shown as `20 min`.

## Test 25

### File residence:
`tests/match_details.rs`, lines 70-73

### Purpose:
Verify that an unranked game shows whether cheats were allowed (Req. 57).

### Assertion expectation:
Allowed cheats are shown as `Yes`.

## Test 26

### File residence:
`tests/match_details.rs`, lines 75-78

### Purpose:
Verify that an unranked game shows whether the full tech tree was on (Req. 58).

### Assertion expectation:
The full tech tree on is shown as `Yes`.

## Test 27

### File residence:
`tests/players_and_chat.rs`, lines 26-31

### Purpose:
Verify that each player's civilization is shown by name (Req. 64).

### Assertion expectation:
Civilization 39 is `Bohemians`.

## Test 28

### File residence:
`tests/players_and_chat.rs`, lines 33-36

### Purpose:
Verify that each player's rating is read from the postgame block (Req. 65).

### Assertion expectation:
A leaderboard entry of 1500 for player 2 gives player 2 the rating 1500.

## Test 29

### File residence:
`tests/players_and_chat.rs`, lines 38-42

### Purpose:
Verify that a chat message sent to all is shown as sent to all (Req. 73).

### Assertion expectation:
A message on channel 1 in a three-player game has the audience `All`.

## Test 30

### File residence:
`tests/players_and_chat.rs`, lines 44-48

### Purpose:
Verify that a chat message sent to the team is shown as sent to the team (Req. 73).

### Assertion expectation:
A message on channel 0 in a three-player game has the audience `Team`.

## Test 31

### File residence:
`tests/players_and_chat.rs`, lines 50-53

### Purpose:
Verify that a taunt is shown as its text in brackets after its number (Req. 74).

### Assertion expectation:
Taunt 14 is shown as `14 (Start the game)`.

## Test 32

### File residence:
`tests/players_and_chat.rs`, lines 55-58

### Purpose:
Verify that chat sent before the game started is not shown (Req. 75).

### Assertion expectation:
A message at in-game time 0 gives no chat messages.

## Test 33

### File residence:
`tests/players_and_chat.rs`, lines 65-69

### Purpose:
Verify that the selected player's name is shown, in the player card too (Req. 125, 153).

### Assertion expectation:
The first line of the player's card is `Name` and the player's name, `Alice`.

## Test 34

### File residence:
`tests/players_and_chat.rs`, lines 71-74

### Purpose:
Verify that the selected player's profile ID is shown, in the player card too (Req. 126, 154).

### Assertion expectation:
The second line of the player's card is `Profile ID` and `1001`.

## Test 35

### File residence:
`tests/players_and_chat.rs`, lines 76-80

### Purpose:
Verify that a Steam ID that cannot be found is shown as "N/A" (Req. 128).

### Assertion expectation:
With the profile's request answered 404, the card's third line is `Steam ID` and `N/A`.

## Test 36

### File residence:
`tests/players_and_chat.rs`, lines 82-87

### Purpose:
Verify that the detail pane shows "Winner" after "Ranked" (Req. 161).

### Assertion expectation:
The row after `Ranked` is `Winner`.

## Test 37

### File residence:
`tests/real_sample.rs`, lines 10-14

### Purpose:
Verify that a real recording's date played and length are read, against `temp/sample.aoe2record` (Req. 37, 39).

### Assertion expectation:
Shown together, they are `2026-10-17 17:09:15 UTC 00:27:36`. Ignored unless run with `cargo test -- --ignored`.

## Test 38

### File residence:
`tests/real_sample.rs`, lines 16-20

### Purpose:
Verify that a real recording's date played and length are read, against `temp/sample2.aoe2record` (Req. 37, 39).

### Assertion expectation:
Shown together, they are `2026-11-29 00:07:51 UTC 01:04:59`. Ignored unless run with `cargo test -- --ignored`.

## Test 39

### File residence:
`tests/real_sample.rs`, lines 22-26

### Purpose:
Verify that a real recording's date played and length are read, against `temp/sample3.aoe2record` (Req. 37, 39).

### Assertion expectation:
Shown together, they are `2026-11-20 17:40:04 UTC 01:09:26`. Ignored unless run with `cargo test -- --ignored`.

## Test 40

### File residence:
`tests/recordings.rs`, lines 14-17

### Purpose:
Verify that a date played is shown as YYYY-MM-DD hh:mm:ss followed by UTC (Req. 38).

### Assertion expectation:
The timestamp 951782400 is shown as `2000-02-29 00:00:00 UTC`.

## Test 41

### File residence:
`tests/recordings.rs`, lines 19-23

### Purpose:
Verify that the game length is the in-game time of every sync, past every other kind of operation (Req. 39).

### Assertion expectation:
Syncs of 104, 13 (with checksums) and 883 ms between a view lock, an action and a chat give 1000 ms.

## Test 42

### File residence:
`tests/recordings.rs`, lines 49-54

### Purpose:
Verify that the recordings skipped for the limit of 500 are named (Req. 8).

### Assertion expectation:
Opening 502 recordings names `501.aoe2record` and `502.aoe2record` as skipped.

## Test 43

### File residence:
`tests/recordings.rs`, lines 56-62

### Purpose:
Verify that new recordings replace those held when no setting has been saved (Req. 13).

### Assertion expectation:
Opening two recordings one after the other with the default mode holds only the second.

## Test 44

### File residence:
`tests/recordings.rs`, lines 64-67

### Purpose:
Verify that the progress of loading is shown as "Parsing n/m" (Req. 14).

### Assertion expectation:
Progress 2 of 5 is shown as `Parsing 2/5`.

## Test 45

### File residence:
`tests/recordings.rs`, lines 86-89

### Purpose:
Verify that the window's title is "AoE2 Rec Parser" (Req. 16).

### Assertion expectation:
`TITLE` is `AoE2 Rec Parser`.

## Test 46

### File residence:
`tests/recordings.rs`, lines 91-97

### Purpose:
Verify that "Clear" removes every recording held (Req. 22).

### Assertion expectation:
After two recordings are opened and cleared, none is held.

## Test 47

### File residence:
`tests/recordings.rs`, lines 99-107

### Purpose:
Verify that "Remove selected" removes every recording whose checkbox is ticked (Req. 113).

### Assertion expectation:
With the first and third of lengths 1, 2, 3 ticked, only length 2 is left.

## Test 48

### File residence:
`tests/recordings.rs`, lines 116-122

### Purpose:
Verify that "Dismiss errors" removes the warning of the recordings skipped for the limit (Req. 206).

### Assertion expectation:
After 501 recordings opened and `dismiss`, no recording is named as skipped.

## Test 49

### File residence:
`tests/recordings.rs`, lines 131-136

### Purpose:
Verify that "Clear" clears the selected player (Req. 261).

### Assertion expectation:
With Alice selected, after `clear`, `player` is `None`.

## Test 50

### File residence:
`tests/recordings.rs`, lines 138-143

### Purpose:
Verify that a fetch by profile ID starting clears the selected player (Req. 262).

### Assertion expectation:
With Alice selected, after `start_fetch`, `player` is `None`.

## Test 51

### File residence:
`tests/recordings.rs`, lines 149-152

### Purpose:
Verify that a saved setting "Downloads" of "Save fetched recordings in" is "Local" (Req. 628).

### Assertion expectation:
The JSON text `"Downloads"` is read as `SaveIn::Local`.

## Test 52

### File residence:
`tests/recordings.rs`, lines 154-158

### Purpose:
Verify that "Custom" saves fetched recordings in its folder (Req. 251).

### Assertion expectation:
`SaveIn::Custom("chosen")` gives `chosen`.

## Test 53

### File residence:
`tests/recordings.rs`, lines 160-163

### Purpose:
Verify that fetched recordings are saved in "Local" when no setting has been saved (Req. 627).

### Assertion expectation:
`SaveIn::default()` is `SaveIn::Local`.

## Test 54

### File residence:
`tests/recordings.rs`, lines 165-169

### Purpose:
Verify that "Local" with no savegame folder says so (Req. 256, 257).

### Assertion expectation:
With a home of no account, `SaveIn::Local` gives `Err("savegame folder cannot be found")`.

## Test 55

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 27-34

### Purpose:
Verify that the match list asked for is the profile ID's ranked 1v1 Random Map matches (Req. 96).

### Assertion expectation:
The first address asked for is aoe2companion's, with `profile_ids=8908806`, `leaderboard_ids=rm_1v1`, `per_page=50`.

## Test 56

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 36-41

### Purpose:
Verify that another player's recording is fetched when the player saved none (Req. 98).

### Assertion expectation:
With only the opponent's copy on the server, the match loads.

## Test 57

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 43-49

### Purpose:
Verify that a match with no recording to fetch is named by its match ID (Req. 99).

### Assertion expectation:
The error reads `match 525737328: no player's recording of it could be fetched`.

## Test 58

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 51-54

### Purpose:
Verify that a fetch of recordings shows its progress as "Fetching recs... (n/m)" (Req. 731).

### Assertion expectation:
Progress 3 of 50 while fetching is shown as `Fetching recs... (3/50)`.

## Test 59

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 56-59

### Purpose:
Verify that the number of matches to fetch is 50 when no number has been saved (Req. 130).

### Assertion expectation:
`FetchCount::default()` is 50.

## Test 60

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 61-64

### Purpose:
Verify that a number typed below 1 is set to 1 (Req. 134).

### Assertion expectation:
Typing 0 gives 1.

## Test 61

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 66-69

### Purpose:
Verify that a number typed above 100 is set to 100 (Req. 135).

### Assertion expectation:
Typing 150 gives 100.

## Test 62

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 71-75

### Purpose:
Verify that the number of matches to fetch is read back as it was saved, so it is kept between runs (Req. 131).

### Assertion expectation:
30, saved as JSON and read back, is 30.

## Test 63

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 83-87

### Purpose:
Verify that the message of a 429 names the match ID of each match not fetched (Req. 151).

### Assertion expectation:
A warning holds `Not fetched: 2, 3.`

## Test 64

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 89-95

### Purpose:
Verify that after a fetch by profile ID, that profile ID's player is the selected player (Req. 158).

### Assertion expectation:
After the batch is taken, the selected player's profile ID is 8908806.

## Test 65

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 97-102

### Purpose:
Verify that a player selected by a fetch has the name ageofempires.com shows (Req. 159).

### Assertion expectation:
With `userName` Hera, the selected player's name is `Hera`.

## Test 66

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 104-107

### Purpose:
Verify that an answer with HTTP status 429 is read as too many requests (Req. 148).

### Assertion expectation:
`status_failure(429)` is `Failure::TooMany`.

## Test 67

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 109-115

### Purpose:
Verify that the player of a profile ID is selected after a fetch of it that fails (Req. 228).

### Assertion expectation:
After a fetch of an empty match list fails, the selected player's profile ID is 8908806.

## Test 68

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 117-127

### Purpose:
Verify that a fetch shows a message while it reads the match list (Req. 234, 244).

### Assertion expectation:
The first progress a fetch of the latest matches shows is `Reading the match list...`.

## Test 69

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 156-159

### Purpose:
Verify that the retry checkbox is ticked by default (Req. 264).

### Assertion expectation:
`AutoRetry::default()` is `AutoRetry(true)`.

## Test 70

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 161-164

### Purpose:
Verify that the wait after a 429 lasts 60 seconds (Req. 724).

### Assertion expectation:
A request answered 429 with a Retry-After date sleeps 60 seconds in all before it is made again.

## Test 71

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 166-169

### Purpose:
Verify that the wait shows the seconds left (Req. 270).

### Assertion expectation:
During the first second of the wait, `Gate::retrying` gives `Retrying in 60 seconds...`.

## Test 72

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 171-174

### Purpose:
Verify that, unticked, a request answered 429 is not made again (Req. 712).

### Assertion expectation:
With `AutoRetry(false)`, a request answered 429 is sent 1 time.

## Test 73

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 181-185

### Purpose:
Verify that a Retry-After date is shown in the message (Req. 276).

### Assertion expectation:
The message of a 429 with `Sun, 06 Nov 1994 08:49:37 GMT` holds `1994-11-06 08:49:37 UTC`.

## Test 74

### File residence:
`tests/fetch/win_streak.rs`, lines 13-18

### Purpose:
Verify that a profile ID not on a win streak is told that fetching by win streak is unavailable (Req. 143).

### Assertion expectation:
The error reads `Profile ID 8908806 is currently not on a win streak, so fetching by win streak is unavailable.`

## Test 75

### File residence:
`tests/fetch/win_streak.rs`, lines 20-28

### Purpose:
Verify that recordings fetched by "Current win streak" are held beyond the limit (Req. 144).

### Assertion expectation:
With 500 held, a streak of 3 added makes 503.

## Test 76

### File residence:
`tests/fetch/win_streak.rs`, lines 30-34

### Purpose:
Verify that a match the player lost within the win streak is named by its match ID (Req. 145).

### Assertion expectation:
A warning holds `Match 150 `, the match lost.

## Test 77

### File residence:
`tests/fetch/win_streak.rs`, lines 36-42

### Purpose:
Verify that the win streak "Current win streak" read is kept for its profile ID (Req. 198).

### Assertion expectation:
After a streak of 2 is taken, the collection keeps 2 wins for profile ID 8908806.

## Test 78

### File residence:
`tests/fetch/win_streak.rs`, lines 44-53

### Purpose:
Verify that a win streak fetch shows a message while it reads the win streak (Req. 234, 245).

### Assertion expectation:
The first progress a win streak fetch shows is `Reading the win streak...`.

## Test 79

### File residence:
`tests/report/report_player.rs`, lines 75-80

### Purpose:
Verify that a report includes only recordings held in which the selected player played (Req. 169).

### Assertion expectation:
Of two recordings with no recorded winner, only the one with Alice, 1001, is included.

## Test 80

### File residence:
`tests/report/report_player.rs`, lines 82-86

### Purpose:
Verify that a report for "Elo deflation" includes only matches under 00:10:00 (Req. 171).

### Assertion expectation:
Of ranked losses of 15 and 1 minutes, only the 1-minute one is included.

## Test 81

### File residence:
`tests/report/report_player.rs`, lines 88-93

### Purpose:
Verify that with no match included the message is "no violating matches found" and no report is made (Req. 174, 175).

### Assertion expectation:
`make_report` gives no report, but the error `no violating matches found`.

## Test 82

### File residence:
`tests/report/report_player.rs`, lines 95-100

### Purpose:
Verify that characters Windows forbids in a folder's name become "_" (Req. 178).

### Assertion expectation:
The name `a?b:c` gives the folder `a_b_c 1001`.

## Test 83

### File residence:
`tests/report/report_player.rs`, lines 102-109

### Purpose:
Verify that the matches' lines are in the order played, the oldest first (Req. 184).

### Assertion expectation:
Of matches played in 2001 and 2033, given newest first, the 2001 match's line comes first.

## Test 84

### File residence:
`tests/report/report_player.rs`, lines 111-118

### Purpose:
Verify that `replay_files.zip` holds the recording of each match included when there is one zip file (Req. 185, 223).

### Assertion expectation:
The zip holds `a.aoe2record` and `b.aoe2record`, each with its file's bytes.

## Test 85

### File residence:
`tests/report/report_player.rs`, lines 134-143

### Purpose:
Verify that the player's line tells of a known win streak, w the streak and n the matches (Req. 191 to 193).

### Assertion expectation:
With a streak of 8 and 2 matches, the line holds the streak's text ending `8/2.`

## Test 86

### File residence:
`tests/report/report_player.rs`, lines 145-152

### Purpose:
Verify that with a win streak known, the matches are told as disconnects within it (Req. 195).

### Assertion expectation:
The fifth line is `The following 2 matches are disconnects within the span of the "win streak". ...`

## Test 87

### File residence:
`tests/report/report_player.rs`, lines 154-158

### Purpose:
Verify that with no win streak known, the text of the disconnects leaves out the streak (Req. 196).

### Assertion expectation:
The fifth line is `The following 2 matches are disconnects. You can find their replay files in replay_files.zip.`

## Test 88

### File residence:
`tests/report/report_player.rs`, lines 189-193

### Purpose:
Verify that a report's body holds the text of Requirements 181 to 203, from the player's line (Req. 208).

### Assertion expectation:
The body starts `Reporting player Alice (profile ID 1001, Steam ID 76561198016676609).`

## Test 89

### File residence:
`tests/report/report_player.rs`, lines 195-199

### Purpose:
Verify that the recordings go into the zip files oldest first, numbered in that order (Req. 217, 218).

### Assertion expectation:
Of 3 recordings of 17 000 000 bytes, `replay_files_2.zip` holds only the newest, `m02.aoe2record`.

## Test 90

### File residence:
`tests/report/report_player.rs`, lines 201-207

### Purpose:
Verify that a report made again removes the zip files it no longer makes (Req. 219).

### Assertion expectation:
After a report of 2 zip files and one of 1 in the same folder, `replay_files_1.zip` is gone.

## Test 91

### File residence:
`tests/report/report_player.rs`, lines 209-213

### Purpose:
Verify that a report of more than 5 zip files is warned of (Req. 220).

### Assertion expectation:
With 6 zip files written: `The support form takes at most 5 attachments; this report has 6 zip files.`

## Test 92

### File residence:
`tests/report/report_player.rs`, lines 215-220

### Purpose:
Verify that a disconnect abuse report names each of several zip files (Req. 224).

### Assertion expectation:
With 2 zip files, body line 3 ends `You can find their replay files in replay_files_1.zip and replay_files_2.zip.`

## Test 93

### File residence:
`tests/report/report_steps.rs`, lines 66-69

### Purpose:
Verify the progress window's line of finding the matches (Req. 237).

### Assertion expectation:
`Step::Finding` reads `Finding violating matches...` while it is not done.

## Test 94

### File residence:
`tests/report/report_steps.rs`, lines 71-74

### Purpose:
Verify the progress window's line of writing the zip files (Req. 238).

### Assertion expectation:
`Step::Aggregating` reads `Aggregating zip files of replays...` while it is not done.

## Test 95

### File residence:
`tests/report/report_steps.rs`, lines 76-79

### Purpose:
Verify the progress window's line of writing the subject and body (Req. 239).

### Assertion expectation:
`Step::Generating` reads `Generating report draft...` while it is not done.

## Test 96

### File residence:
`tests/report/report_steps.rs`, lines 81-84

### Purpose:
Verify that the progress window's lines are in the order of Requirements 237 to 239 (Req. 240).

### Assertion expectation:
`Step::ALL` is `Finding`, `Aggregating`, `Generating`.

## Test 97

### File residence:
`tests/report/report_steps.rs`, lines 86-89

### Purpose:
Verify that finding the matches is the first step reported done (Req. 241).

### Assertion expectation:
Of a report of one disconnect, the first step `make_in_steps` reports done is `Step::Finding`.

## Test 98

### File residence:
`tests/report/report_steps.rs`, lines 91-95

### Purpose:
Verify that the zip step is reported done once the zip files are written (Req. 242).

### Assertion expectation:
When `make_in_steps` reports `Step::Aggregating` done, `replay_files.zip` is in a folder new to the run.

## Test 99

### File residence:
`tests/report/report_steps.rs`, lines 97-101

### Purpose:
Verify that the draft step is reported done once the subject and body are made (Req. 243).

### Assertion expectation:
When `make_in_steps` reports `Step::Generating` done, `report.txt` is in a folder new to the run.

## Test 100

### File residence:
`tests/report/report_steps.rs`, lines 103-106

### Purpose:
Verify that fewer than 5 violating matches are not enough data (Req. 258).

### Assertion expectation:
`make_in_steps` with 4 disconnects is `Err("not enough data")`.

## Test 101

### File residence:
`tests/report/custom_report.rs`, lines 42-46

### Purpose:
Verify that "Custom" says the matches are attached in the zip files (Req. 314).

### Assertion expectation:
The third line of the body is "The following concerned matches are attached in replay_files.zip."

## Test 102

### File residence:
`tests/report/custom_report.rs`, lines 48-52

### Purpose:
Verify that "Custom" with no ticked match of the player says so (Req. 317).

### Assertion expectation:
The error is "no ticked matches with the selected player".

## Test 103

### File residence:
`tests/report/custom_report.rs`, lines 54-57

### Purpose:
Verify that the subject of a report for "Custom" is empty (Req. 319).

### Assertion expectation:
`Report::subject` is "".

## Test 104

### File residence:
`tests/report/custom_report.rs`, lines 59-63

### Purpose:
Verify the tooltip of "Elo deflation" (Req. 320).

### Assertion expectation:
`Violation::EloDeflation.tooltip()` is the text of Req. 320.

## Test 105

### File residence:
`tests/report/custom_report.rs`, lines 65-69

### Purpose:
Verify the tooltip of "Disconnect abuse" (Req. 321).

### Assertion expectation:
`Violation::DisconnectAbuse.tooltip()` is the text of Req. 321.

## Test 106

### File residence:
`tests/report/custom_report.rs`, lines 71-74

### Purpose:
Verify the tooltip of "Custom" (Req. 322).

### Assertion expectation:
`Violation::Custom.tooltip()` is the text of Req. 322.

## Test 107

### File residence:
`tests/fetch/kinds_of_matches.rs`, lines 8-11

### Purpose:
Verify that "Ranked 1v1" is chosen when no choice has been saved (Req. 305).

### Assertion expectation:
`FetchKind::default()` is `FetchKind::Ranked1v1`.

## Test 108

### File residence:
`tests/fetch/kinds_of_matches.rs`, lines 13-17

### Purpose:
Verify that the kind of matches is read back as saved, so it is kept between runs (Req. 306).

### Assertion expectation:
`FetchKind::Any` saved as JSON reads back as `FetchKind::Any`.

## Test 109

### File residence:
`tests/fetch/cancelled_fetch.rs`, lines 29-34

### Purpose:
Verify that a fetch cancelled between two downloads asks for no more recordings (Draft Req. 324).

### Assertion expectation:
Cancelled after match 1 is downloaded, the recording of match 2 is never asked for.

## Test 110

### File residence:
`tests/gui/window_drawn.rs`, lines 51-57

### Purpose:
Verify that "Fetch by profile ID" shows a window with a "Fetch" button (Req. 95, Rule 25).

### Assertion expectation:
After "File" and "Fetch by profile ID", `Fetch` is shown.

## Test 111

### File residence:
`tests/gui/window_drawn.rs`, lines 66-71

### Purpose:
Verify that "+" raises the number of matches to fetch by 1, clicked in the window (Req. 137, Rule 25).

### Assertion expectation:
From the default of 50, one click of "+" shows `51`.

## Test 112

### File residence:
`tests/gui/window_drawn.rs`, lines 73-78

### Purpose:
Verify that "-" lowers the number of matches to fetch by 1, clicked in the window (Req. 138, Rule 25).

### Assertion expectation:
From the default of 50, one click of "-" shows `49`.

## Test 113

### File residence:
`tests/gui/window_drawn.rs`, lines 80-86

### Purpose:
Verify that clicking the same heading again in the window reverses the sort (Req. 34, Rule 25).

### Assertion expectation:
After "Length" and "Length ▲", the row `00:00:03` is above `00:00:01`.

## Test 114

### File residence:
`tests/gui/window_drawn.rs`, lines 88-93

### Purpose:
Verify that a row's "Remove" in the window removes its recording (Req. 35, Rule 25).

### Assertion expectation:
With 2 recordings held, after the first "Remove" the footer shows `1 match`.

## Test 115

### File residence:
`tests/gui/window_drawn.rs`, lines 95-102

### Purpose:
Verify that a ticked checkbox and "Remove selected" in the window remove that recording (Req. 110, 113, Rule 25).

### Assertion expectation:
With 2 recordings held, one ticked, after "Remove selected" the footer shows `1 match`.

## Test 116

### File residence:
`tests/gui/window_drawn.rs`, lines 104-109

### Purpose:
Verify that selecting a row in the window shows its recording in the detail pane (Req. 36, Rule 25).

### Assertion expectation:
After a click of the row's length, the detail pane's heading `Match` is shown.

## Test 117

### File residence:
`tests/gui/window_drawn.rs`, lines 111-114

### Purpose:
Verify that the window names a dropped file that cannot be loaded (Req. 9, Rule 25).

### Assertion expectation:
After a drop of a file that is no recording, `Could not load broken.aoe2record` is shown.

## Test 118

### File residence:
`tests/gui/window_drawn.rs`, lines 116-121

### Purpose:
Verify that "Dismiss errors" in the window removes the error messages (Req. 205, Rule 25).

### Assertion expectation:
After "Dismiss errors", no text holding `Could not load` is shown.

## Test 119

### File residence:
`tests/gui/window_drawn.rs`, lines 123-128

### Purpose:
Verify that Ctrl+O in the window shows the same choice as "Open" (Req. 5, Rule 25).

### Assertion expectation:
After Ctrl+O, `Explore...` is shown.

## Test 120

### File residence:
`tests/gui/window_drawn.rs`, lines 130-135

### Purpose:
Verify that "Options" shows the setting of replacing or adding recordings (Req. 12, Rule 25).

### Assertion expectation:
After "Options", `Add to the recordings held` is shown.

## Test 121

### File residence:
`tests/gui/window_drawn.rs`, lines 137-144

### Purpose:
Verify that a player picked in the averages panel is counted as picked (Req. 85, Rule 25).

### Assertion expectation:
After "0 picked" and a click of "Alice" in its list, `1 picked` is shown.

## Test 122

### File residence:
`tests/gui/window_drawn.rs`, lines 157-160

### Purpose:
Verify that the slider stands after the request delay checkbox (Req. 328).

### Assertion expectation:
With the checkbox clicked, `Wait between each API call` is drawn above ` second`.

## Test 123

### File residence:
`tests/fetch/arriving.rs`, lines 45-51

### Purpose:
Verify that "replace" removes the recordings held before when the first is shown (Req. 341).

### Assertion expectation:
Holding 1, a fetch of 2 holds 1 at the first arrival, 2 at the second and 2 when the fetch has ended.

## Test 124

### File residence:
`tests/fetch/arriving.rs`, lines 53-62

### Purpose:
Verify that a recording shown during a fetch stands where the sort puts it (Req. 344).

### Assertion expectation:
Sorted by length and holding a 3 s game, an arriving 1 s game is first: `lasting_1000.aoe2record`.

## Test 125

### File residence:
`tests/fetch/delayed.rs`, lines 47-50

### Purpose:
Verify that the request delay is at least 1 second (Req. 329).

### Assertion expectation:
`RequestDelay::new(0)` is 1.

## Test 126

### File residence:
`tests/fetch/delayed.rs`, lines 52-55

### Purpose:
Verify that the request delay is at most 5 seconds (Req. 330).

### Assertion expectation:
`RequestDelay::new(6)` is 5.

## Test 127

### File residence:
`tests/fetch/delayed.rs`, lines 57-60

### Purpose:
Verify that the request delay is 1 second when none has been saved (Req. 332).

### Assertion expectation:
`RequestDelay::default()` is 1.

## Test 128

### File residence:
`tests/fetch/delayed.rs`, lines 62-65

### Purpose:
Verify that no request is sent before the request delay has passed since the answer before it (Req. 720).

### Assertion expectation:
With a request delay of 2, sleep and real time before the second request add up to 2.0 seconds, in tenths.

## Test 129

### File residence:
`tests/synthetic/old_patches.rs`, lines 9-14

### Purpose:
Verify that a recording of save version 64.3 gives its players' names (Req. 63).

### Assertion expectation:
A made-up recording of save version 64.3 with two used slots gives the names `Alice` and `Bob`.

## Test 130

### File residence:
`tests/synthetic/old_patches.rs`, lines 16-20

### Purpose:
Verify that a recording older than save version 61.5 gives its map size (Req. 51).

### Assertion expectation:
A made-up recording of save version 37 with a map of 220 tiles a side gives `Large`.

## Test 131

### File residence:
`tests/synthetic/old_patches.rs`, lines 22-26

### Purpose:
Verify that a recording older than save version 61.5 gives its AI difficulty (Req. 53).

### Assertion expectation:
A made-up recording of save version 37 with the difficulty 2 gives `Moderate`.

## Test 132

### File residence:
`tests/synthetic/old_patches.rs`, lines 28-35

### Purpose:
Verify that a real recording of save version 64.3 is read, against `temp/test_261209.aoe2record` (Req. 37, 51).

### Assertion expectation:
Its date played, map size and players are `2025-06-16 15:26:18 UTC Large 8`. Ignored without `--ignored`.

## Test 133

### File residence:
`tests/gui/table_columns.rs`, lines 53-57

### Purpose:
Verify that "Export recordings" gives each recording's "Has chats" (Req. 352).

### Assertion expectation:
The CSV file of one recording with chat ends with `,Yes`.

## Test 134

### File residence:
`tests/gui/table_columns.rs`, lines 59-62

### Purpose:
Verify that "Outcome" is "Victory" for a recording the selected player won (Req. 359).

### Assertion expectation:
With Bob resigned and Alice selected, the cell's text is `Victory`.

## Test 135

### File residence:
`tests/gui/table_columns.rs`, lines 64-67

### Purpose:
Verify that "Outcome" is "Defeat" for a recording the selected player lost (Req. 360).

### Assertion expectation:
With Bob resigned and Bob selected, the cell's text is `Defeat`.

## Test 136

### File residence:
`tests/gui/table_columns.rs`, lines 69-72

### Purpose:
Verify that "Outcome" is "N/A" when the selected player neither won nor lost (Req. 361).

### Assertion expectation:
With no resignation and Alice selected, the cell's text is `N/A`.

## Test 137

### File residence:
`tests/gui/table_columns.rs`, lines 74-78

### Purpose:
Verify that "APM" shows the selected player's APM in that recording (Req. 365).

### Assertion expectation:
With 3 commands of Alice in 60 in-game seconds at speed 1.7 and Alice selected, the text is `5`.

## Test 138

### File residence:
`tests/gui/table_columns.rs`, lines 80-85

### Purpose:
Verify that "Downloads" is the tab shown when the Options window is opened (Req. 374).

### Assertion expectation:
With "Table" clicked and then "Options" again, `New recordings:` is drawn.

## Test 139

### File residence:
`tests/gui/table_columns.rs`, lines 87-93

### Purpose:
Verify that a column is shown only while its checkbox is ticked (Req. 378).

### Assertion expectation:
With the checkbox "Map" clicked, `Map` is drawn once, as the checkbox, not as a heading too.

## Test 140

### File residence:
`tests/gui/table_columns.rs`, lines 95-98

### Purpose:
Verify that "Game version" is hidden when no setting has been saved (Req. 636).

### Assertion expectation:
`Options::default()` hides `Column::GameVersion`.

## Test 141

### File residence:
`tests/match_details.rs`, lines 84-87

### Purpose:
Verify that a game of more than two teams of one player each has the team format "Free for all" (Req. 380).

### Assertion expectation:
Three players without a team, teams locked, give `Free for all`.

## Test 142

### File residence:
`tests/gui/table_look.rs`, lines 43-46

### Purpose:
Verify that a "Ranked" of "Ranked" stands after the icon `game_ranked.png` (Req. 385).

### Assertion expectation:
The cell of a ranked recording names `game_ranked.png`.

## Test 143

### File residence:
`tests/gui/table_look.rs`, lines 48-52

### Purpose:
Verify that the map of the detail pane stands after the picture of that map (Req. 388).

### Assertion expectation:
The "Map" row of `match_cells` of a recording on Arabia names `rm_arabia.png`.

## Test 144

### File residence:
`tests/gui/table_look.rs`, lines 54-57

### Purpose:
Verify that a civilisation of the player table stands after the picture of that civilisation (Req. 389).

### Assertion expectation:
`civilization_cell` of a player of the Britons names `britons.png`.

## Test 145

### File residence:
`tests/gui/table_look.rs`, lines 59-63

### Purpose:
Verify that a map without a picture is shown by its name alone (Req. 390).

### Assertion expectation:
The "Map" cell of a recording on Great Wall has the text `Great Wall` and no icon.

## Test 146

### File residence:
`tests/gui/table_look.rs`, lines 65-69

### Purpose:
Verify that the checkbox of Requirement 263 stands under the header of the rate limits (Req. 393).

### Assertion expectation:
The top of the checkbox's label is below the bottom of the header.

## Test 147

### File residence:
`tests/gui/table_look.rs`, lines 71-76

### Purpose:
Verify that the checkboxes of the columns stand under the header "Columns" (Req. 396).

### Assertion expectation:
The highest label of the twelve checkboxes is below the bottom of the header.

## Test 148

### File residence:
`tests/gui/table_look.rs`, lines 78-85

### Purpose:
Verify that the checkboxes of the columns stand in two columns (Req. 397).

### Assertion expectation:
The labels of the twelve checkboxes start at 2 places from the left, counted 10 pixels apart or more.

## Test 149

### File residence:
`tests/gui/table_look.rs`, lines 87-90

### Purpose:
Verify that the "Table" tab has the header "Display" (Req. 398).

### Assertion expectation:
The Options window, on "Table", shows `Display`.

## Test 150

### File residence:
`tests/gui/table_look.rs`, lines 92-98

### Purpose:
Verify that the drop-down menu of "Display" has its three choices (Req. 399).

### Assertion expectation:
With the menu clicked, "Icons & labels", "Icons" and "Labels" are all shown; a failure lists the missing.

## Test 151

### File residence:
`tests/gui/table_dragged.rs`, lines 37-42

### Purpose:
Verify that dragging a heading moves its column to where the heading is dropped (Req. 411).

### Assertion expectation:
With "Map" dragged onto "Length", the heading "Map" stands right of the heading "Length".

## Test 152

### File residence:
`tests/gui/table_dragged.rs`, lines 44-51

### Purpose:
Verify that dragging the right border of a column changes its width (Req. 412).

### Assertion expectation:
With the border before "Length" dragged 60 pixels right, "Length" stands over 40 pixels further right.

## Test 153

### File residence:
`tests/gui/table_dragged.rs`, lines 53-58

### Purpose:
Verify that the order of the columns is kept between runs (Req. 413).

### Assertion expectation:
Options with "Map" moved before "Match ID", written as JSON and read again, arrange "Map" first.

## Test 154

### File residence:
`tests/gui/table_dragged.rs`, lines 60-66

### Purpose:
Verify that the content of a cell stands at the left of its cell (Req. 415).

### Assertion expectation:
With "Map" widened by 100 pixels, "Arabia" starts less than 30 pixels right of the heading "Map".

## Test 155

### File residence:
`tests/gui/table_browsed.rs`, lines 79-82

### Purpose:
Verify that pressing the down arrow key selects the recording below the selected one (Req. 416).

### Assertion expectation:
With two recordings held and the key pressed twice, the length `00:00:09` of the second is shown twice.

## Test 156

### File residence:
`tests/gui/table_browsed.rs`, lines 84-87

### Purpose:
Verify that pressing the up arrow key selects the recording above the selected one (Req. 417).

### Assertion expectation:
With two recordings held and the key pressed twice, the length `00:00:05` of the first is shown twice.

## Test 157

### File residence:
`tests/averaging.rs`, lines 44-48

### Purpose:
Verify that a win rate is followed by the wins and the recordings counted (Req. 422).

### Assertion expectation:
Alice, with one win and one loss, has `win_rate_shown()` of `50% (1/2)`.

## Test 158

### File residence:
`tests/gui/table_columns.rs`, lines 112-115

### Purpose:
Verify that sorting by "Outcome" puts "Victory" before "Defeat" (Req. 424).

### Assertion expectation:
With a defeat held before a victory, the recording first after the sort is the victory, `1`.

## Test 159

### File residence:
`tests/gui/table_columns.rs`, lines 117-120

### Purpose:
Verify that sorting by "Outcome" puts "Defeat" before "N/A" (Req. 425).

### Assertion expectation:
With a recording without a winner held before a defeat, the first after the sort is the defeat, `1`.

## Test 160

### File residence:
`tests/gui/table_columns.rs`, lines 122-126

### Purpose:
Verify that the APM of the player table is "N/A" for a recording shorter than 00:00:10 (Req. 426).

### Assertion expectation:
`apm` of a player with one command in a recording of 9,999 milliseconds is `None`.

## Test 161

### File residence:
`tests/gui/table_look.rs`, lines 100-103

### Purpose:
Verify that the "Report player" button shows the icon `report_player_normal.png` (Req. 428).

### Assertion expectation:
`Icon::of_report(false, false)` names `report_player_normal.png`.

## Test 162

### File residence:
`tests/gui/table_look.rs`, lines 105-108

### Purpose:
Verify that the "Report player" button shows `report_player_hover.png` while the pointer is over it (Req. 429).

### Assertion expectation:
`Icon::of_report(true, false)` names `report_player_hover.png`.

## Test 163

### File residence:
`tests/gui/table_look.rs`, lines 110-113

### Purpose:
Verify that the "Report player" button shows `report_player_active.png` while it is pressed (Req. 430).

### Assertion expectation:
`Icon::of_report(true, true)` names `report_player_active.png`.

## Test 164

### File residence:
`tests/gui/table_browsed.rs`, lines 89-92

### Purpose:
Verify that a click on a value with Shift held unticks every other recording (Req. 432).

### Assertion expectation:
Of Arabia, Arena, Arabia with Arena ticked, a Shift click on the first "Map" leaves Arena unticked.

## Test 165

### File residence:
`tests/gui/table_browsed.rs`, lines 94-97

### Purpose:
Verify that a click on a value with Ctrl held unticks every recording with that value (Req. 434).

### Assertion expectation:
With the first Arabia ticked, a Ctrl click on its "Map" leaves it unticked.

## Test 166

### File residence:
`tests/gui/table_browsed.rs`, lines 99-102

### Purpose:
Verify that a click on a value with Ctrl and Shift held leaves every other recording as it was (Req. 436).

### Assertion expectation:
With Arena ticked, a Ctrl and Shift click on the "Map" of an Arabia leaves Arena ticked.

## Test 167

### File residence:
`tests/gui/table_browsed.rs`, lines 104-108

### Purpose:
Verify that the window has a search bar directly below the player card (Req. 437).

### Assertion expectation:
The top of the hint "Search" is below the bottom of "No player selected" of the player card.

## Test 168

### File residence:
`tests/gui/table_browsed.rs`, lines 110-114

### Purpose:
Verify that a recording matches a text that is part of the civilisation of one of its players (Req. 442).

### Assertion expectation:
Of two recordings, only the second, with a player of the Franks, is shown for `frank`.

## Test 169

### File residence:
`tests/gui/table_browsed.rs`, lines 116-119

### Purpose:
Verify that a recording matches a text that is part of its game version (Req. 444).

### Assertion expectation:
Of two recordings of different builds, only the second is shown for `1858`.

## Test 170

### File residence:
`tests/gui/table_browsed.rs`, lines 121-124

### Purpose:
Verify that a recording matches a text that is part of its game type (Req. 446).

### Assertion expectation:
Of a game of RM and one of EW, only the second is shown for `ew`.

## Test 171

### File residence:
`tests/gui/table_browsed.rs`, lines 126-129

### Purpose:
Verify that a recording matches a text that is part of its team format (Req. 447).

### Assertion expectation:
Of two recordings, only the second, of "Open diplomacy", is shown for `diplomacy`.

## Test 172

### File residence:
`tests/gui/table_browsed.rs`, lines 131-137

### Purpose:
Verify that no recording is selected when the search bar hides the selected recording (Req. 452).

### Assertion expectation:
With the hidden first recording selected, `unselect_hidden()` leaves `selected` at `None`.

## Test 173

### File residence:
`tests/gui/table_browsed.rs`, lines 139-142

### Purpose:
Verify that the footer bar shows "1/1 match" when one recording is held (Req. 459).

### Assertion expectation:
With one recording held and matching, `footer()` is `1/1 match`.

## Test 174

### File residence:
`tests/gui/global_tab.rs`, lines 78-82

### Purpose:
Verify that the radio buttons "24 hours" and "12 hours" stand under "Time" (Req. 462).

### Assertion expectation:
With the tab clicked, both `24 hours` and `12 hours` are shown.

## Test 175

### File residence:
`tests/gui/global_tab.rs`, lines 84-87

### Purpose:
Verify that "24 hours" is chosen when no setting has been saved (Req. 463).

### Assertion expectation:
`Time::default().hours` is `Hours::TwentyFour`.

## Test 176

### File residence:
`tests/gui/global_tab.rs`, lines 89-92

### Purpose:
Verify that a time of day is shown with AM or PM with "12 hours" (Req. 465).

### Assertion expectation:
The date played of 2026-12-12 15:07:09 UTC is shown with ` 03:07:09 PM `.

## Test 177

### File residence:
`tests/gui/global_tab.rs`, lines 94-97

### Purpose:
Verify that a drop-down menu "Time zone" stands under "Time" (Req. 466).

### Assertion expectation:
With the tab clicked, `Time zone` is shown.

## Test 178

### File residence:
`tests/gui/global_tab.rs`, lines 99-102

### Purpose:
Verify that the first choice of "Time zone" is "UTC" (Req. 467).

### Assertion expectation:
The label of `Zone::choices()[0]` is `UTC`.

## Test 179

### File residence:
`tests/gui/global_tab.rs`, lines 104-107

### Purpose:
Verify that the second choice of "Time zone" is "Local" (Req. 468).

### Assertion expectation:
The label of `Zone::choices()[1]` is `Local`.

## Test 180

### File residence:
`tests/gui/global_tab.rs`, lines 109-113

### Purpose:
Verify that the whole hours from "UTC -12" to "UTC +12" follow "Local" in that order (Req. 469).

### Assertion expectation:
The choices after the second are the offsets -12 to 12 without 0, in that order.

## Test 181

### File residence:
`tests/gui/global_tab.rs`, lines 115-118

### Purpose:
Verify that a choice with a commonly known name is followed by that name in brackets (Req. 470).

### Assertion expectation:
The label of `Zone::Offset(2)` is `UTC +2 (EET)`.

## Test 182

### File residence:
`tests/gui/global_tab.rs`, lines 120-123

### Purpose:
Verify that "UTC" is chosen when no setting has been saved (Req. 471).

### Assertion expectation:
`Time::default().zone` is `Zone::Utc`.

## Test 183

### File residence:
`tests/gui/global_tab.rs`, lines 125-128

### Purpose:
Verify that the time zone of "Local" is that of the user's computer (Req. 473).

### Assertion expectation:
A date played in January shows the time of day that `chrono::Local` gives for it.

## Test 184

### File residence:
`tests/gui/global_tab.rs`, lines 130-133

### Purpose:
Verify that a drop-down menu "Date" stands under "Time" (Req. 474).

### Assertion expectation:
With the tab clicked, `Date` is shown.

## Test 185

### File residence:
`tests/gui/global_tab.rs`, lines 135-138

### Purpose:
Verify that the first choice of "Date" is "YYYY-MM-DD" (Req. 475).

### Assertion expectation:
The label of `DateForm::ALL[0]` is `YYYY-MM-DD`.

## Test 186

### File residence:
`tests/gui/global_tab.rs`, lines 140-144

### Purpose:
Verify that the other choices of "Date" are "DD/MM/YYYY", "MM/DD/YYYY" and "DD.MM.YYYY" (Req. 476).

### Assertion expectation:
The labels after the first are `DD/MM/YYYY`, `MM/DD/YYYY`, `DD.MM.YYYY`.

## Test 187

### File residence:
`tests/gui/global_tab.rs`, lines 146-149

### Purpose:
Verify that "YYYY-MM-DD" is chosen when no setting has been saved (Req. 477).

### Assertion expectation:
`Time::default().date` is `DateForm::YearFirst`.

## Test 188

### File residence:
`tests/gui/global_tab.rs`, lines 151-155

### Purpose:
Verify that a date played is shown in the form chosen in "Date" (Req. 478).

### Assertion expectation:
1 July 2026 is `2026-07-01`, `01/07/2026`, `07/01/2026`, `01.07.2026` in the four forms.

## Test 189

### File residence:
`tests/gui/global_tab.rs`, lines 157-160

### Purpose:
Verify that the "Global" tab has a header "UI" (Req. 479).

### Assertion expectation:
With the tab clicked, `UI` is shown.

## Test 190

### File residence:
`tests/gui/global_tab.rs`, lines 162-167

### Purpose:
Verify that the radio buttons "Brief" and "Verbose" stand after the text "Labels" (Req. 480).

### Assertion expectation:
The left of both `Brief` and `Verbose` is right of the right of `Labels`.

## Test 191

### File residence:
`tests/gui/global_tab.rs`, lines 169-172

### Purpose:
Verify that "Brief" is chosen when no setting has been saved (Req. 481).

### Assertion expectation:
`Global::default().labels` is `Labels::Brief`.

## Test 192

### File residence:
`tests/gui/global_tab.rs`, lines 174-177

### Purpose:
Verify that a game type is written out with "Verbose" (Req. 482).

### Assertion expectation:
The "Game type" cell of a game of RM has the text `Random Map`.

## Test 193

### File residence:
`tests/gui/global_tab.rs`, lines 179-182

### Purpose:
Verify that "APM" is written "Actions per minute" with "Verbose" (Req. 483).

### Assertion expectation:
`Labels::Verbose.text("APM")` is `Actions per minute`.

## Test 194

### File residence:
`tests/gui/global_tab.rs`, lines 184-187

### Purpose:
Verify that the sizes of a team format are joined by " vs " with "Verbose" (Req. 484).

### Assertion expectation:
The "Team format" cell of a game of two players has the text `1 vs 1`.

## Test 195

### File residence:
`tests/gui/global_tab.rs`, lines 189-193

### Purpose:
Verify that the choices under "Time" hold for a date played in the detail pane (Req. 487).

### Assertion expectation:
With "12 hours", the "Date played" row of `match_cells` holds `PM`.

## Test 196

### File residence:
`tests/gui/global_tab.rs`, lines 195-203

### Purpose:
Verify that a report's text gives a date played as "YYYY-MM-DD", in 24 hours and in UTC (Req. 489).

### Assertion expectation:
The text of a "Custom" report holds `Date: 2026-12-12, Time: 15:07:09 UTC`.

## Test 197

### File residence:
`tests/gui/global_tab.rs`, lines 205-208

### Purpose:
Verify that a date played in a time zone without a commonly known name is followed by its offset (Req. 491).

### Assertion expectation:
In UTC +11, the date played ends with ` UTC +11`.

## Test 198

### File residence:
`tests/gui/global_tab.rs`, lines 210-216

### Purpose:
Verify that the time zones have the commonly known names of the requirement (Req. 492).

### Assertion expectation:
The eighteen offsets named give HST to NZST in their order; a failure shows both lists.

## Test 199

### File residence:
`tests/gui/global_tab.rs`, lines 218-221

### Purpose:
Verify that a checkbox "Account for daylight savings" stands under "Time" (Req. 494).

### Assertion expectation:
With the tab clicked, `Account for daylight savings` is shown.

## Test 200

### File residence:
`tests/gui/global_tab.rs`, lines 223-226

### Purpose:
Verify that "N/A" is written "Not available" with "Verbose" (Req. 498).

### Assertion expectation:
`Labels::Verbose.text("N/A")` is `Not available`.

## Test 201

### File residence:
`tests/gui/global_tab.rs`, lines 228-231

### Purpose:
Verify that the summer time of CET and EET runs between the last Sundays of March and October at 01:00 UTC (Req. 501).

### Assertion expectation:
In UTC +2 in 2026, the second before and the second of each turn give EET, EEST, EEST, EET.

## Test 202

### File residence:
`tests/gui/global_tab.rs`, lines 233-236

### Purpose:
Verify that the summer time of North America runs from the second Sunday of March to the first of November (Req. 502).

### Assertion expectation:
In UTC -5 in 2026, the second before and the second of each turn give EST, EDT, EDT, EST.

## Test 203

### File residence:
`tests/gui/global_tab.rs`, lines 238-241

### Purpose:
Verify that the summer time of AEST runs from the first Sunday of October to the first Sunday of April (Req. 503).

### Assertion expectation:
In UTC +10 in 2026, the second before and the second of each turn give AEDT, AEST, AEST, AEDT.

## Test 204

### File residence:
`tests/gui/global_tab.rs`, lines 243-246

### Purpose:
Verify that the summer time of NZST runs from the last Sunday of September to the first Sunday of April (Req. 504).

### Assertion expectation:
In UTC +12 in 2026, the second before and the second of each turn give NZDT, NZST, NZST, NZDT.

## Test 205

### File residence:
`tests/gui/global_tab.rs`, lines 248-252

### Purpose:
Verify that a date played shown in summer time is followed by the summer name of its time zone (Req. 506).

### Assertion expectation:
The ten time zones with summer time give AKDT to NZDT in their order; a failure shows both lists.

## Test 206

### File residence:
`tests/gui/global_tab.rs`, lines 254-257

### Purpose:
Verify that "Local", while ticked, shows a date played in the computer's time, summer time included (Req. 507).

### Assertion expectation:
A date played on 1 July shows the time of day that `chrono::Local` gives for it.

## Test 207

### File residence:
`tests/gui/global_tab.rs`, lines 259-262

### Purpose:
Verify that the checkbox of daylight savings is disabled while the time zone chosen has no summer time (Req. 510).

### Assertion expectation:
`Zone::Utc.has_summer()`, which enables the checkbox, is false.

## Test 208

### File residence:
`tests/gui/global_tab.rs`, lines 264-267

### Purpose:
Verify that a checkbox "Show seconds" stands under "Time" (Req. 511).

### Assertion expectation:
With the tab clicked, `Show seconds` is shown.

## Test 209

### File residence:
`tests/gui/global_tab.rs`, lines 269-272

### Purpose:
Verify that the time of day of a date played is shown without its seconds while "Show seconds" is unticked (Req. 513).

### Assertion expectation:
The date played of 12:28:56 UTC ends with ` 12:28 UTC`.

## Test 210

### File residence:
`tests/players_and_chat.rs`, lines 101-104

### Purpose:
Verify that a player who typed the cheat code "black death" won (Draft Req. 519).

### Assertion expectation:
In a match with cheats, after player 1 typed cheat 105, the outcome of player 1 is shown as `Won`.

## Test 211

### File residence:
`tests/players_and_chat.rs`, lines 106-109

### Purpose:
Verify that the opponent of a player who typed "black death" lost (Draft Req. 520).

### Assertion expectation:
In a match with cheats, after player 1 typed cheat 105, the outcome of player 2 is shown as `Lost`.

## Test 212

### File residence:
`tests/players_and_chat.rs`, lines 111-114

### Purpose:
Verify that a cheat code decides no outcome in a match without cheats enabled (Draft Req. 547).

### Assertion expectation:
In a match without cheats, after player 1 typed cheat 114, the outcome of player 1 is shown as `N/A`.

## Test 213

### File residence:
`tests/raw/raw_menu.rs`, lines 24-32

### Purpose:
Verify that "Export raw text" stands last in the menu of a recording (Req. 654).

### Assertion expectation:
No text of the menu stands under `Export raw text`; a failure lists those that do.

## Test 214

### File residence:
`tests/raw/raw_text.rs`, lines 49-52

### Purpose:
Verify that the text file is proposed under the recording's file name with ".txt" (Req. 529).

### Assertion expectation:
For the selected `game.aoe2record`, the name of `raw_export` is `game.txt`.

## Test 215

### File residence:
`tests/raw/raw_text.rs`, lines 54-57

### Purpose:
Verify that the text file starts with a part headed "Header" (Req. 530).

### Assertion expectation:
The first line of the raw text is `Header`.

## Test 216

### File residence:
`tests/raw/raw_text.rs`, lines 59-66

### Purpose:
Verify that the part "Header" gives each row of the detail pane's match data (Req. 531).

### Assertion expectation:
Each row of `match_rows` is a line of the raw text, as `label: value`; none is missing.

## Test 217

### File residence:
`tests/raw/raw_text.rs`, lines 68-71

### Purpose:
Verify that the part "Header" gives each player of the player table on a line (Req. 532).

### Assertion expectation:
The raw text of a recording of 2 players has 2 lines starting `Player: `.

## Test 218

### File residence:
`tests/raw/raw_text.rs`, lines 73-76

### Purpose:
Verify that the part "Header" says that the rest of the header is left out (Req. 533).

### Assertion expectation:
A line of the raw text is `The rest of the header is left out.`

## Test 219

### File residence:
`tests/raw/raw_text.rs`, lines 78-81

### Purpose:
Verify that a line starts with the game time of its operation (Req. 536).

### Assertion expectation:
The line of an action after a sync of 1500 ms starts with `00:00:01.500  `.

## Test 220

### File residence:
`tests/raw/raw_text.rs`, lines 83-87

### Purpose:
Verify that a line names the kind of its operation (Req. 537).

### Assertion expectation:
An action, a chat and a postgame block give the kinds `action`, `chat`, `postgame block`.

## Test 221

### File residence:
`tests/raw/raw_text.rs`, lines 89-92

### Purpose:
Verify that the line of an action gives the name of the player who gave it (Req. 538).

### Assertion expectation:
The line of a command of player 1 holds `Alice`.

## Test 222

### File residence:
`tests/raw/raw_text.rs`, lines 94-97

### Purpose:
Verify that the line of an action gives the name of a kind that is known (Req. 539).

### Assertion expectation:
The line of a resignation holds `resign`.

## Test 223

### File residence:
`tests/raw/raw_text.rs`, lines 99-102

### Purpose:
Verify that the line of an action gives the number of a kind that is not known (Req. 540).

### Assertion expectation:
The line of an action of kind 9 holds `kind 9`.

## Test 224

### File residence:
`tests/raw/raw_text.rs`, lines 104-107

### Purpose:
Verify that the line of a cheat code gives the cheat code's text (Req. 542).

### Assertion expectation:
The line of cheat 114 holds `cheat code "i r winner"`.

## Test 225

### File residence:
`tests/raw/raw_text.rs`, lines 109-112

### Purpose:
Verify that the line of the postgame block gives its bytes as hexadecimal numbers (Req. 546).

### Assertion expectation:
The line of the postgame block ends with `ce a4 59 b1 05 db 7b 43`.

## Test 226

### File residence:
`tests/filter/filter_by_length.rs`, lines 63-66

### Purpose:
Verify that the button "Filter" opens a window titled "Filter" (Req. 549).

### Assertion expectation:
After a click on `Filter`, the text `Filter` is shown twice: the button and the title.

## Test 227

### File residence:
`tests/filter/filter_by_length.rs`, lines 68-71

### Purpose:
Verify that the left knob of the slider sets the minimum game length (Req. 552).

### Assertion expectation:
A drag from a quarter of the slider towards its middle changes the left field from `00:00:00`.

## Test 228

### File residence:
`tests/filter/filter_by_length.rs`, lines 73-76

### Purpose:
Verify that the right knob of the slider sets the maximum game length (Req. 553).

### Assertion expectation:
A drag from three quarters of the slider towards its middle changes the right field from `100:00:00`.

## Test 229

### File residence:
`tests/filter/filter_by_length.rs`, lines 78-81

### Purpose:
Verify that the left end of the slider stands for the game length 00:00:00 (Req. 554).

### Assertion expectation:
`LengthFilter::seconds_at(0.0)` is 0.

## Test 230

### File residence:
`tests/filter/filter_by_length.rs`, lines 83-86

### Purpose:
Verify that a game length typed in the left text field becomes the minimum (Req. 558).

### Assertion expectation:
With `00:10:00` typed over the left field, the left field shows `00:10:00`.

## Test 231

### File residence:
`tests/filter/filter_by_length.rs`, lines 88-91

### Purpose:
Verify that the minimum game length is 00:00:00 when the application starts (Req. 561).

### Assertion expectation:
The minimum of a new collection is shown as `00:00:00`.

## Test 232

### File residence:
`tests/filter/filter_by_length.rs`, lines 93-96

### Purpose:
Verify that the maximum game length is 100:00:00 when the application starts (Req. 562).

### Assertion expectation:
The maximum of a new collection is shown as `100:00:00`.

## Test 233

### File residence:
`tests/filter/filter_by_length.rs`, lines 98-101

### Purpose:
Verify that a recording shorter than the minimum game length is not shown (Req. 563).

### Assertion expectation:
Of games of 1, 10 and 100 minutes, a minimum of 10 minutes shows the second and third.

## Test 234

### File residence:
`tests/outcome/site_outcome.rs`, lines 45-48

### Purpose:
Verify that "Winner" shows the winner of a result of ageofempires.com (Req. 672, 676).

### Assertion expectation:
With "Win" answered for Alice and no resignation, "Winner" is `Alice`.

## Test 235

### File residence:
`tests/outcome/site_outcome.rs`, lines 50-53

### Purpose:
Verify that an answer with HTTP status 204 is told apart from every other answer (Req. 566).

### Assertion expectation:
`status_failure` of status 204 is `Failure::NoContent`.

## Test 236

### File residence:
`tests/outcome/site_outcome.rs`, lines 55-58

### Purpose:
Verify that "Drop/Disconnect" is "No" for a match answered with a result (Req. 567).

### Assertion expectation:
With "Win" and "Loss" answered for match 7, the column's value is `No`.

## Test 237

### File residence:
`tests/menu/recording_menu.rs`, lines 40-45

### Purpose:
Verify that the items of the menu stand in the order of Requirements 573 to 576 (Req. 577).

### Assertion expectation:
The tops of the four items, in that order, rise strictly.

## Test 238

### File residence:
`tests/menu/recording_menu.rs`, lines 47-53

### Purpose:
Verify that "Open containing folder" opens the folder with the file selected (Req. 578, 579).

### Assertion expectation:
`reveal` of a file is `explorer`, `/select,` and the file's path.

## Test 239

### File residence:
`tests/menu/recording_menu.rs`, lines 55-59

### Purpose:
Verify that "View match in ageofempires.com" opens the match's page (Req. 580).

### Assertion expectation:
For match 42 the page is `.../stats/match-details/?matchId=42&game=age2&profileId=1001`.

## Test 240

### File residence:
`tests/menu/recording_menu.rs`, lines 61-65

### Purpose:
Verify that "View match in aoe2insights.com" opens the match's page (Req. 581).

### Assertion expectation:
For match 42 the page is `https://www.aoe2insights.com/match/42/`.

## Test 241

### File residence:
`tests/menu/recording_menu.rs`, lines 67-71

### Purpose:
Verify that "View match in aoe2companion.com" opens the match's page (Req. 582).

### Assertion expectation:
For match 42 the page is `https://www.aoe2companion.com/matches/42`.

## Test 242

### File residence:
`tests/report/chat_report.rs`, lines 78-82

### Purpose:
Verify that the choices are "Elo deflation", "Disconnect abuse", "Chat messages" and "Custom" (Req. 584).

### Assertion expectation:
The names of `Violation::ALL` are those four, in that order.

## Test 243

### File residence:
`tests/report/chat_report.rs`, lines 84-89

### Purpose:
Verify that the groups are in the order the matches were played (Req. 588).

### Assertion expectation:
Of "late" and "early", held in that order, the groups are `early.aoe2record`, `late.aoe2record`.

## Test 244

### File residence:
`tests/report/chat_report.rs`, lines 91-94

### Purpose:
Verify that "Make report" with no chat message ticked says so and makes no report (Req. 594, 595).

### Assertion expectation:
The error is `no chat messages ticked`.

## Test 245

### File residence:
`tests/report/chat_report.rs`, lines 96-100

### Purpose:
Verify that the body has one line for each match, as Requirement 200 describes (Req. 597).

### Assertion expectation:
The fifth line is `Match: 42, Date: 2025-10-31, Time: 09:22:09 UTC, Replay: AgeIIDE_Replay_42.aoe2record`.

## Test 246

### File residence:
`tests/report/chat_report.rs`, lines 102-105

### Purpose:
Verify that a ticked chat message is quoted under the line of its match (Req. 598, 601).

### Assertion expectation:
The seventh line is `00:00:02 [All] "noob"`.

## Test 247

### File residence:
`tests/report/chat_report.rs`, lines 107-110

### Purpose:
Verify that "Chat messages" has its tooltip (Req. 600).

### Assertion expectation:
The tooltip is "Report the ticked chat messages that the reported player sent."

## Test 248

### File residence:
`tests/report/chat_report.rs`, lines 112-115

### Purpose:
Verify that the text field "Subject" holds "Inappropriate chat messages" (Req. 608).

### Assertion expectation:
The subject of the report is `Inappropriate chat messages`.

## Test 249

### File residence:
`tests/report/chat_report.rs`, lines 117-120

### Purpose:
Verify that a chat message of the selected player has a checkbox that ticks it; keeps `group` under CRAP 10 (Req. 591).

### Assertion expectation:
After a click on `[00:00:01] Alice (All): gg` in the drawn list, the recording's `quoted` is `[1]`.

## Test 250

### File residence:
`tests/report/chat_report.rs`, lines 122-126

### Purpose:
Verify that "Make report" for "Chat messages" says when the selected player sent no chat message at all.

### Assertion expectation:
The error is `no chat messages available for selected player`.

## Test 251

### File residence:
`tests/outcome/team_winner.rs`, lines 20-23

### Purpose:
Verify that a team wins when every other team resigned whole, though one of its own resigned (Req. 686).

### Assertion expectation:
In a 2v2 with players 1, 3 and 4 resigned, "Winner" is `Team 1`.

## Test 252

### File residence:
`tests/columns/match_id_column.rs`, lines 8-11

### Purpose:
Verify that "Match ID" is hidden when no setting has been saved (Req. 635).

### Assertion expectation:
`Options::default()` hides `Column::MatchId`.

## Test 253

### File residence:
`tests/folders/local_only.rs`, lines 12-17

### Purpose:
Verify that "Save fetched recordings in" offers "Local" and "Custom" (Req. 625).

### Assertion expectation:
With "Options" clicked, both `Local` and `Custom` are shown; a failure lists the one missing.

## Test 254

### File residence:
`tests/duplicates/one_row.rs`, lines 44-50

### Purpose:
Verify that only one of two duplicates opened together is loaded (Req. 664).

### Assertion expectation:
With the options as first saved, two duplicates dropped on the window give the footer `1 match`.

## Test 255

### File residence:
`tests/duplicates/one_row.rs`, lines 52-55

### Purpose:
Verify that no message is shown about a duplicate that is replaced (Req. 665).

### Assertion expectation:
After a duplicate was replaced, `has_messages` is false.

## Test 256

### File residence:
`tests/duplicates/one_row.rs`, lines 57-66

### Purpose:
Verify that a recording fetched takes the place of its duplicate (Req. 666).

### Assertion expectation:
A recording that arrives from a fetch while its duplicate is held leaves only `second.aoe2record` held.

## Test 257

### File residence:
`tests/duplicates/one_row.rs`, lines 68-74

### Purpose:
Verify that the "Table" tab has the checkbox "Allow duplicate matches in the table" (Req. 651).

### Assertion expectation:
With "Options" and "Table" clicked, `Allow duplicate matches in the table` is shown.

## Test 258

### File residence:
`tests/duplicates/one_row.rs`, lines 76-79

### Purpose:
Verify that a recording with another date played is no duplicate (Req. 650).

### Assertion expectation:
Two recordings of the same players played a second apart are both held.

## Test 259

### File residence:
`tests/report/uncompressed.rs`, lines 72-75

### Purpose:
Verify that "Skip compression when possible" is unticked when no setting has been saved (Req. 638).

### Assertion expectation:
`Options::default().skip_compression` is false.

## Test 260

### File residence:
`tests/report/uncompressed.rs`, lines 77-82

### Purpose:
Verify that the choice of "Skip compression when possible" is kept between runs (Req. 639).

### Assertion expectation:
Options with it ticked, written as JSON and read again, have it ticked.

## Test 261

### File residence:
`tests/report/uncompressed.rs`, lines 84-87

### Purpose:
Verify that a recording held as a file of its own keeps its file name (Req. 642).

### Assertion expectation:
The first recording in the report's folder is `m0.aoe2record`.

## Test 262

### File residence:
`tests/report/uncompressed.rs`, lines 89-92

### Purpose:
Verify that a report of more than 5 matches holds zip files though compression is skipped (Req. 644).

### Assertion expectation:
With 6 matches the only zip file of the report's folder is `replay_files.zip`.

## Test 263

### File residence:
`tests/report/uncompressed.rs`, lines 94-99

### Purpose:
Verify that "report.txt" of a report with no zip file says the replay files are attachments (Req. 645).

### Assertion expectation:
`report.txt` holds `You can find their replay files as attachments.`

## Test 264

### File residence:
`tests/report/uncompressed.rs`, lines 101-104

### Purpose:
Verify that the progress line of a report with no zip file is "Aggregating files of replays..." (Req. 646).

### Assertion expectation:
`Step::Aggregating.working_for(Packing::Loose)` is `Aggregating files of replays...`.

## Test 265

### File residence:
`tests/report/uncompressed.rs`, lines 106-109

### Purpose:
Verify that a recording larger than 50 000 000 bytes is put in a zip file of its own (Req. 648).

### Assertion expectation:
The only zip file of the report's folder is `m0.aoe2record.zip`.

## Test 266

### File residence:
`tests/report/uncompressed.rs`, lines 111-118

### Purpose:
Verify that a recording whose own zip file is larger than 50 000 000 bytes gives a warning (Req. 649).

### Assertion expectation:
The warning is `Warning: replay file m0.aoe2record is larger than 50mb. It may not be possible to submit as ...`.

## Test 267

### File residence:
`tests/asking/asked_after.rs`, lines 61-68

### Purpose:
Verify that "Drop/Disconnect" shows the answer once ageofempires.com has answered (Req. 658, 728).

### Assertion expectation:
With the checkbox ticked, once the made-up server answers HTTP 204 for a file dropped, `Yes` is shown.

## Test 268

### File residence:
`tests/asking/asked_after.rs`, lines 70-74

### Purpose:
Verify that an export writes "N/A" for a "Drop/Disconnect" that shows a spinner (Req. 670).

### Assertion expectation:
The CSV row of an awaiting recording ends with `Ranked,N/A,No`.

## Test 269

### File residence:
`tests/asking/asked_after.rs`, lines 76-83

### Purpose:
Verify that a recording fetched is shown before ageofempires.com has answered about its match (Req. 677).

### Assertion expectation:
A fetch of one recording sends the made-up server no request to `GetMatchDetail`.

## Test 270

### File residence:
`tests/asking/asked_after.rs`, lines 85-88

### Purpose:
Verify that "Winner" shows a spinner while ageofempires.com has not answered (Req. 674).

### Assertion expectation:
`awaits_winner` is true for a recording with no winner that awaits the site.

## Test 271

### File residence:
`tests/asking/asked_after.rs`, lines 90-94

### Purpose:
Verify that "Check for drops" asks about a recording whose "Drop/Disconnect" is "N/A" (Req. 742).

### Assertion expectation:
After `check_drops`, `due` holds one query, for match 7, though the recording holds a winner.

## Test 272

### File residence:
`tests/asking/asked_after.rs`, lines 96-99

### Purpose:
Verify that the window has a button "Check for drops" (Req. 679).

### Assertion expectation:
`Check for drops` is shown in a window just opened.

## Test 273

### File residence:
`tests/startup/startup_load.rs`, lines 67-73

### Purpose:
Verify that the recordings loaded at startup are those played last (Req. 609).

### Assertion expectation:
Of three recordings played at 100, 300 and 200, `played_last` with 2 gives `new` then `middle`.

## Test 274

### File residence:
`tests/startup/startup_load.rs`, lines 75-80

### Purpose:
Verify that "Open local recs on app startup" stands under the header "Startup" (Req. 613).

### Assertion expectation:
The checkbox stands below `Startup` and above `Time`.

## Test 275

### File residence:
`tests/startup/startup_load.rs`, lines 82-87

### Purpose:
Verify that no match data is fetched for a batch loaded while the checkbox is unticked (Req. 730).

### Assertion expectation:
After `AgeIIDE_Replay_7.aoe2record` was loaded at startup, the made-up server was asked 0 times.

## Test 276

### File residence:
`tests/accounts/account_choice.rs`, lines 78-81

### Purpose:
Verify that the first start with more than one savegame folder asks which account to use (Req. 619).

### Assertion expectation:
A window starting in a home with two accounts shows `Which account's savegame folder should be used?`.

## Test 277

### File residence:
`tests/accounts/account_choice.rs`, lines 83-88

### Purpose:
Verify that the savegame folder is that of the account the user chose (Req. 621).

### Assertion expectation:
With Alice clicked, whose savegame folder holds one recording and Bob's two, `1 match` is shown.

## Test 278

### File residence:
`tests/players_and_chat.rs`, lines 19-24

### Purpose:
Verify that each of the eight player colours has a picture for its swatch (Req. 61).

### Assertion expectation:
`Icon::of_colour` gives a picture for all 8 colour names, Blue to Orange.

## Test 279

### File residence:
`tests/events/chat_events.rs`, lines 40-44

### Purpose:
Verify that events and chat messages stand together in the order of their in-game times (Req. 693).

### Assertion expectation:
Of a message, an advance and a message a second apart, the second line is the advance.

## Test 280

### File residence:
`tests/events/chat_events.rs`, lines 46-52

### Purpose:
Verify that a player's first advance is to the age after the starting age (Req. 700).

### Assertion expectation:
With the starting age Castle, the first notice gives `advanced to the Imperial Age.`.

## Test 281

### File residence:
`tests/events/chat_events.rs`, lines 54-57

### Purpose:
Verify that the name of the player a chat message was sent to is in that player's colour (Req. 706).

### Assertion expectation:
The span `Carol` of a message sent to Carol has the colour of red, `FB0000`.

## Test 282

### File residence:
`tests/events/chat_events.rs`, lines 59-76

### Purpose:
Verify that the detail pane draws the events in its chat (Req. 687, 690).

### Assertion expectation:
With the row clicked and the detail pane scrolled down, `[00:00:01] Bob resigned.` is shown.

## Test 283

### File residence:
`tests/fetch/delayed.rs`, lines 67-70

### Purpose:
Verify that a request answered 429 is made again after the wait while the checkbox is ticked (Req. 709).

### Assertion expectation:
With answers 429 and then 200, the request is sent 2 times.

## Test 284

### File residence:
`tests/fetch/delayed.rs`, lines 72-75

### Purpose:
Verify that a request answered 429 again after the wait is not made a third time (Req. 713).

### Assertion expectation:
With answers 429, 429 and 200, the request is sent 2 times.

## Test 285

### File residence:
`tests/fetch/delayed.rs`, lines 77-100

### Purpose:
Verify that no other request is sent during the wait after a 429 (Req. 711).

### Assertion expectation:
A request of another thread, made during the wait, was not sent at the end of any second of the wait.

## Test 286

### File residence:
`tests/fetch/delayed.rs`, lines 102-106

### Purpose:
Verify that a change of the request delay holds from the next request (Req. 723).

### Assertion expectation:
With the delay set from 2 to 0 after the first request, sleep and real time before the second add up to 0.0.

## Test 287

### File residence:
`tests/fetch/delayed.rs`, lines 108-114

### Purpose:
Verify that a change of the retry checkbox holds from the next request (Req. 722).

### Assertion expectation:
Ticked after a request that was not made again, the next request answered 429 is sent 2 times.

## Test 288

### File residence:
`tests/asking/asked_after.rs`, lines 101-106

### Purpose:
Verify that the message gives the number of recordings whose match was not asked about (Req. 718).

### Assertion expectation:
With 3 recordings and a 429 for the second, the message ends `Recordings not asked about: 2.`

## Test 289

### File residence:
`tests/asking/asked_after.rs`, lines 108-112

### Purpose:
Verify that a match data fetch shows its progress as "Fetching match data... (n/m)" (Req. 732).

### Assertion expectation:
Progress 1 of 2 of a match data fetch is shown as `Fetching match data... (1/2)`.

## Test 290

### File residence:
`tests/asking/asked_after.rs`, lines 114-123

### Purpose:
Verify that n of the progress is the number of recordings asked about so far (Req. 734).

### Assertion expectation:
A match data fetch of 2 recordings tells progress with 1 and then 2 done.

## Test 291

### File residence:
`tests/asking/asked_after.rs`, lines 125-128

### Purpose:
Verify that "Check for drops" asks about a recording not dropped whose "Winner" is "N/A" (Req. 743).

### Assertion expectation:
After `check_drops`, `due` holds one query for a recording with `dropped` false and no winner.

## Test 292

### File residence:
`tests/asking/asked_after.rs`, lines 130-133

### Purpose:
Verify that "Check for drops" does not ask about a recording whose drop and winner are known (Req. 744).

### Assertion expectation:
After `check_drops`, `due` is empty for a recording with `dropped` false and a winner.

## Test 293

### File residence:
`tests/asking/asked_after.rs`, lines 135-138

### Purpose:
Verify that "Check for drops" does not ask about a recording whose "Drop/Disconnect" is "Yes" (Req. 745).

### Assertion expectation:
After `check_drops`, `due` is empty for a recording with `dropped` true and no winner.

## Test 294

### File residence:
`tests/asking/asked_after.rs`, lines 140-145

### Purpose:
Verify that a recording still awaited when the match data fetch ends shows "N/A" (Req. 715, 739).

### Assertion expectation:
After `release`, `Column::DropDisconnect` does not await the recording that `check_drops` awaited.

## Test 295

### File residence:
`tests/asking/data_fetch_shown.rs`, lines 82-89

### Purpose:
Verify that a match data fetch starts once every recording of the batch is loaded (Req. 729, 735).

### Assertion expectation:
With the checkbox ticked and 2 files dropped, `Fetching match data... (0/2)` is shown.

## Test 296

### File residence:
`tests/asking/data_fetch_shown.rs`, lines 91-98

### Purpose:
Verify that the wait after a 429 is shown during a match data fetch (Req. 736).

### Assertion expectation:
With every answer 429 and the sleep held, `Retrying in 60 seconds...` is shown.

## Test 297

### File residence:
`tests/asking/data_fetch_shown.rs`, lines 100-105

### Purpose:
Verify that "Cancel Fetch" is shown while match data is fetched (Req. 737).

### Assertion expectation:
While the made-up server holds its answer back, `Cancel Fetch` is shown.

## Test 298

### File residence:
`tests/asking/data_fetch_shown.rs`, lines 107-114

### Purpose:
Verify that "Cancel Fetch" stops the match data fetch (Req. 738).

### Assertion expectation:
With 2 recordings and "Cancel Fetch" clicked during the first request, the server was asked 1 time.

## Test 299

### File residence:
`tests/asking/data_fetch_shown.rs`, lines 116-119

### Purpose:
Verify that a message says that the server received too many requests (Req. 717).

### Assertion expectation:
With the retry checkbox unticked and every answer 429, the window mentions the text of HTTP 429.

## Test 300

### File residence:
`tests/asking/data_fetch_shown.rs`, lines 121-126

### Purpose:
Verify that no request is sent for the other recordings awaited after a 429 not made again (Req. 714).

### Assertion expectation:
With 2 recordings and every answer 429, the server was asked 1 time, five frames after the message.

## Test 301

### File residence:
`tests/asking/data_fetch_shown.rs`, lines 128-131

### Purpose:
Verify that the window does not show "Check for drops" while the checkbox is ticked (Req. 740).

### Assertion expectation:
With `match_data` ticked, `Check for drops` is not shown.

## Test 302

### File residence:
`tests/asking/data_fetch_shown.rs`, lines 133-142

### Purpose:
Verify that "Check for drops" is disabled while match data is fetched (Req. 741).

### Assertion expectation:
With the button clicked and `Cancel Fetch` shown, the text of `Check for drops` is drawn faded.

## Test 303

### File residence:
`tests/startup/startup_load.rs`, lines 91-97

### Purpose:
Verify that the outcome data checkbox stands directly after "Open local recs on app startup" (Req. 725, 726).

### Assertion expectation:
No text of the tab starts between the tops of the two labels, the second below the first.

## Test 304

### File residence:
`tests/startup/startup_load.rs`, lines 99-102

### Purpose:
Verify that the outcome data checkbox is unticked when no setting has been saved (Req. 727).

### Assertion expectation:
`Options::default().match_data` is false.

## Test 305

### File residence:
`tests/startup/startup_load.rs`, lines 104-109

### Purpose:
Verify that match data is fetched for a batch loaded while the checkbox is ticked (Req. 728).

### Assertion expectation:
After `AgeIIDE_Replay_7.aoe2record` was loaded at startup, the made-up server was asked 1 time.

## Test 306

### File residence:
`tests/accounts/account_choice.rs`, lines 90-95

### Purpose:
Verify that a request other than a fetch's is made again after a 429 (Req. 710).

### Assertion expectation:
With the first request for an account's player name answered 429, `Alice` and `Bob` are both shown.

## Test 307

### File residence:
`tests/accounts/account_choice.rs`, lines 97-102

### Purpose:
Verify that the request delay holds for a request other than a fetch's (Req. 721).

### Assertion expectation:
With the delay ticked and two accounts, the made-up sleep was called at least once.

## Test 308

### File residence:
`tests/players_and_chat.rs`, lines 116-120

### Purpose:
Verify that the selected player's Steam ID is shown (Req. 127).

### Assertion expectation:
With `steamId` 76561198016676609 answered, the player card's third row is that number.

## Test 309

### File residence:
`tests/recordings.rs`, lines 171-178

### Purpose:
Verify that the recording list is sorted by the column whose heading is clicked (Req. 33).

### Assertion expectation:
Sorted by `Column::DatePlayed`, recordings played at 200 and 100 start with the one of 100.

## Test 310

### File residence:
`tests/report/report_steps.rs`, lines 108-114

### Purpose:
Verify that a zip file holds each recording so that it can be read back (Req. 185).

### Assertion expectation:
The CRC-32 written for a recording file of `123456789` is `CBF43926`.

## Test 311

### File residence:
`tests/report/report_steps.rs`, lines 116-130

### Purpose:
Verify that the progress window follows the making of a report to its end (Req. 236).

### Assertion expectation:
Drawn until the report of 5 matches is made, `progress::show` returns the report.

## Test 312

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 176-179

### Purpose:
Verify that "Retrying in n seconds..." is shown only during the wait (Req. 270).

### Assertion expectation:
After a request answered 429 was made again, `Gate::retrying` gives nothing.

## Test 313

### File residence:
`tests/asking/asked_after.rs`, lines 147-153

### Purpose:
Verify that "Drop/Disconnect" shows "N/A" once an answer that does not say has come (Req. 658).

### Assertion expectation:
After `answered` with the answer to HTTP 404, `Column::DropDisconnect` does not await the recording.

## Test 314

### File residence:
`tests/asking/data_fetch_shown.rs`, lines 144-149

### Purpose:
Verify that a request of a match data fetch is made again after a 429 (Req. 710).

### Assertion expectation:
With the first answer 429 and the second HTTP 204, `Yes` is shown for the file dropped.

## Test 315

### File residence:
`tests/accounts/account_choice.rs`, lines 104-109

### Purpose:
Verify that a request is delayed only while the delay checkbox is ticked (Req. 720).

### Assertion expectation:
With the checkbox unticked and two accounts, the made-up sleep was called 0 times.

## Test 316

### File residence:
`tests/recordings.rs`, lines 69-72

### Purpose:
Verify that the progress of loading shows no recording loaded at its start (Req. 14).

### Assertion expectation:
The progress `parsing` starts with for 2 files is `Parsing 0/2`.

## Test 317

### File residence:
`tests/recordings.rs`, lines 74-84

### Purpose:
Verify that the progress of loading counts each recording loaded (Req. 14).

### Assertion expectation:
The job of `parsing` for 2 files tells `Parsing 1/2` and then `Parsing 2/2`.

## Test 318

### File residence:
`tests/rules.rs`, lines 48-54

### Purpose:
Enforce that no function is longer than 60 lines (Rule 11).

### Assertion expectation:
No function in `src/` or `tests/` spans more than 60 lines; a failure lists the file and line of each.

## Test 319

### File residence:
`tests/rules.rs`, lines 19-26

### Purpose:
Enforce that the code has no comments (Rule 10).

### Assertion expectation:
No `.rs` file in `src/` or `tests/` has a line starting with `//` or holding `/*`; a failure lists the files.
