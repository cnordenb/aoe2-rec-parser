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

- [Test 1](#test-1): no averages with one recording held
- [Test 2](#test-2): the mean length is shown
- [Test 3](#test-3): players are recognised by profile ID
- [Test 4](#test-4): AI players are left out of averages
- [Test 5](#test-5): a player in every recording is chosen
- [Test 6](#test-6): a chosen player's mean APM is shown
- [Test 7](#test-7): no pooled APM with a chosen player
- [Test 8](#test-8): pooled APM without a chosen player
- [Test 9](#test-9): a player in several recordings can be picked
- [Test 10](#test-10): a picked player is chosen
- [Test 11](#test-11): a chosen player's win rate is shown
- [Test 12](#test-12): win rates leave out games without a winner
- [Test 13](#test-13): recordings export one row each
- [Test 14](#test-14): players export one row each
- [Test 15](#test-15): exported values are separated by commas
- [Test 16](#test-16): exports start with a byte order mark
- [Test 17](#test-17): the text of Support
- [Test 18](#test-18): the link of Support
- [Test 19](#test-19): Donate opens Ko-fi
- [Test 20](#test-20): About's first line
- [Test 21](#test-21): About's second line
- [Test 22](#test-22): About's third line
- [Test 23](#test-23): the link of the Game Content Usage Rules
- [Test 24](#test-24): About shows the program's version
- [Test 25](#test-25): About's source line
- [Test 26](#test-26): the link of the source
- [Test 27](#test-27): About's thanks
- [Test 28](#test-28): the link of aoc-mgz
- [Test 29](#test-29): no text of the Help windows overlaps
- [Test 30](#test-30): the map is named
- [Test 31](#test-31): the game type is shown
- [Test 32](#test-32): the team format counts AI players
- [Test 33](#test-33): players without a team each make a team
- [Test 34](#test-34): a ranked game is shown as ranked
- [Test 35](#test-35): the victory condition is shown
- [Test 36](#test-36): the starting age is shown
- [Test 37](#test-37): the starting resources are shown
- [Test 38](#test-38): the population limit is shown
- [Test 39](#test-39): the game speed is shown as a number
- [Test 40](#test-40): the map size is shown
- [Test 41](#test-41): the reveal map setting is shown
- [Test 42](#test-42): the AI difficulty is shown
- [Test 43](#test-43): locked teams are shown
- [Test 44](#test-44): locked speed is shown
- [Test 45](#test-45): the treaty length is shown
- [Test 46](#test-46): allowed cheats are shown
- [Test 47](#test-47): the full tech tree setting is shown
- [Test 48](#test-48): a ranked game shows no settings
- [Test 49](#test-49): an unknown value is shown as N/A
- [Test 50](#test-50): the players are grouped by team
- [Test 51](#test-51): a player's colour has a swatch
- [Test 52](#test-52): a player's colour is named
- [Test 53](#test-53): a player's name is read
- [Test 54](#test-54): a player's civilization is named
- [Test 55](#test-55): a player's rating is read
- [Test 56](#test-56): a player's profile ID is read
- [Test 57](#test-57): APM is commands per real-time minute
- [Test 58](#test-58): a player's outcome is shown
- [Test 59](#test-59): chat that a player sent is shown
- [Test 60](#test-60): a chat message shows when it was sent
- [Test 61](#test-61): a chat message shows its sender
- [Test 62](#test-62): chat on channel 1 was sent to all
- [Test 63](#test-63): chat on channel 0 was sent to the team
- [Test 64](#test-64): chat to one player names that player
- [Test 65](#test-65): a taunt is shown as its text in brackets after its number
- [Test 66](#test-66): chat before the game started is left out
- [Test 67](#test-67): notices written by the game are left out
- [Test 68](#test-68): the selected player's name is shown
- [Test 69](#test-69): the selected player's profile ID is shown
- [Test 70](#test-70): the selected player's Steam ID is shown
- [Test 71](#test-71): a Steam ID not found is N/A
- [Test 72](#test-72): the player card with no player says so
- [Test 73](#test-73): "Winner" is shown after "Ranked"
- [Test 74](#test-74): a winning team of one shows the player
- [Test 75](#test-75): a winning team of more shows its number
- [Test 76](#test-76): no recorded winner is "N/A"
- [Test 77](#test-77): the first sample gives its date and length
- [Test 78](#test-78): the second sample gives its date and length
- [Test 79](#test-79): the third sample gives its date and length
- [Test 80](#test-80): date played is read from the recording
- [Test 81](#test-81): date played is shown as ISO date and time in UTC
- [Test 82](#test-82): game length is the in-game time of every sync
- [Test 83](#test-83): game length is shown as hh:mm:ss
- [Test 84](#test-84): a file that fails is named with the reason
- [Test 85](#test-85): the valid files of a drop load when others fail
- [Test 86](#test-86): a drop that loads nothing keeps the recordings held
- [Test 87](#test-87): a recording that ends in a postgame block gives its length
- [Test 88](#test-88): several recordings load together
- [Test 89](#test-89): at most 500 recordings are held
- [Test 90](#test-90): skipped recordings are named
- [Test 91](#test-91): new recordings can be added
- [Test 92](#test-92): new recordings replace by default
- [Test 93](#test-93): loading shows its progress
- [Test 94](#test-94): the window has its title
- [Test 95](#test-95): Clear removes every recording
- [Test 96](#test-96): the recording list has its columns
- [Test 97](#test-97): Drop/Disconnect of a recording that names no match
- [Test 98](#test-98): a column heading sorts the list
- [Test 99](#test-99): the same heading again reverses the sort
- [Test 100](#test-100): Remove takes one recording away
- [Test 101](#test-101): the footer bar shows the number of matches
- [Test 102](#test-102): the footer bar shows one match in the singular
- [Test 103](#test-103): an unticked checkbox ticks
- [Test 104](#test-104): a ticked checkbox unticks
- [Test 105](#test-105): Remove selected removes the ticked recordings
- [Test 106](#test-106): Remove selected is disabled while nothing is ticked
- [Test 107](#test-107): the savegame folder is found
- [Test 108](#test-108): the selected player stays selected
- [Test 109](#test-109): "Dismiss errors" removes the load errors
- [Test 110](#test-110): "Dismiss errors" removes the skipped warning
- [Test 111](#test-111): a load error is a message to dismiss
- [Test 112](#test-112): the selected player cleared on opening
- [Test 113](#test-113): the selected player cleared by Clear
- [Test 114](#test-114): the selected player cleared as a fetch starts
- [Test 115](#test-115): a saved "Downloads" is "Local"
- [Test 116](#test-116): Local saves in the savegame folder
- [Test 117](#test-117): Custom saves in its folder
- [Test 118](#test-118): Local by default
- [Test 119](#test-119): Local with no savegame folder says so
- [Test 120](#test-120): the match list asked for is that of ranked 1v1 Random Map
- [Test 121](#test-121): as many matches as the number to fetch
- [Test 122](#test-122): matches of other leaderboards are left out
- [Test 123](#test-123): matches with no recorded winner are fetched
- [Test 124](#test-124): another player's recording when the player's is missing
- [Test 125](#test-125): a match with no recording is named
- [Test 126](#test-126): fetching shows its progress
- [Test 127](#test-127): an unreadable match list says why
- [Test 128](#test-128): an empty match list says so
- [Test 129](#test-129): each recording fetched is saved in downloads
- [Test 130](#test-130): the number to fetch is 50 at first
- [Test 131](#test-131): the number to fetch is at least 1
- [Test 132](#test-132): the number to fetch is at most 100
- [Test 133](#test-133): a number typed below 1 is 1
- [Test 134](#test-134): a number typed above 100 is 100
- [Test 135](#test-135): "+" raises the number by 1
- [Test 136](#test-136): "-" lowers the number by 1
- [Test 137](#test-137): the number to fetch is kept as saved
- [Test 138](#test-138): too many requests stops the fetch
- [Test 139](#test-139): too many requests says so
- [Test 140](#test-140): recordings before a 429 are kept
- [Test 141](#test-141): a 429 names the matches not fetched
- [Test 142](#test-142): a fetch selects the profile ID's player
- [Test 143](#test-143): a fetched player's name is ageofempires.com's
- [Test 144](#test-144): no name on ageofempires.com is "N/A"
- [Test 145](#test-145): HTTP status 429 is too many requests
- [Test 146](#test-146): a failed fetch selects its player
- [Test 147](#test-147): a fetch says it reads the match list
- [Test 148](#test-148): waiting and retrying is on by default
- [Test 149](#test-149): a recording is asked for again after a 429
- [Test 150](#test-150): the match list is asked for again after a 429
- [Test 151](#test-151): the wait of a Retry-After of seconds
- [Test 152](#test-152): the wait until a Retry-After date
- [Test 153](#test-153): 60 seconds without Retry-After
- [Test 154](#test-154): the wait shows the seconds left
- [Test 155](#test-155): a cancelled wait keeps the recordings fetched
- [Test 156](#test-156): a 429 again after the wait stops the fetch
- [Test 157](#test-157): unticked, a 429 is not waited out
- [Test 158](#test-158): a Retry-After date in the message
- [Test 159](#test-159): the end of a Retry-After of seconds in the message
- [Test 160](#test-160): the streak is as long as ageofempires.com says
- [Test 161](#test-161): every match of the streak is fetched
- [Test 162](#test-162): no win streak is told
- [Test 163](#test-163): a streak is held beyond the limit
- [Test 164](#test-164): a loss within the streak is named
- [Test 165](#test-165): a loss within the streak asks for a check
- [Test 166](#test-166): a loss within the streak does not stop it
- [Test 167](#test-167): the win streak read is kept
- [Test 168](#test-168): a win streak fetch says it reads the streak
- [Test 169](#test-169): a report takes only the player's recordings
- [Test 170](#test-170): Elo deflation takes ranked matches only
- [Test 171](#test-171): Elo deflation takes matches under 10 minutes
- [Test 172](#test-172): Elo deflation takes the player's losses only
- [Test 173](#test-173): Disconnect abuse takes matches that are disconnects
- [Test 174](#test-174): no violating match says so
- [Test 175](#test-175): the folder is named after name and profile ID
- [Test 176](#test-176): a player with no name gives the profile ID
- [Test 177](#test-177): forbidden characters become "_"
- [Test 178](#test-178): the folder holds report.txt
- [Test 179](#test-179): report.txt starts with the subject
- [Test 180](#test-180): the body names the reported player
- [Test 181](#test-181): the body has a line for each match
- [Test 182](#test-182): each match's line is its date played
- [Test 183](#test-183): the matches are listed oldest first
- [Test 184](#test-184): replay_files.zip holds each recording
- [Test 185](#test-185): a report made again replaces the files
- [Test 186](#test-186): a Steam ID not known is left out
- [Test 187](#test-187): a name not known is left out
- [Test 188](#test-188): disconnect abuse tells of the win streak
- [Test 189](#test-189): no win streak known tells of none
- [Test 190](#test-190): disconnect abuse ends with the code of conduct
- [Test 191](#test-191): the disconnects within the streak are told
- [Test 192](#test-192): with no win streak, the disconnects are told
- [Test 193](#test-193): only disconnects within the streak are taken
- [Test 194](#test-194): a disconnect's line names match, date and file
- [Test 195](#test-195): a match ID not known is left out
- [Test 196](#test-196): the subject is the choice
- [Test 197](#test-197): the body starts with the player
- [Test 198](#test-198): the zip files hold each recording
- [Test 199](#test-199): no zip file passes 50 000 000 bytes
- [Test 200](#test-200): a zip file takes recordings while they fit
- [Test 201](#test-201): zip files filled oldest first
- [Test 202](#test-202): zip files no longer made are removed
- [Test 203](#test-203): more than 5 zip files are warned of
- [Test 204](#test-204): disconnect abuse names each zip file
- [Test 205](#test-205): the first progress line
- [Test 206](#test-206): the second progress line
- [Test 207](#test-207): the third progress line
- [Test 208](#test-208): the progress lines in order
- [Test 209](#test-209): finding the matches is done first
- [Test 210](#test-210): the zip step is done once the zip is written
- [Test 211](#test-211): the draft step is done once the body is made
- [Test 212](#test-212): fewer than 5 matches are not enough data
- [Test 213](#test-213): fewer than 5 matches make no report
- [Test 214](#test-214): disconnect abuse takes ranked matches only
- [Test 215](#test-215): custom takes the ticked recordings
- [Test 216](#test-216): custom names the zip files
- [Test 217](#test-217): custom lists each match
- [Test 218](#test-218): custom needs no 5 matches
- [Test 219](#test-219): custom with nothing ticked says so
- [Test 220](#test-220): custom writes an empty subject
- [Test 221](#test-221): custom leaves the subject empty
- [Test 222](#test-222): the tooltip of elo deflation
- [Test 223](#test-223): the tooltip of disconnect abuse
- [Test 224](#test-224): the tooltip of custom
- [Test 225](#test-225): ranked 1v1 by default
- [Test 226](#test-226): the kind of matches is kept as saved
- [Test 227](#test-227): any asks for every leaderboard
- [Test 228](#test-228): any fetches every leaderboard
- [Test 229](#test-229): any with no matches says so
- [Test 230](#test-230): a profile ID of -1 does not stop a fetch (regression)
- [Test 231](#test-231): a cancelled fetch keeps what it fetched
- [Test 232](#test-232): a cancelled fetch asks for no more recordings
- [Test 233](#test-233): clear removes every recording
- [Test 234](#test-234): open shows where to open from
- [Test 235](#test-235): fetch by profile ID shows its window
- [Test 236](#test-236): "+" raises the number to fetch
- [Test 237](#test-237): "-" lowers the number to fetch
- [Test 238](#test-238): a heading click sorts the list
- [Test 239](#test-239): a second heading click reverses the sort
- [Test 240](#test-240): "Remove" removes its row
- [Test 241](#test-241): "Remove selected" removes the ticked
- [Test 242](#test-242): a selected row is shown in the detail pane
- [Test 243](#test-243): a file not loaded is named
- [Test 244](#test-244): "Dismiss errors" removes the messages
- [Test 245](#test-245): Ctrl+O shows where to open from
- [Test 246](#test-246): "Options" shows its window
- [Test 247](#test-247): a picked player is counted
- [Test 248](#test-248): the match fetch delay checkbox is in Options
- [Test 249](#test-249): the delay checkbox starts unticked
- [Test 250](#test-250): the delay checkbox stands after the retry checkbox
- [Test 251](#test-251): the ticked checkbox shows the slider at "1 second"
- [Test 252](#test-252): the unticked checkbox shows no slider
- [Test 253](#test-253): the slider stands after the delay checkbox
- [Test 254](#test-254): a recording is shown before the next match is asked for
- [Test 255](#test-255): "replace" removes those held when the first is shown
- [Test 256](#test-256): a fetch of no recording keeps those held
- [Test 257](#test-257): the player is selected with the first recording
- [Test 258](#test-258): an arriving recording stands where the sort puts it
- [Test 259](#test-259): a match with no recording is not named before the end
- [Test 260](#test-260): the match fetch delay is at least 1 second
- [Test 261](#test-261): the match fetch delay is at most 5 seconds
- [Test 262](#test-262): the match fetch delay starts at 1 second
- [Test 263](#test-263): the delay is waited between matches
- [Test 264](#test-264): a win streak fetch waits the delay too
- [Test 265](#test-265): no delay after a match with a retry wait
- [Test 266](#test-266): save version 64.3 gives its players
- [Test 267](#test-267): save version 37 gives its map size
- [Test 268](#test-268): save version 37 gives its AI difficulty
- [Test 269](#test-269): no date played is shown as "N/A"
- [Test 270](#test-270): save version 20.16 gives its map size
- [Test 271](#test-271): a real recording of save version 64.3 is read
- [Test 272](#test-272): "Has chats" is "Yes" with a chat message
- [Test 273](#test-273): "Has chats" is "No" without chat
- [Test 274](#test-274): a "Yes" has the icon of chat on
- [Test 275](#test-275): a "No" has the icon of chat off
- [Test 276](#test-276): exported recordings give "Has chats"
- [Test 277](#test-277): "Outcome" is a column with a selected player
- [Test 278](#test-278): "APM" is a column with a selected player
- [Test 279](#test-279): "Outcome" is no column without a selected player
- [Test 280](#test-280): "APM" is no column without a selected player
- [Test 281](#test-281): "Outcome" is "Victory" for a win
- [Test 282](#test-282): "Outcome" is "Defeat" for a loss
- [Test 283](#test-283): "Outcome" is "N/A" with no outcome
- [Test 284](#test-284): a "Victory" has the icon of the winner
- [Test 285](#test-285): a "Defeat" has the icon of the defeated
- [Test 286](#test-286): an "N/A" has the icon of not available
- [Test 287](#test-287): "APM" shows the selected player's APM
- [Test 288](#test-288): "APM" is empty without the selected player
- [Test 289](#test-289): "Game version" shows the build
- [Test 290](#test-290): the Options window has the tab "Downloads"
- [Test 291](#test-291): the Options window has the tab "Table"
- [Test 292](#test-292): "Downloads" is shown when the window opens
- [Test 293](#test-293): the settings stand in "Downloads" only
- [Test 294](#test-294): "Table" has a checkbox for each heading
- [Test 295](#test-295): an unticked column is not shown
- [Test 296](#test-296): "Game version" is hidden at first
- [Test 297](#test-297): sorting by "APM" orders by number
- [Test 298](#test-298): more than two teams of one are "Free for all"
- [Test 299](#test-299): teams not locked are "Open diplomacy"
- [Test 300](#test-300): "Open diplomacy" holds before "Free for all"
- [Test 301](#test-301): a "No" of "Drop/Disconnect" has its icon
- [Test 302](#test-302): a "Yes" of "Drop/Disconnect" has its icon
- [Test 303](#test-303): a "Ranked" has its icon
- [Test 304](#test-304): an "Unranked" has its icon
- [Test 305](#test-305): a map of the recording list has its picture
- [Test 306](#test-306): the map of the detail pane has its picture
- [Test 307](#test-307): a civilisation of the player table has its picture
- [Test 308](#test-308): a map without a picture is shown by name
- [Test 309](#test-309): a civilisation without a picture is shown by name
- [Test 310](#test-310): "Downloads" has the header of the rate limits
- [Test 311](#test-311): the retry checkbox stands under that header
- [Test 312](#test-312): the wait checkbox stands under that header
- [Test 313](#test-313): "Table" has the header "Columns"
- [Test 314](#test-314): the column checkboxes stand under "Columns"
- [Test 315](#test-315): the column checkboxes stand in two columns
- [Test 316](#test-316): "Table" has the header "Display"
- [Test 317](#test-317): the drop-down menu has its three choices
- [Test 318](#test-318): "Icons & labels" is the choice at first
- [Test 319](#test-319): "Icons & labels" shows icon and label
- [Test 320](#test-320): "Icons" shows the icon alone
- [Test 321](#test-321): "Labels" shows the label alone
- [Test 322](#test-322): a value without an icon keeps its label
- [Test 323](#test-323): "Civilisation" is a column with a player selected
- [Test 324](#test-324): "Civilisation" is no column without one
- [Test 325](#test-325): "Civilisation" stands directly after "APM"
- [Test 326](#test-326): "Civilisation" shows the selected player's
- [Test 327](#test-327): "Civilisation" is empty for a recording not played
- [Test 328](#test-328): a civilisation of the column has its picture
- [Test 329](#test-329): a dragged heading moves its column
- [Test 330](#test-330): a dragged border changes the width
- [Test 331](#test-331): the order of the columns is kept
- [Test 332](#test-332): the widths of the columns are kept
- [Test 333](#test-333): a cell's content stands at its left
- [Test 334](#test-334): the down arrow key selects the recording below
- [Test 335](#test-335): the up arrow key selects the recording above
- [Test 336](#test-336): the down arrow key keeps the last selected
- [Test 337](#test-337): the up arrow key keeps the first selected
- [Test 338](#test-338): the down arrow key selects the first when none is
- [Test 339](#test-339): the up arrow key selects the last when none is
- [Test 340](#test-340): a win rate is followed by wins and recordings counted
- [Test 341](#test-341): the recordings counted are those with a winner
- [Test 342](#test-342): sorting by "Outcome" puts "Victory" before "Defeat"
- [Test 343](#test-343): sorting by "Outcome" puts "Defeat" before "N/A"
- [Test 344](#test-344): the APM of the player table is "N/A" under ten seconds
- [Test 345](#test-345): the "APM" column is "N/A" under ten seconds
- [Test 346](#test-346): "Report player" has its normal icon
- [Test 347](#test-347): "Report player" has its hover icon
- [Test 348](#test-348): "Report player" has its active icon
- [Test 349](#test-349): a click with Shift ticks the recordings with that value
- [Test 350](#test-350): a click with Shift unticks every other recording
- [Test 351](#test-351): a click with Ctrl ticks the recordings without that value
- [Test 352](#test-352): a click with Ctrl unticks the recordings with that value
- [Test 353](#test-353): a click with Ctrl and Shift ticks the recordings with that value
- [Test 354](#test-354): a click with Ctrl and Shift leaves the others as they were
- [Test 355](#test-355): the search bar stands below the player card
- [Test 356](#test-356): the recording list shows only the recordings that match
- [Test 357](#test-357): an empty search bar shows every recording
- [Test 358](#test-358): a recording matches part of a player's name
- [Test 359](#test-359): a recording matches part of its map's name
- [Test 360](#test-360): a recording matches part of a civilisation
- [Test 361](#test-361): a recording matches part of a chat message
- [Test 362](#test-362): a recording matches part of its game version
- [Test 363](#test-363): a match takes no account of case
- [Test 364](#test-364): a recording matches part of its game type
- [Test 365](#test-365): a recording matches part of its team format
- [Test 366](#test-366): every word of a text must match
- [Test 367](#test-367): a hidden recording stays held
- [Test 368](#test-368): the footer bar shows the recordings shown and held
- [Test 369](#test-369): the averages panel takes only the recordings shown
- [Test 370](#test-370): a hidden selected recording is unselected
- [Test 371](#test-371): the arrow keys pass over hidden recordings
- [Test 372](#test-372): the empty search bar shows the hint "Search"
- [Test 373](#test-373): "Remove selected" removes a hidden ticked recording
- [Test 374](#test-374): "Export recordings" gives a hidden recording
- [Test 375](#test-375): "Export players" gives a hidden recording's players
- [Test 376](#test-376): a "Custom" report includes a hidden ticked recording
- [Test 377](#test-377): one recording held is "1/1 match"
- [Test 378](#test-378): the Options window has the tab "Global"
- [Test 379](#test-379): "Global" has the header "Time"
- [Test 380](#test-380): "Time" has "24 hours" and "12 hours"
- [Test 381](#test-381): "24 hours" is the choice at first
- [Test 382](#test-382): "24 hours" shows up to 23:59:59
- [Test 383](#test-383): "12 hours" shows AM or PM
- [Test 384](#test-384): "Time" has the menu "Time zone"
- [Test 385](#test-385): the first time zone is "UTC"
- [Test 386](#test-386): the second time zone is "Local"
- [Test 387](#test-387): then the whole hours in their order
- [Test 388](#test-388): a known name follows in brackets
- [Test 389](#test-389): "UTC" is the choice at first
- [Test 390](#test-390): a date played is shown in the time zone chosen
- [Test 391](#test-391): "Local" is the computer's time zone
- [Test 392](#test-392): "Time" has the menu "Date"
- [Test 393](#test-393): the first date form is "YYYY-MM-DD"
- [Test 394](#test-394): then the three other forms
- [Test 395](#test-395): "YYYY-MM-DD" is the choice at first
- [Test 396](#test-396): a date played is shown in the form chosen
- [Test 397](#test-397): "Global" has the header "UI"
- [Test 398](#test-398): "Brief" and "Verbose" stand after "Labels"
- [Test 399](#test-399): "Brief" is the choice at first
- [Test 400](#test-400): "Verbose" writes a game type out
- [Test 401](#test-401): "Verbose" writes "APM" out
- [Test 402](#test-402): "Verbose" joins a team format by " vs "
- [Test 403](#test-403): "Global" stands before "Downloads"
- [Test 404](#test-404): the time choices hold in the recording list
- [Test 405](#test-405): the time choices hold in the detail pane
- [Test 406](#test-406): a CSV file gives a date played in UTC
- [Test 407](#test-407): a report's text gives a date played in UTC
- [Test 408](#test-408): a date played is followed by its time zone's name
- [Test 409](#test-409): a time zone without a name is shown by its offset
- [Test 410](#test-410): the time zones have their known names
- [Test 411](#test-411): "UTC +0" is no choice
- [Test 412](#test-412): "Time" has the checkbox of daylight savings
- [Test 413](#test-413): daylight savings is ticked at first
- [Test 414](#test-414): a summer date is shown in summer time while ticked
- [Test 415](#test-415): a date is shown in standard time while unticked
- [Test 416](#test-416): "Verbose" writes "N/A" as "Not available"
- [Test 417](#test-417): the labels do not change a CSV file
- [Test 418](#test-418): Europe's summer time runs between its last Sundays
- [Test 419](#test-419): North America's summer time runs between its Sundays
- [Test 420](#test-420): the summer time of AEST runs over the new year
- [Test 421](#test-421): the summer time of NZST runs over the new year
- [Test 422](#test-422): no other choice has summer time
- [Test 423](#test-423): a summer date is followed by the summer name
- [Test 424](#test-424): "Local" follows the computer's summer time while ticked
- [Test 425](#test-425): "Local" is the computer's standard time while unticked
- [Test 426](#test-426): "Local" is followed by the name of its offset
- [Test 427](#test-427): daylight savings is disabled without summer time
- [Test 428](#test-428): "Time" has the checkbox "Show seconds"
- [Test 429](#test-429): "Show seconds" is ticked at first
- [Test 430](#test-430): a time of day is shown without seconds while unticked
- [Test 431](#test-431): "Show seconds" does not change a game length
- [Test 432](#test-432): no time choice changes a game length
- [Test 433](#test-433): no time choice changes a chat message's time
- [Test 434](#test-434): the search bar keeps the keyboard when the detail pane goes
- [Test 435](#test-435): a player who typed "i r winner" won
- [Test 436](#test-436): the opponent of a player who typed "i r winner" lost
- [Test 437](#test-437): a player who typed "black death" won
- [Test 438](#test-438): the opponent of a player who typed "black death" lost
- [Test 439](#test-439): a cheat code decides no outcome in a match without cheats
- [Test 440](#test-440): the menu of a recording has "Export raw text"
- [Test 441](#test-441): "Export raw text" stands last in the menu
- [Test 442](#test-442): the "File" menu has no "Export raw text"
- [Test 443](#test-443): the raw text exported is that of the row
- [Test 444](#test-444): the raw text is named as the recording with the ending ".txt"
- [Test 445](#test-445): the raw text starts with the part "Header"
- [Test 446](#test-446): the part "Header" gives each row of the match data
- [Test 447](#test-447): the part "Header" gives each player on a line
- [Test 448](#test-448): the part "Header" says that the rest is left out
- [Test 449](#test-449): the part "Body" follows the part "Header"
- [Test 450](#test-450): "Body" gives each action, chat and postgame block on a line
- [Test 451](#test-451): a line starts with the game time of its operation
- [Test 452](#test-452): a line names the kind of its operation
- [Test 453](#test-453): the line of an action names its player
- [Test 454](#test-454): the line of an action names a known kind
- [Test 455](#test-455): the line of an action gives the number of an unknown kind
- [Test 456](#test-456): the line of an action gives its bytes
- [Test 457](#test-457): the line of a cheat code gives its text
- [Test 458](#test-458): "Body" gives no line for a sync
- [Test 459](#test-459): the line of a chat gives its text
- [Test 460](#test-460): "Body" gives no line for a view lock
- [Test 461](#test-461): the line of the postgame block gives its bytes
- [Test 462](#test-462): the button "Filter" stands directly right of the search bar
- [Test 463](#test-463): the button "Filter" opens a window titled "Filter"
- [Test 464](#test-464): the "Filter" window has the header "Game length"
- [Test 465](#test-465): the left knob sets the minimum game length
- [Test 466](#test-466): the right knob sets the maximum game length
- [Test 467](#test-467): the left end of the slider is no game length
- [Test 468](#test-468): the right end of the slider is 100 hours
- [Test 469](#test-469): the minimum game length is shown left of the slider
- [Test 470](#test-470): the maximum game length is shown right of the slider
- [Test 471](#test-471): a game length typed left of the slider becomes the minimum
- [Test 472](#test-472): a game length typed right of the slider becomes the maximum
- [Test 473](#test-473): a game length is shown as hours, minutes and seconds
- [Test 474](#test-474): the minimum game length is none at the start
- [Test 475](#test-475): the maximum game length is 100 hours at the start
- [Test 476](#test-476): a recording shorter than the minimum is not shown
- [Test 477](#test-477): a recording longer than the maximum is not shown
- [Test 478](#test-478): a recording that the filter hides stays held
- [Test 479](#test-479): a result of ageofempires.com is the player's outcome
- [Test 480](#test-480): resignations decide when ageofempires.com gives no result
- [Test 481](#test-481): the match of a recording fetched is the match fetched
- [Test 482](#test-482): the result asked for a file named as a replay is that of its number
- [Test 483](#test-483): "Winner" shows the winner of a site result
- [Test 484](#test-484): the recording's winner comes before a site result
- [Test 485](#test-485): HTTP 204 is told apart as no content
- [Test 486](#test-486): Drop/Disconnect is "Yes" for no content
- [Test 487](#test-487): Drop/Disconnect is "No" for a result
- [Test 488](#test-488): Drop/Disconnect is "N/A" for null
- [Test 489](#test-489): Drop/Disconnect is "N/A" with no answer
- [Test 490](#test-490): right-clicking a row shows a menu
- [Test 491](#test-491): the menu has "View match in ageofempires.com"
- [Test 492](#test-492): the menu has "View match in aoe2insights.com"
- [Test 493](#test-493): the menu has "View match in aoe2companion.com"
- [Test 494](#test-494): the items of the menu stand in their order
- [Test 495](#test-495): "Open containing folder" selects the file
- [Test 496](#test-496): the page of a match on ageofempires.com
- [Test 497](#test-497): the page of a match on aoe2insights.com
- [Test 498](#test-498): the page of a match on aoe2companion.com
- [Test 499](#test-499): no page without a match ID
- [Test 500](#test-500): the report window offers its four choices
- [Test 501](#test-501): the chat log marks the selected player's messages
- [Test 502](#test-502): the chat log has one group a match
- [Test 503](#test-503): a group is headed by its date played
- [Test 504](#test-504): the groups are oldest first
- [Test 505](#test-505): a chat message shows time, sender, audience, text
- [Test 506](#test-506): the other players' messages stand in their places
- [Test 507](#test-507): a match without the player's messages is left out
- [Test 508](#test-508): Chat messages takes matches with a ticked message
- [Test 509](#test-509): Chat messages with nothing ticked says so
- [Test 510](#test-510): Chat messages tells how many are quoted
- [Test 511](#test-511): Chat messages lists each match
- [Test 512](#test-512): a ticked message is quoted under its match
- [Test 513](#test-513): a quote names the player it was sent to
- [Test 514](#test-514): Chat messages is made from fewer than 5 matches
- [Test 515](#test-515): Chat messages has its tooltip
- [Test 516](#test-516): Chat messages writes its subject in report.txt
- [Test 517](#test-517): Chat messages has its subject
- [Test 518](#test-518): clicking a chat message of the player ticks it
- [Test 519](#test-519): Chat messages for a player without chat says so
- [Test 520](#test-520): a team that lost one player still wins
- [Test 521](#test-521): "Match ID" shows the number of the file name
- [Test 522](#test-522): "Match ID" is N/A without such a number
- [Test 523](#test-523): "Match ID" is hidden at first
- [Test 524](#test-524): "Open" has no "Previous downloads"
- [Test 525](#test-525): the save folder offers no "Downloads"
- [Test 526](#test-526): the save folder offers "Local" and "Custom"
- [Test 527](#test-527): a recording opened replaces its duplicate
- [Test 528](#test-528): a duplicate is loaded while allowed
- [Test 529](#test-529): one of two duplicates dropped together is loaded
- [Test 530](#test-530): a duplicate replaced gives no message
- [Test 531](#test-531): a recording fetched replaces its duplicate
- [Test 532](#test-532): the "Table" tab has "Allow duplicate matches in the table"
- [Test 533](#test-533): duplicates are not allowed at first
- [Test 534](#test-534): another date played is no duplicate
- [Test 535](#test-535): other players are no duplicate
- [Test 536](#test-536): "Skip compression when possible" is unticked at first
- [Test 537](#test-537): "Skip compression when possible" is kept
- [Test 538](#test-538): 5 matches without compression are 5 files
- [Test 539](#test-539): a recording as a file keeps its name
- [Test 540](#test-540): 5 matches without compression have no zip file
- [Test 541](#test-541): more than 5 matches are zipped all the same
- [Test 542](#test-542): no zip file: the replay files are attachments
- [Test 543](#test-543): no zip file: the progress line names files
- [Test 544](#test-544): 5 matches without compression are told as loose
- [Test 545](#test-545): recordings of an earlier report are removed
- [Test 546](#test-546): a recording over 50 MB gets a zip file of its own
- [Test 547](#test-547): a zip file over 50 MB gives a warning
- [Test 548](#test-548): a recording opened is shown before the answer
- [Test 549](#test-549): "Drop/Disconnect" shows a spinner meanwhile
- [Test 550](#test-550): "Drop/Disconnect" shows the answer when it comes
- [Test 551](#test-551): no spinner for a recording that names no match
- [Test 552](#test-552): a spinner of "Drop/Disconnect" sorts as N/A
- [Test 553](#test-553): a report takes a spinner of "Drop/Disconnect" as N/A
- [Test 554](#test-554): an export writes N/A for a spinner of "Drop/Disconnect"
- [Test 555](#test-555): a recording fetched is shown before the answer
- [Test 556](#test-556): "Winner" shows a spinner meanwhile
- [Test 557](#test-557): "Outcome" shows a spinner meanwhile
- [Test 558](#test-558): "Winner" is N/A when the site has no result
- [Test 559](#test-559): a spinner of "Winner" sorts as N/A
- [Test 560](#test-560): a report takes a spinner of "Winner" as no winner
- [Test 561](#test-561): an export writes N/A for a spinner of "Winner"
- [Test 562](#test-562): "Check for drops" asks about each match
- [Test 563](#test-563): the window has "Check for drops"
- [Test 564](#test-564): the recordings played last are picked
- [Test 565](#test-565): the savegame folder is loaded at startup
- [Test 566](#test-566): "Global" has "Open local recs on app startup"
- [Test 567](#test-567): "Global" has the header "Startup"
- [Test 568](#test-568): "Startup" stands above the other headers
- [Test 569](#test-569): the checkbox stands under "Startup"
- [Test 570](#test-570): "Open local recs on app startup" is ticked at first
- [Test 571](#test-571): nothing is loaded at startup while unticked
- [Test 572](#test-572): nothing is loaded with no savegame folder
- [Test 573](#test-573): no message with no savegame folder
- [Test 574](#test-574): no request for a recording loaded at startup
- [Test 575](#test-575): the first start asks which account
- [Test 576](#test-576): the question names accounts by player name
- [Test 577](#test-577): the name is asked for by Steam ID
- [Test 578](#test-578): the chosen account's savegame folder is used
- [Test 579](#test-579): the account chosen is kept
- [Test 580](#test-580): the fifth colour is named Cyan
- [Test 581](#test-581): every player colour has its picture
- [Test 582](#test-582): the chat shows an advance as an event
- [Test 583](#test-583): the chat shows a resignation as an event
- [Test 584](#test-584): events and chat messages stand in the order of their times
- [Test 585](#test-585): an advance in another language is written in English
- [Test 586](#test-586): a second advance is to the age after the first
- [Test 587](#test-587): the first advance is to the age after the starting age
- [Test 588](#test-588): "Has chats" is "No" with events and no chat message
- [Test 589](#test-589): the chat messages of the report window hold no events
- [Test 590](#test-590): the text of an event is in its player's colour
- [Test 591](#test-591): the time of an event is in the colour of other text
- [Test 592](#test-592): the sender of a chat message is in the sender's colour
- [Test 593](#test-593): the player a message was sent to is in that player's colour
- [Test 594](#test-594): a player colour is the colour the file gives
- [Test 595](#test-595): the detail pane draws an event in its chat

Maintainability tests:

- [Test 596](#test-596): no function is longer than 60 lines
- [Test 597](#test-597): the code has no comments

## Test 1

### File residence:
`tests/averaging.rs`, lines 23-26

### Purpose:
Verify that the averages panel is shown only while two or more recordings are held (Req. 77).

### Assertion expectation:
With one recording held there are no averages to show.

## Test 2

### File residence:
`tests/averaging.rs`, lines 28-32

### Purpose:
Verify that the averages panel shows the mean length of the games held (Req. 78).

### Assertion expectation:
Games of 60 s and 120 s give a mean length of 90 s.

## Test 3

### File residence:
`tests/averaging.rs`, lines 34-40

### Purpose:
Verify that players are recognised across recordings by their profile ID, not their name (Req. 79).

### Assertion expectation:
A player renamed between two recordings is still one chosen player: 2 chosen players, not 1.

## Test 4

### File residence:
`tests/averaging.rs`, lines 42-47

### Purpose:
Verify that AI players are left out of every average (Req. 80).

### Assertion expectation:
With an AI player in both recordings, only `Alice` is chosen.

## Test 5

### File residence:
`tests/averaging.rs`, lines 49-53

### Purpose:
Verify that every player who occurs in every recording held is a chosen player (Req. 81).

### Assertion expectation:
Alice, in both recordings, is chosen; Bob and Carol, in one each, are not.

## Test 6

### File residence:
`tests/averaging.rs`, lines 55-59

### Purpose:
Verify that the averages panel shows each chosen player's mean APM (Req. 82).

### Assertion expectation:
APMs of 1 and 3 give a mean APM of 2.0.

## Test 7

### File residence:
`tests/averaging.rs`, lines 61-65

### Purpose:
Verify that pooled APM is not shown when there is a chosen player (Req. 83).

### Assertion expectation:
With two chosen players, `pooled_apm` is `None`.

## Test 8

### File residence:
`tests/averaging.rs`, lines 67-72

### Purpose:
Verify that pooled APM is shown when there is no chosen player (Req. 84).

### Assertion expectation:
Four players with APMs 1, 2, 1 and 0 and no player in both recordings give a pooled APM of 1.0.

## Test 9

### File residence:
`tests/averaging.rs`, lines 74-80

### Purpose:
Verify that the user can pick a player who occurs in more than one recording held (Req. 85).

### Assertion expectation:
Of three recordings, Alice and Carol (2 recordings each) can be picked; Bob and Dan (1 each) cannot.

## Test 10

### File residence:
`tests/averaging.rs`, lines 82-87

### Purpose:
Verify that a player the user picks is a chosen player (Req. 86).

### Assertion expectation:
Bob, in 2 of 3 recordings and picked by profile ID 1002, is chosen.

## Test 11

### File residence:
`tests/averaging.rs`, lines 89-93

### Purpose:
Verify that the averages panel shows each chosen player's win rate (Req. 87).

### Assertion expectation:
One win and one loss give a win rate of 0.5.

## Test 12

### File residence:
`tests/averaging.rs`, lines 95-99

### Purpose:
Verify that a win rate leaves out the recordings that have no recorded winner (Req. 88).

### Assertion expectation:
One win and one game without a recorded winner give a win rate of 1.0.

## Test 13

### File residence:
`tests/exporting.rs`, lines 16-19

### Purpose:
Verify that "Export recordings" writes one row for each recording held (Req. 89).

### Assertion expectation:
Two recordings give 3 lines: the headings and 2 rows.

## Test 14

### File residence:
`tests/exporting.rs`, lines 21-24

### Purpose:
Verify that "Export players" writes one row for each player in each recording held (Req. 90).

### Assertion expectation:
Two recordings of 2 players each give 5 lines: the headings and 4 rows.

## Test 15

### File residence:
`tests/exporting.rs`, lines 26-30

### Purpose:
Verify that an exported CSV file separates values with commas (Req. 92).

### Assertion expectation:
The row is `"a,b",N/A,1970-01-01 00:00:00 UTC,185872,Arabia,00:00:01,1v1,RM,Unranked,N/A,No`, the name quoted.

## Test 16

### File residence:
`tests/exporting.rs`, lines 32-35

### Purpose:
Verify that an exported CSV file is UTF-8 with a byte order mark (Req. 93).

### Assertion expectation:
The text starts with U+FEFF.

## Test 17

### File residence:
`tests/help/help_menu.rs`, lines 6-13

### Purpose:
Verify that "Support" shows its text (Req. 280).

### Assertion expectation:
`SUPPORT.text()` is the text of Requirement 280, word for word.

## Test 18

### File residence:
`tests/help/help_menu.rs`, lines 15-18

### Purpose:
Verify that "nordenbrink.fi/contact" links its page (Req. 281).

### Assertion expectation:
`SUPPORT`'s link is `nordenbrink.fi/contact`, to `https://nordenbrink.fi/contact`.

## Test 19

### File residence:
`tests/help/help_menu.rs`, lines 20-23

### Purpose:
Verify that "Donate" opens the Ko-fi page (Req. 284).

### Assertion expectation:
`DONATE` is `https://ko-fi.com/hjoerleif`.

## Test 20

### File residence:
`tests/help/help_menu.rs`, lines 25-28

### Purpose:
Verify that "About" starts with the name and version (Req. 285).

### Assertion expectation:
The first line of `about()` starts with `AoE2 Rec Parser, version `; Test 24 checks the version itself.

## Test 21

### File residence:
`tests/help/help_menu.rs`, lines 30-33

### Purpose:
Verify that "About" names its creator (Req. 286).

### Assertion expectation:
The second line of `about()` is `Created by Carl Nordenbrink, alias "Hjörleif".`.

## Test 22

### File residence:
`tests/help/help_menu.rs`, lines 35-43

### Purpose:
Verify that "About" shows the Game Content Usage Rules line third (Req. 287, 288).

### Assertion expectation:
The third line of `about()` is the line of Requirement 287, word for word.

## Test 23

### File residence:
`tests/help/help_menu.rs`, lines 45-49

### Purpose:
Verify that "Game Content Usage Rules" links its page (Req. 289).

### Assertion expectation:
`USAGE_RULES`'s link is `Game Content Usage Rules`, to `https://www.xbox.com/en-US/developers/rules`.

## Test 24

### File residence:
`tests/help/help_menu.rs`, lines 51-54

### Purpose:
Verify that "About" shows the version of `Cargo.toml` (Req. 290).

### Assertion expectation:
The first line of `about()` ends with `version` and the package version Cargo builds with.

## Test 25

### File residence:
`tests/help/help_menu.rs`, lines 56-60

### Purpose:
Verify that "About" says where its source is, fourth (Req. 298, 301).

### Assertion expectation:
The fourth line of `about()` is the line of Requirement 298, word for word.

## Test 26

### File residence:
`tests/help/help_menu.rs`, lines 62-66

### Purpose:
Verify that the source's address is a link to itself (Req. 299).

### Assertion expectation:
`SOURCE`'s link and address are both `https://github.com/cnordenb/aoe2-rec-parser`.

## Test 27

### File residence:
`tests/help/help_menu.rs`, lines 68-72

### Purpose:
Verify that "About" ends with its thanks (Req. 300, 301).

### Assertion expectation:
The fifth line of `about()` is the line of Requirement 300, word for word.

## Test 28

### File residence:
`tests/help/help_menu.rs`, lines 74-77

### Purpose:
Verify that "aoc-mgz" links its repository (Req. 302).

### Assertion expectation:
The first link of `THANKS` is `aoc-mgz`, to `https://github.com/happyleavesaoc/aoc-mgz`.

## Test 29

### File residence:
`tests/help/help_menu.rs`, lines 116-121

### Purpose:
Prevent text drawn over other text in a Help window (regression).

### Assertion expectation:
Drawn headless at 1280 by 720, no two rows of text of "Support" or "About" overlap.

## Test 30

### File residence:
`tests/match_details.rs`, lines 15-18

### Purpose:
Verify that the detail pane shows the map (Req. 41).

### Assertion expectation:
Map id 29 gives `Arena`.

## Test 31

### File residence:
`tests/match_details.rs`, lines 20-23

### Purpose:
Verify that the game type is shown by its short name, such as RM, DM or EW (Req. 42).

### Assertion expectation:
Game type 13 gives `EW`.

## Test 32

### File residence:
`tests/match_details.rs`, lines 25-29

### Purpose:
Verify that the team format joins the team sizes with "v", counting AI players (Req. 43, 44).

### Assertion expectation:
Alice and an AI against Bob give `2v1`.

## Test 33

### File residence:
`tests/match_details.rs`, lines 31-35

### Purpose:
Verify that players without a team are each counted as a team of their own in the team format (Req. 44).

### Assertion expectation:
Two players without a team give `1v1`.

## Test 34

### File residence:
`tests/match_details.rs`, lines 37-40

### Purpose:
Verify that whether the game was ranked is read from the recording (Req. 45).

### Assertion expectation:
A recording with the ranked flag set gives `ranked` true.

## Test 35

### File residence:
`tests/match_details.rs`, lines 42-45

### Purpose:
Verify that an unranked game shows its victory condition (Req. 46).

### Assertion expectation:
Victory condition 1 is shown as `Conquest`.

## Test 36

### File residence:
`tests/match_details.rs`, lines 47-50

### Purpose:
Verify that an unranked game shows its starting age (Req. 47).

### Assertion expectation:
Starting age 4 is shown as `Castle`.

## Test 37

### File residence:
`tests/match_details.rs`, lines 52-55

### Purpose:
Verify that an unranked game shows its starting resources (Req. 48).

### Assertion expectation:
Starting resources 3 are shown as `High`.

## Test 38

### File residence:
`tests/match_details.rs`, lines 57-60

### Purpose:
Verify that an unranked game shows its population limit (Req. 49).

### Assertion expectation:
A population limit of 150 is shown as `150`.

## Test 39

### File residence:
`tests/match_details.rs`, lines 62-65

### Purpose:
Verify that an unranked game shows its game speed as a number (Req. 50).

### Assertion expectation:
A speed of 1.69 is shown as `1.7x`.

## Test 40

### File residence:
`tests/match_details.rs`, lines 67-70

### Purpose:
Verify that an unranked game shows its map size (Req. 51).

### Assertion expectation:
A map of 144 tiles a side is shown as `Small`.

## Test 41

### File residence:
`tests/match_details.rs`, lines 72-75

### Purpose:
Verify that an unranked game shows its reveal map setting (Req. 52).

### Assertion expectation:
Reveal map 1 is shown as `Explored`.

## Test 42

### File residence:
`tests/match_details.rs`, lines 77-80

### Purpose:
Verify that an unranked game shows its AI difficulty (Req. 53).

### Assertion expectation:
Difficulty 1 is shown as `Hard`.

## Test 43

### File residence:
`tests/match_details.rs`, lines 82-85

### Purpose:
Verify that an unranked game shows whether teams were locked (Req. 54).

### Assertion expectation:
Unlocked teams are shown as `No`.

## Test 44

### File residence:
`tests/match_details.rs`, lines 87-90

### Purpose:
Verify that an unranked game shows whether speed was locked (Req. 55).

### Assertion expectation:
Locked speed is shown as `Yes`.

## Test 45

### File residence:
`tests/match_details.rs`, lines 92-95

### Purpose:
Verify that an unranked game shows its treaty length (Req. 56).

### Assertion expectation:
A treaty of 20 minutes is shown as `20 min`.

## Test 46

### File residence:
`tests/match_details.rs`, lines 97-100

### Purpose:
Verify that an unranked game shows whether cheats were allowed (Req. 57).

### Assertion expectation:
Allowed cheats are shown as `Yes`.

## Test 47

### File residence:
`tests/match_details.rs`, lines 102-105

### Purpose:
Verify that an unranked game shows whether the full tech tree was on (Req. 58).

### Assertion expectation:
The full tech tree on is shown as `Yes`.

## Test 48

### File residence:
`tests/match_details.rs`, lines 107-110

### Purpose:
Verify that a ranked game shows none of the settings of Requirements 46 to 58 (Req. 59).

### Assertion expectation:
A ranked game gives no setting rows.

## Test 49

### File residence:
`tests/match_details.rs`, lines 112-115

### Purpose:
Verify that a value that cannot be determined from a recording is shown as "N/A" (Req. 76).

### Assertion expectation:
An unknown map id is shown as `N/A`.

## Test 50

### File residence:
`tests/players_and_chat.rs`, lines 19-24

### Purpose:
Verify that the players are grouped by team (Req. 60).

### Assertion expectation:
Alice and an AI on one team and Bob on another give `[[Alice, AI], [Bob]]`.

## Test 51

### File residence:
`tests/players_and_chat.rs`, lines 26-29

### Purpose:
Verify that a player colour is the one colour `player_colours.csv` gives for it (Req. 61).

### Assertion expectation:
Colour 0, blue, gives the RGB value `[0x3E, 0x58, 0xF6]`.

## Test 52

### File residence:
`tests/players_and_chat.rs`, lines 31-34

### Purpose:
Verify that a player's colour is shown by name (Req. 62).

### Assertion expectation:
Colour 1 is named `Red`.

## Test 53

### File residence:
`tests/players_and_chat.rs`, lines 51-54

### Purpose:
Verify that each player's name is read from the recording (Req. 63).

### Assertion expectation:
The second player is `Bob`.

## Test 54

### File residence:
`tests/players_and_chat.rs`, lines 56-61

### Purpose:
Verify that each player's civilization is shown by name (Req. 64).

### Assertion expectation:
Civilization 39 is `Bohemians`.

## Test 55

### File residence:
`tests/players_and_chat.rs`, lines 63-66

### Purpose:
Verify that each player's rating is read from the postgame block (Req. 65).

### Assertion expectation:
A leaderboard entry of 1500 for player 2 gives player 2 the rating 1500.

## Test 56

### File residence:
`tests/players_and_chat.rs`, lines 68-71

### Purpose:
Verify that each player's profile ID is read from the recording (Req. 66).

### Assertion expectation:
The second player has the profile ID 1002.

## Test 57

### File residence:
`tests/players_and_chat.rs`, lines 73-77

### Purpose:
Verify that a player's APM is the player's commands per real-time minute of the game (Req. 67, 68).

### Assertion expectation:
3 commands in 120 s of in-game time at speed 2.0, one real minute, give an APM of 3.0.

## Test 58

### File residence:
`tests/players_and_chat.rs`, lines 79-82

### Purpose:
Verify that each player's outcome is read: the team that did not resign won (Req. 69).

### Assertion expectation:
When player 2 resigns, player 1 has the outcome `Won`.

## Test 59

### File residence:
`tests/players_and_chat.rs`, lines 84-87

### Purpose:
Verify that the chat messages players sent during the game are shown (Req. 70).

### Assertion expectation:
A message "gg" gives one chat message with the text `gg`.

## Test 60

### File residence:
`tests/players_and_chat.rs`, lines 89-92

### Purpose:
Verify that each chat message shows the in-game time it was sent, as hh:mm:ss (Req. 71).

### Assertion expectation:
A message after 61 s is shown at `00:01:01`.

## Test 61

### File residence:
`tests/players_and_chat.rs`, lines 94-97

### Purpose:
Verify that each chat message shows its sender (Req. 72).

### Assertion expectation:
A message from player 2 has the sender `Bob`.

## Test 62

### File residence:
`tests/players_and_chat.rs`, lines 99-103

### Purpose:
Verify that a chat message sent to all is shown as sent to all (Req. 73).

### Assertion expectation:
A message on channel 1 in a three-player game has the audience `All`.

## Test 63

### File residence:
`tests/players_and_chat.rs`, lines 105-109

### Purpose:
Verify that a chat message sent to the team is shown as sent to the team (Req. 73).

### Assertion expectation:
A message on channel 0 in a three-player game has the audience `Team`.

## Test 64

### File residence:
`tests/players_and_chat.rs`, lines 111-115

### Purpose:
Verify that a chat message sent to one player is shown as sent to that player (Req. 73).

### Assertion expectation:
A message whose destination map reaches only Bob has the audience `Player("Bob")`.

## Test 65

### File residence:
`tests/players_and_chat.rs`, lines 117-120

### Purpose:
Verify that a taunt is shown as its text in brackets after its number (Req. 74).

### Assertion expectation:
Taunt 14 is shown as `14 (Start the game)`.

## Test 66

### File residence:
`tests/players_and_chat.rs`, lines 122-125

### Purpose:
Verify that chat sent before the game started is not shown (Req. 75).

### Assertion expectation:
A message at in-game time 0 gives no chat messages.

## Test 67

### File residence:
`tests/players_and_chat.rs`, lines 127-130

### Purpose:
Verify that only chat that players sent is shown, not notices the game wrote (Req. 70).

### Assertion expectation:
An age-up notice holding `<player_id,` gives no chat messages.

## Test 68

### File residence:
`tests/players_and_chat.rs`, lines 137-141

### Purpose:
Verify that the selected player's name is shown, in the player card too (Req. 125, 153).

### Assertion expectation:
The first line of the player's card is `Name` and the player's name, `Alice`.

## Test 69

### File residence:
`tests/players_and_chat.rs`, lines 143-146

### Purpose:
Verify that the selected player's profile ID is shown, in the player card too (Req. 126, 154).

### Assertion expectation:
The second line of the player's card is `Profile ID` and `1001`.

## Test 70

### File residence:
`tests/players_and_chat.rs`, lines 148-152

### Purpose:
Verify that the selected player's Steam ID is shown, as aoe2companion gives it, in the player card too (Req. 127, 155).

### Assertion expectation:
With a profile whose `steamId` is 76561198016676609, the card's third line is `Steam ID` and that number.

## Test 71

### File residence:
`tests/players_and_chat.rs`, lines 154-158

### Purpose:
Verify that a Steam ID that cannot be found is shown as "N/A" (Req. 128).

### Assertion expectation:
With the profile's request answered 404, the card's third line is `Steam ID` and `N/A`.

## Test 72

### File residence:
`tests/players_and_chat.rs`, lines 160-163

### Purpose:
Verify that the player card shows "No player selected" when there is no selected player (Req. 156).

### Assertion expectation:
The card's only row reads `No player selected`.

## Test 73

### File residence:
`tests/players_and_chat.rs`, lines 176-181

### Purpose:
Verify that the detail pane shows "Winner" after "Ranked" (Req. 161).

### Assertion expectation:
The row after `Ranked` is `Winner`.

## Test 74

### File residence:
`tests/players_and_chat.rs`, lines 183-186

### Purpose:
Verify that a recorded winner of one player is shown by the player's name (Req. 162).

### Assertion expectation:
With Bob resigned, "Winner" is `Alice`.

## Test 75

### File residence:
`tests/players_and_chat.rs`, lines 188-191

### Purpose:
Verify that a recorded winner of more than one player is shown as "Team n" (Req. 163).

### Assertion expectation:
In a 2v2 with player 3 resigned, "Winner" is `Team 1`.

## Test 76

### File residence:
`tests/players_and_chat.rs`, lines 193-196

### Purpose:
Verify that "Winner" shows "N/A" for a recording with no recorded winner (Req. 164).

### Assertion expectation:
With no resignation, "Winner" is `N/A`.

## Test 77

### File residence:
`tests/real_sample.rs`, lines 10-14

### Purpose:
Verify that a real recording's date played and length are read, against `temp/sample.aoe2record` (Req. 37, 39).

### Assertion expectation:
Shown together, they are `2026-10-17 17:09:15 UTC 00:27:36`. Ignored unless run with `cargo test -- --ignored`.

## Test 78

### File residence:
`tests/real_sample.rs`, lines 16-20

### Purpose:
Verify that a real recording's date played and length are read, against `temp/sample2.aoe2record` (Req. 37, 39).

### Assertion expectation:
Shown together, they are `2026-11-29 00:07:51 UTC 01:04:59`. Ignored unless run with `cargo test -- --ignored`.

## Test 79

### File residence:
`tests/real_sample.rs`, lines 22-26

### Purpose:
Verify that a real recording's date played and length are read, against `temp/sample3.aoe2record` (Req. 37, 39).

### Assertion expectation:
Shown together, they are `2026-11-20 17:40:04 UTC 01:09:26`. Ignored unless run with `cargo test -- --ignored`.

## Test 80

### File residence:
`tests/recordings.rs`, lines 12-16

### Purpose:
Verify that the date played is the timestamp stored in the recording's header (Req. 37).

### Assertion expectation:
A synthetic recording with the timestamp 1792256955 gives `PlayedAt::from_unix(1_792_256_955)`.

## Test 81

### File residence:
`tests/recordings.rs`, lines 18-21

### Purpose:
Verify that a date played is shown as YYYY-MM-DD hh:mm:ss followed by UTC (Req. 38).

### Assertion expectation:
The timestamp 951782400 is shown as `2000-02-29 00:00:00 UTC`.

## Test 82

### File residence:
`tests/recordings.rs`, lines 23-27

### Purpose:
Verify that the game length is the in-game time of every sync, past every other kind of operation (Req. 39).

### Assertion expectation:
Syncs of 104, 13 (with checksums) and 883 ms between a view lock, an action and a chat give 1000 ms.

## Test 83

### File residence:
`tests/recordings.rs`, lines 29-32

### Purpose:
Verify that a game length is shown as hh:mm:ss (Req. 40).

### Assertion expectation:
3725999 ms is shown as `01:02:05`.

## Test 84

### File residence:
`tests/recordings.rs`, lines 62-67

### Purpose:
Verify that a file that cannot be loaded is named, with why it failed (Req. 9).

### Assertion expectation:
A file of text gives the error `broken.aoe2record: the file is not a recording`.

## Test 85

### File residence:
`tests/recordings.rs`, lines 69-74

### Purpose:
Verify that the valid files of a drop load when other files of it fail (Req. 10).

### Assertion expectation:
Opening a broken and a valid file holds 1 recording.

## Test 86

### File residence:
`tests/recordings.rs`, lines 76-82

### Purpose:
Verify that a drop of which no file loads keeps the recordings held before it (Req. 11).

### Assertion expectation:
After a valid file and then a broken one are opened, 1 recording is still held.

## Test 87

### File residence:
`tests/recordings.rs`, lines 84-88

### Purpose:
Prevent again the failure on the postgame block that ends a recording's body (Req. 39).

### Assertion expectation:
A sync of 1000 ms followed by a postgame block gives 1000 ms.

## Test 88

### File residence:
`tests/recordings.rs`, lines 90-95

### Purpose:
Verify that several recordings opened together are all loaded (Req. 2, 4).

### Assertion expectation:
Opening 3 recordings holds 3.

## Test 89

### File residence:
`tests/recordings.rs`, lines 97-102

### Purpose:
Verify that at most 500 recordings are held, and that loading stops at 500 (Req. 6, 7).

### Assertion expectation:
Opening 502 recordings holds 500.

## Test 90

### File residence:
`tests/recordings.rs`, lines 104-109

### Purpose:
Verify that the recordings skipped for the limit of 500 are named (Req. 8).

### Assertion expectation:
Opening 502 recordings names `501.aoe2record` and `502.aoe2record` as skipped.

## Test 91

### File residence:
`tests/recordings.rs`, lines 111-117

### Purpose:
Verify that new recordings can be added to those held, as the setting allows (Req. 12).

### Assertion expectation:
Opening one recording, then another with `Mode::Add`, holds both.

## Test 92

### File residence:
`tests/recordings.rs`, lines 119-125

### Purpose:
Verify that new recordings replace those held when no setting has been saved (Req. 13).

### Assertion expectation:
Opening two recordings one after the other with the default mode holds only the second.

## Test 93

### File residence:
`tests/recordings.rs`, lines 127-130

### Purpose:
Verify that the progress of loading is shown as "Parsing n/m" (Req. 14).

### Assertion expectation:
Progress 2 of 5 is shown as `Parsing 2/5`.

## Test 94

### File residence:
`tests/recordings.rs`, lines 132-135

### Purpose:
Verify that the window's title is "AoE2 Rec Parser" (Req. 16).

### Assertion expectation:
`TITLE` is `AoE2 Rec Parser`.

## Test 95

### File residence:
`tests/recordings.rs`, lines 137-143

### Purpose:
Verify that "Clear" removes every recording held (Req. 22).

### Assertion expectation:
After two recordings are opened and cleared, none is held.

## Test 96

### File residence:
`tests/recordings.rs`, lines 145-150

### Purpose:
Verify that the recording list has its columns in their order (Req. 25-31, 346, 347, 357, 358, 369, 371, 407, 631, 634).

### Assertion expectation:
The twelve headings from Match ID to APM in their order, then Civilisation; a failure shows both lists.

## Test 97

### File residence:
`tests/recordings.rs`, lines 152-156

### Purpose:
Verify that "Drop/Disconnect" is "N/A" for a recording that names no match (Req. 569).

### Assertion expectation:
A recording that was only parsed shows `N/A`.

## Test 98

### File residence:
`tests/recordings.rs`, lines 158-164

### Purpose:
Verify that clicking a column's heading sorts the recording list by that column (Req. 33).

### Assertion expectation:
Sorting by Length orders lengths 3, 1, 2 as 1, 2, 3.

## Test 99

### File residence:
`tests/recordings.rs`, lines 166-173

### Purpose:
Verify that clicking the same column's heading again reverses the sort (Req. 34).

### Assertion expectation:
Sorting by Length twice orders lengths 3, 1, 2 as 3, 2, 1.

## Test 100

### File residence:
`tests/recordings.rs`, lines 175-181

### Purpose:
Verify that a row's "Remove" removes that recording (Req. 35).

### Assertion expectation:
Removing the second of lengths 1, 2, 3 leaves 1 and 3.

## Test 101

### File residence:
`tests/recordings.rs`, lines 183-188

### Purpose:
Verify that the footer bar shows the number of rows in the recording list as "n matches" (Req. 107).

### Assertion expectation:
With 12 recordings held, the footer bar reads `12 matches`.

## Test 102

### File residence:
`tests/recordings.rs`, lines 190-195

### Purpose:
Verify that the footer bar shows "1 match" when the recording list has one row (Req. 108).

### Assertion expectation:
With 1 recording held, the footer bar reads `1 match`.

## Test 103

### File residence:
`tests/recordings.rs`, lines 201-207

### Purpose:
Verify that clicking an unticked checkbox ticks it (Req. 110).

### Assertion expectation:
Toggling the second of three recordings ticks only that one: `false, true, false`.

## Test 104

### File residence:
`tests/recordings.rs`, lines 209-217

### Purpose:
Verify that clicking a ticked checkbox unticks it (Req. 111).

### Assertion expectation:
Ticking the first and second, then the second again, leaves `true, false, false`.

## Test 105

### File residence:
`tests/recordings.rs`, lines 219-227

### Purpose:
Verify that "Remove selected" removes every recording whose checkbox is ticked (Req. 113).

### Assertion expectation:
With the first and third of lengths 1, 2, 3 ticked, only length 2 is left.

## Test 106

### File residence:
`tests/recordings.rs`, lines 229-236

### Purpose:
Verify that "Remove selected" is disabled while no checkbox is ticked (Req. 114).

### Assertion expectation:
`any_ticked` is false before a checkbox is ticked and true after.

## Test 107

### File residence:
`tests/recordings.rs`, lines 253-259

### Purpose:
Verify that the savegame folder is found under Games/Age of Empires 2 DE (Req. 117).

### Assertion expectation:
Of two accounts' savegame folders, the one whose recording is newest is returned; `logs` is passed over.

## Test 108

### File residence:
`tests/recordings.rs`, lines 261-269

### Purpose:
Verify that the selected player stays selected when another recording is selected (Req. 157).

### Assertion expectation:
Alice, 1001, picked in recording 1, is still the selected player after recording 2 is selected.

## Test 109

### File residence:
`tests/recordings.rs`, lines 271-277

### Purpose:
Verify that "Dismiss errors" removes the messages of the files that could not be loaded (Req. 205).

### Assertion expectation:
After a broken file and `dismiss`, no error is held.

## Test 110

### File residence:
`tests/recordings.rs`, lines 279-285

### Purpose:
Verify that "Dismiss errors" removes the warning of the recordings skipped for the limit (Req. 206).

### Assertion expectation:
After 501 recordings opened and `dismiss`, no recording is named as skipped.

## Test 111

### File residence:
`tests/recordings.rs`, lines 287-292

### Purpose:
Verify that a file that could not be loaded is a message for which "Dismiss errors" is shown (Req. 204).

### Assertion expectation:
After a broken file, `has_messages` is true.

## Test 112

### File residence:
`tests/recordings.rs`, lines 301-306

### Purpose:
Verify that opening recordings clears the selected player (Req. 260).

### Assertion expectation:
With Alice selected, after a recording is opened, `player` is `None`.

## Test 113

### File residence:
`tests/recordings.rs`, lines 308-313

### Purpose:
Verify that "Clear" clears the selected player (Req. 261).

### Assertion expectation:
With Alice selected, after `clear`, `player` is `None`.

## Test 114

### File residence:
`tests/recordings.rs`, lines 315-320

### Purpose:
Verify that a fetch by profile ID starting clears the selected player (Req. 262).

### Assertion expectation:
With Alice selected, after `start_fetch`, `player` is `None`.

## Test 115

### File residence:
`tests/recordings.rs`, lines 326-329

### Purpose:
Verify that a saved setting "Downloads" of "Save fetched recordings in" is "Local" (Req. 628).

### Assertion expectation:
The JSON text `"Downloads"` is read as `SaveIn::Local`.

## Test 116

### File residence:
`tests/recordings.rs`, lines 331-336

### Purpose:
Verify that "Local" saves fetched recordings in the savegame folder (Req. 250).

### Assertion expectation:
`SaveIn::Local` gives the savegame folder of a made-up home with one account.

## Test 117

### File residence:
`tests/recordings.rs`, lines 338-342

### Purpose:
Verify that "Custom" saves fetched recordings in its folder (Req. 251).

### Assertion expectation:
`SaveIn::Custom("chosen")` gives `chosen`.

## Test 118

### File residence:
`tests/recordings.rs`, lines 344-347

### Purpose:
Verify that fetched recordings are saved in "Local" when no setting has been saved (Req. 627).

### Assertion expectation:
`SaveIn::default()` is `SaveIn::Local`.

## Test 119

### File residence:
`tests/recordings.rs`, lines 349-353

### Purpose:
Verify that "Local" with no savegame folder says so (Req. 256, 257).

### Assertion expectation:
With a home of no account, `SaveIn::Local` gives `Err("savegame folder cannot be found")`.

## Test 120

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 25-32

### Purpose:
Verify that the match list asked for is the profile ID's ranked 1v1 Random Map matches (Req. 96).

### Assertion expectation:
The first address asked for is aoe2companion's, with `profile_ids=8908806`, `leaderboard_ids=rm_1v1`, `per_page=50`.

## Test 121

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 34-38

### Purpose:
Verify that as many of the latest matches as the number of matches to fetch are fetched (Req. 96).

### Assertion expectation:
With 60 matches listed and 30 to fetch, 30 are fetched.

## Test 122

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 40-44

### Purpose:
Verify that only ranked 1v1 Random Map matches are fetched, not Empire Wars nor Death Match (Req. 96).

### Assertion expectation:
Of matches listed as `ew_1v1`, `rm_1v1` and `dm_1v1`, one is fetched.

## Test 123

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 46-50

### Purpose:
Verify that matches with no recorded winner are fetched (Req. 97).

### Assertion expectation:
A match whose players have no result is fetched, and its recording has no recorded winner.

## Test 124

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 52-57

### Purpose:
Verify that another player's recording is fetched when the player saved none (Req. 98).

### Assertion expectation:
With only the opponent's copy on the server, the match loads.

## Test 125

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 59-65

### Purpose:
Verify that a match with no recording to fetch is named by its match ID (Req. 99).

### Assertion expectation:
The error reads `match 525737328: no player's recording of it could be fetched`.

## Test 126

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 67-70

### Purpose:
Verify that fetching shows its progress as "Fetching n/m" (Req. 101).

### Assertion expectation:
Progress 3 of 50 while fetching is shown as `Fetching 3/50`.

## Test 127

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 72-77

### Purpose:
Verify that a match list that cannot be read gives a message that says why (Req. 103).

### Assertion expectation:
With the list's request failing with `timed out`, the error reads `Could not read the match list: timed out`.

## Test 128

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 79-83

### Purpose:
Verify that an empty match list gives a message that says so (Req. 104).

### Assertion expectation:
The error reads `Profile ID 8908806 has no ranked 1v1 Random Map matches.`

## Test 129

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 85-89

### Purpose:
Verify that each recording fetched is saved in the folder `downloads` (Req. 105).

### Assertion expectation:
After fetching match 7, `downloads/AgeIIDE_Replay_7.aoe2record` exists.

## Test 130

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 91-94

### Purpose:
Verify that the number of matches to fetch is 50 when no number has been saved (Req. 130).

### Assertion expectation:
`FetchCount::default()` is 50.

## Test 131

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 96-99

### Purpose:
Verify that the number of matches to fetch is at least 1 (Req. 132).

### Assertion expectation:
"-" at 1 leaves 1.

## Test 132

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 101-104

### Purpose:
Verify that the number of matches to fetch is at most 100 (Req. 133).

### Assertion expectation:
"+" at 100 leaves 100.

## Test 133

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 106-109

### Purpose:
Verify that a number typed below 1 is set to 1 (Req. 134).

### Assertion expectation:
Typing 0 gives 1.

## Test 134

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 111-114

### Purpose:
Verify that a number typed above 100 is set to 100 (Req. 135).

### Assertion expectation:
Typing 150 gives 100.

## Test 135

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 116-119

### Purpose:
Verify that "+" raises the number of matches to fetch by 1 (Req. 137).

### Assertion expectation:
"+" at 50 gives 51.

## Test 136

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 121-124

### Purpose:
Verify that "-" lowers the number of matches to fetch by 1 (Req. 138).

### Assertion expectation:
"-" at 50 gives 49.

## Test 137

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 126-130

### Purpose:
Verify that the number of matches to fetch is read back as it was saved, so it is kept between runs (Req. 131).

### Assertion expectation:
30, saved as JSON and read back, is 30.

## Test 138

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 138-143

### Purpose:
Verify that fetching stops when a server answers with HTTP status 429 (Req. 148).

### Assertion expectation:
With a 429 for match 2 of 3, match 3 is never asked for.

## Test 139

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 145-149

### Purpose:
Verify that a 429 is shown as the server having received too many requests (Req. 149).

### Assertion expectation:
A warning holds `the server received too many requests`.

## Test 140

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 151-155

### Purpose:
Verify that the recordings fetched before a 429 are held (Req. 150).

### Assertion expectation:
With a 429 for match 2 of 3, match 1 alone is loaded.

## Test 141

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 157-161

### Purpose:
Verify that the message of a 429 names the match ID of each match not fetched (Req. 151).

### Assertion expectation:
A warning holds `Not fetched: 2, 3.`

## Test 142

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 163-169

### Purpose:
Verify that after a fetch by profile ID, that profile ID's player is the selected player (Req. 158).

### Assertion expectation:
After the batch is taken, the selected player's profile ID is 8908806.

## Test 143

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 171-176

### Purpose:
Verify that a player selected by a fetch has the name ageofempires.com shows (Req. 159).

### Assertion expectation:
With `userName` Hera, the selected player's name is `Hera`.

## Test 144

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 178-182

### Purpose:
Verify that the player card shows "N/A" as the name when ageofempires.com shows none (Req. 160).

### Assertion expectation:
With no `userName`, the card's name row is `N/A`.

## Test 145

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 184-187

### Purpose:
Verify that an answer with HTTP status 429 is read as too many requests (Req. 148).

### Assertion expectation:
`status_failure(429)` is `Failure::TooMany`.

## Test 146

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 189-195

### Purpose:
Verify that the player of a profile ID is selected after a fetch of it that fails (Req. 228).

### Assertion expectation:
After a fetch of an empty match list fails, the selected player's profile ID is 8908806.

## Test 147

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 197-207

### Purpose:
Verify that a fetch shows a message while it reads the match list (Req. 234, 244).

### Assertion expectation:
The first progress a fetch of the latest matches shows is `Reading the match list...`.

## Test 148

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 245-248

### Purpose:
Verify that the retry checkbox is ticked by default (Req. 264).

### Assertion expectation:
`AutoRetry::default()` is `AutoRetry(true)`.

## Test 149

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 250-254

### Purpose:
Verify that a recording answered with 429 is asked for again after the wait (Req. 265).

### Assertion expectation:
With one 429 for match 2 of 3, matches 1, 2 and 3 are fetched.

## Test 150

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 256-261

### Purpose:
Verify that the match list answered with 429 is asked for again after the wait (Req. 266).

### Assertion expectation:
With one 429 for the match list, match 1 is fetched.

## Test 151

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 263-266

### Purpose:
Verify that the wait lasts the seconds of Retry-After (Req. 267).

### Assertion expectation:
With `Retry-After: 120`, the wait asked for is 120 seconds.

## Test 152

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 268-271

### Purpose:
Verify that the wait lasts until the date of Retry-After (Req. 268).

### Assertion expectation:
With a Retry-After date 100 seconds after the answer, the wait asked for is 100 seconds.

## Test 153

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 273-276

### Purpose:
Verify that the wait lasts 60 seconds without Retry-After (Req. 269).

### Assertion expectation:
With no Retry-After header, the wait asked for is 60 seconds.

## Test 154

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 278-281

### Purpose:
Verify that the wait shows the seconds left (Req. 270).

### Assertion expectation:
`Stage::Retrying(12)` is shown as `Retrying in 12 seconds...`.

## Test 155

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 283-287

### Purpose:
Verify that a fetch cancelled in its wait keeps the recordings fetched before it (Req. 273).

### Assertion expectation:
With a 429 for match 2 of 3 and the wait cancelled, match 1 alone is fetched.

## Test 156

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 289-294

### Purpose:
Verify that a 429 for the first request after a wait stops the fetch (Req. 274).

### Assertion expectation:
With two 429s for match 2 of 3, match 3 is never asked for.

## Test 157

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 296-308

### Purpose:
Verify that, unticked, a 429 stops as before and is not waited out (Req. 275).

### Assertion expectation:
With `AutoRetry(false)`, a 429 is answered `TooMany` and no wait is asked for.

## Test 158

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 310-314

### Purpose:
Verify that a Retry-After date is shown in the message (Req. 276).

### Assertion expectation:
The message of a 429 with `Sun, 06 Nov 1994 08:49:37 GMT` holds `1994-11-06 08:49:37 UTC`.

## Test 159

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 316-319

### Purpose:
Verify that the end of a Retry-After of seconds is shown in the message (Req. 277).

### Assertion expectation:
With `Retry-After: 100` at 1994-11-06 08:47:57 UTC, the message holds `1994-11-06 08:49:37 UTC`.

## Test 160

### File residence:
`tests/fetch/win_streak.rs`, lines 13-17

### Purpose:
Verify that the current win streak is as many latest wins as ageofempires.com shows (Req. 141).

### Assertion expectation:
With a streak of 1 of two wins listed, only match 300, the newer win, is fetched.

## Test 161

### File residence:
`tests/fetch/win_streak.rs`, lines 19-23

### Purpose:
Verify that every match from the oldest to the newest win of the streak is fetched (Req. 142).

### Assertion expectation:
With a streak of 2, matches 100, 200 and 300 are fetched; 50, before it, and 400, after it, are not.

## Test 162

### File residence:
`tests/fetch/win_streak.rs`, lines 25-30

### Purpose:
Verify that a profile ID not on a win streak is told that fetching by win streak is unavailable (Req. 143).

### Assertion expectation:
The error reads `Profile ID 8908806 is currently not on a win streak, so fetching by win streak is unavailable.`

## Test 163

### File residence:
`tests/fetch/win_streak.rs`, lines 32-40

### Purpose:
Verify that recordings fetched by "Current win streak" are held beyond the limit (Req. 144).

### Assertion expectation:
With 500 held, a streak of 3 added makes 503.

## Test 164

### File residence:
`tests/fetch/win_streak.rs`, lines 42-46

### Purpose:
Verify that a match the player lost within the win streak is named by its match ID (Req. 145).

### Assertion expectation:
A warning holds `Match 150 `, the match lost.

## Test 165

### File residence:
`tests/fetch/win_streak.rs`, lines 48-52

### Purpose:
Verify that the warning of a loss within the streak asks for a check on ageofempires.com (Req. 146).

### Assertion expectation:
A warning holds `check the win streak on ageofempires.com`.

## Test 166

### File residence:
`tests/fetch/win_streak.rs`, lines 54-58

### Purpose:
Verify that a match lost within the win streak does not stop the fetch (Req. 147).

### Assertion expectation:
Matches 100, 150 (lost), 200 and 300 are all fetched.

## Test 167

### File residence:
`tests/fetch/win_streak.rs`, lines 60-66

### Purpose:
Verify that the win streak "Current win streak" read is kept for its profile ID (Req. 198).

### Assertion expectation:
After a streak of 2 is taken, the collection keeps 2 wins for profile ID 8908806.

## Test 168

### File residence:
`tests/fetch/win_streak.rs`, lines 68-77

### Purpose:
Verify that a win streak fetch shows a message while it reads the win streak (Req. 234, 245).

### Assertion expectation:
The first progress a win streak fetch shows is `Reading the win streak...`.

## Test 169

### File residence:
`tests/report/report_player.rs`, lines 75-80

### Purpose:
Verify that a report includes only recordings held in which the selected player played (Req. 169).

### Assertion expectation:
Of two recordings with no recorded winner, only the one with Alice, 1001, is included.

## Test 170

### File residence:
`tests/report/report_player.rs`, lines 82-86

### Purpose:
Verify that a report for "Elo deflation" includes only ranked matches (Req. 170).

### Assertion expectation:
Of two short losses, only the ranked one is included.

## Test 171

### File residence:
`tests/report/report_player.rs`, lines 88-92

### Purpose:
Verify that a report for "Elo deflation" includes only matches under 00:10:00 (Req. 171).

### Assertion expectation:
Of ranked losses of 15 and 1 minutes, only the 1-minute one is included.

## Test 172

### File residence:
`tests/report/report_player.rs`, lines 94-98

### Purpose:
Verify that a report for "Elo deflation" includes only matches the selected player lost (Req. 172).

### Assertion expectation:
Of a short ranked win and a short ranked loss, only the loss is included.

## Test 173

### File residence:
`tests/report/report_player.rs`, lines 100-104

### Purpose:
Verify that a report for "Disconnect abuse" includes only matches whose "Drop/Disconnect" is "Yes" (Req. 571).

### Assertion expectation:
Of a match marked as dropped and one marked as not, only the first is included.

## Test 174

### File residence:
`tests/report/report_player.rs`, lines 106-111

### Purpose:
Verify that with no match included the message is "no violating matches found" and no report is made (Req. 174, 175).

### Assertion expectation:
`make_report` gives no report, but the error `no violating matches found`.

## Test 175

### File residence:
`tests/report/report_player.rs`, lines 113-116

### Purpose:
Verify that the report's folder is named after the selected player's name and profile ID (Req. 176).

### Assertion expectation:
The folder is `Alice 1001`.

## Test 176

### File residence:
`tests/report/report_player.rs`, lines 118-123

### Purpose:
Verify that with no known name the report's folder is named after the profile ID alone (Req. 177).

### Assertion expectation:
The folder is `1001`.

## Test 177

### File residence:
`tests/report/report_player.rs`, lines 125-130

### Purpose:
Verify that characters Windows forbids in a folder's name become "_" (Req. 178).

### Assertion expectation:
The name `a?b:c` gives the folder `a_b_c 1001`.

## Test 178

### File residence:
`tests/report/report_player.rs`, lines 132-137

### Purpose:
Verify that the report's folder holds `report.txt` (Req. 179).

### Assertion expectation:
`report.txt` is a file in the folder written.

## Test 179

### File residence:
`tests/report/report_player.rs`, lines 139-143

### Purpose:
Verify that the first line of `report.txt` is "Subject: " and the choice (Req. 180).

### Assertion expectation:
The first line is `Subject: Elo deflation`.

## Test 180

### File residence:
`tests/report/report_player.rs`, lines 145-150

### Purpose:
Verify that the body of `report.txt` starts by naming the player, profile ID and Steam ID (Req. 181).

### Assertion expectation:
The third line is `Reporting player Alice (profile ID 1001, Steam ID 76561198016676609).`

## Test 181

### File residence:
`tests/report/report_player.rs`, lines 152-156

### Purpose:
Verify that after the player's line `report.txt` has one line for each match included (Req. 182).

### Assertion expectation:
With two matches included, two lines follow the player's line.

## Test 182

### File residence:
`tests/report/report_player.rs`, lines 158-163

### Purpose:
Verify that each match's line is the date and time it was played, in UTC (Req. 183).

### Assertion expectation:
A match played at 1761902529 gives `2025-10-31 09:22:09 UTC`.

## Test 183

### File residence:
`tests/report/report_player.rs`, lines 165-172

### Purpose:
Verify that the matches' lines are in the order played, the oldest first (Req. 184).

### Assertion expectation:
Of matches played in 2001 and 2033, given newest first, the 2001 match's line comes first.

## Test 184

### File residence:
`tests/report/report_player.rs`, lines 174-181

### Purpose:
Verify that `replay_files.zip` holds the recording of each match included when there is one zip file (Req. 185, 223).

### Assertion expectation:
The zip holds `a.aoe2record` and `b.aoe2record`, each with its file's bytes.

## Test 185

### File residence:
`tests/report/report_player.rs`, lines 183-190

### Purpose:
Verify that a report made again in the same folder replaces its files (Req. 186).

### Assertion expectation:
After an Elo deflation report and then a Disconnect abuse one, `report.txt` starts `Subject: Disconnect abuse`.

## Test 186

### File residence:
`tests/report/report_player.rs`, lines 206-211

### Purpose:
Verify that a Steam ID not known is left out of the player's line, not shown as "N/A" (Req. 189, 203).

### Assertion expectation:
With no Steam ID, the line is `Reporting player Alice (profile ID 1001).`

## Test 187

### File residence:
`tests/report/report_player.rs`, lines 213-220

### Purpose:
Verify that a name not known is left out of the player's line (Req. 190, 203).

### Assertion expectation:
With no name, the line is `Reporting player (profile ID 1001, Steam ID 76561198016676609).`

## Test 188

### File residence:
`tests/report/report_player.rs`, lines 222-231

### Purpose:
Verify that the player's line tells of a known win streak, w the streak and n the matches (Req. 191 to 193).

### Assertion expectation:
With a streak of 8 and 2 matches, the line holds the streak's text ending `8/2.`

## Test 189

### File residence:
`tests/report/report_player.rs`, lines 233-236

### Purpose:
Verify that with no win streak known, the player's line tells of no win streak (Req. 191).

### Assertion expectation:
The line holds no `win streak`.

## Test 190

### File residence:
`tests/report/report_player.rs`, lines 238-245

### Purpose:
Verify that the player's line of a disconnect abuse report ends with the code of conduct's text (Req. 194).

### Assertion expectation:
The line ends `This is counter to World's Edge's code of conduct.`

## Test 191

### File residence:
`tests/report/report_player.rs`, lines 247-254

### Purpose:
Verify that with a win streak known, the matches are told as disconnects within it (Req. 195).

### Assertion expectation:
The fifth line is `The following 2 matches are disconnects within the span of the "win streak". ...`

## Test 192

### File residence:
`tests/report/report_player.rs`, lines 256-260

### Purpose:
Verify that with no win streak known, the text of the disconnects leaves out the streak (Req. 196).

### Assertion expectation:
The fifth line is `The following 2 matches are disconnects. You can find their replay files in replay_files.zip.`

## Test 193

### File residence:
`tests/report/report_player.rs`, lines 262-267

### Purpose:
Verify that with a win streak known, disconnect abuse takes only matches within it (Req. 197).

### Assertion expectation:
Of disconnects at 500 and 2000, with a streak from 1000 to 3000, one is included.

## Test 194

### File residence:
`tests/report/report_player.rs`, lines 269-276

### Purpose:
Verify that a disconnect's line has its match ID, date, time and file name (Req. 200, 201).

### Assertion expectation:
`Match: 517632583, Date: 2025-10-31, Time: 09:22:09 UTC, Replay: AgeIIDE_Replay_517632583.aoe2record`

## Test 195

### File residence:
`tests/report/report_player.rs`, lines 278-284

### Purpose:
Verify that a match ID not in the file name is left out of the line (Req. 202, 203).

### Assertion expectation:
The line is `Date: 2025-10-31, Time: 09:22:09 UTC, Replay: a.aoe2record`.

## Test 196

### File residence:
`tests/report/report_player.rs`, lines 315-318

### Purpose:
Verify that a report's subject holds the choice made (Req. 207).

### Assertion expectation:
With "Elo deflation" chosen, the subject is `Elo deflation`.

## Test 197

### File residence:
`tests/report/report_player.rs`, lines 320-324

### Purpose:
Verify that a report's body holds the text of Requirements 181 to 203, from the player's line (Req. 208).

### Assertion expectation:
The body starts `Reporting player Alice (profile ID 1001, Steam ID 76561198016676609).`

## Test 198

### File residence:
`tests/report/report_player.rs`, lines 326-329

### Purpose:
Verify that the zip files together hold the recording of each match included (Req. 215).

### Assertion expectation:
Of 3 recordings of 17 000 000 bytes, `replay_files_1.zip` and `replay_files_2.zip` hold 3.

## Test 199

### File residence:
`tests/report/report_player.rs`, lines 331-335

### Purpose:
Verify that no zip file is larger than 50 000 000 bytes (Req. 229).

### Assertion expectation:
Of 3 recordings of 17 000 000 bytes, each zip file holds at most 50 000 000 bytes.

## Test 200

### File residence:
`tests/report/report_player.rs`, lines 337-340

### Purpose:
Verify that a new zip file starts only when the next recording would not fit (Req. 230).

### Assertion expectation:
Of 3 recordings of 17 000 000 bytes, `replay_files_1.zip` holds 2.

## Test 201

### File residence:
`tests/report/report_player.rs`, lines 342-346

### Purpose:
Verify that the recordings go into the zip files oldest first, numbered in that order (Req. 217, 218).

### Assertion expectation:
Of 3 recordings of 17 000 000 bytes, `replay_files_2.zip` holds only the newest, `m02.aoe2record`.

## Test 202

### File residence:
`tests/report/report_player.rs`, lines 348-354

### Purpose:
Verify that a report made again removes the zip files it no longer makes (Req. 219).

### Assertion expectation:
After a report of 2 zip files and one of 1 in the same folder, `replay_files_1.zip` is gone.

## Test 203

### File residence:
`tests/report/report_player.rs`, lines 356-360

### Purpose:
Verify that a report of more than 5 zip files is warned of (Req. 220).

### Assertion expectation:
With 6 zip files written: `The support form takes at most 5 attachments; this report has 6 zip files.`

## Test 204

### File residence:
`tests/report/report_player.rs`, lines 362-367

### Purpose:
Verify that a disconnect abuse report names each of several zip files (Req. 224).

### Assertion expectation:
With 2 zip files, body line 3 ends `You can find their replay files in replay_files_1.zip and replay_files_2.zip.`

## Test 205

### File residence:
`tests/report/report_steps.rs`, lines 60-63

### Purpose:
Verify the progress window's line of finding the matches (Req. 237).

### Assertion expectation:
`Step::Finding` reads `Finding violating matches...` while it is not done.

## Test 206

### File residence:
`tests/report/report_steps.rs`, lines 65-68

### Purpose:
Verify the progress window's line of writing the zip files (Req. 238).

### Assertion expectation:
`Step::Aggregating` reads `Aggregating zip files of replays...` while it is not done.

## Test 207

### File residence:
`tests/report/report_steps.rs`, lines 70-73

### Purpose:
Verify the progress window's line of writing the subject and body (Req. 239).

### Assertion expectation:
`Step::Generating` reads `Generating report draft...` while it is not done.

## Test 208

### File residence:
`tests/report/report_steps.rs`, lines 75-78

### Purpose:
Verify that the progress window's lines are in the order of Requirements 237 to 239 (Req. 240).

### Assertion expectation:
`Step::ALL` is `Finding`, `Aggregating`, `Generating`.

## Test 209

### File residence:
`tests/report/report_steps.rs`, lines 80-83

### Purpose:
Verify that finding the matches is the first step reported done (Req. 241).

### Assertion expectation:
Of a report of one disconnect, the first step `make_in_steps` reports done is `Step::Finding`.

## Test 210

### File residence:
`tests/report/report_steps.rs`, lines 85-89

### Purpose:
Verify that the zip step is reported done once the zip files are written (Req. 242).

### Assertion expectation:
When `make_in_steps` reports `Step::Aggregating` done, `replay_files.zip` is in a folder new to the run.

## Test 211

### File residence:
`tests/report/report_steps.rs`, lines 91-95

### Purpose:
Verify that the draft step is reported done once the subject and body are made (Req. 243).

### Assertion expectation:
When `make_in_steps` reports `Step::Generating` done, `report.txt` is in a folder new to the run.

## Test 212

### File residence:
`tests/report/report_steps.rs`, lines 97-100

### Purpose:
Verify that fewer than 5 violating matches are not enough data (Req. 258).

### Assertion expectation:
`make_in_steps` with 4 disconnects is `Err("not enough data")`.

## Test 213

### File residence:
`tests/report/report_steps.rs`, lines 102-105

### Purpose:
Verify that fewer than 5 violating matches make no report (Req. 259).

### Assertion expectation:
After `make_in_steps` with 4 disconnects, the reports folder does not exist.

## Test 214

### File residence:
`tests/report/custom_report.rs`, lines 43-50

### Purpose:
Verify that a report for "Disconnect abuse" includes only ranked matches (Req. 312).

### Assertion expectation:
Of one unranked and one ranked disconnect, the report includes 1 recording.

## Test 215

### File residence:
`tests/report/custom_report.rs`, lines 52-57

### Purpose:
Verify that a report for "Custom" includes only the ticked recordings (Req. 313).

### Assertion expectation:
Of one ticked and one unticked recording of the player, the report includes 1 recording.

## Test 216

### File residence:
`tests/report/custom_report.rs`, lines 59-63

### Purpose:
Verify that "Custom" says the matches are attached in the zip files (Req. 314).

### Assertion expectation:
The third line of the body is "The following concerned matches are attached in replay_files.zip."

## Test 217

### File residence:
`tests/report/custom_report.rs`, lines 65-69

### Purpose:
Verify that "Custom" lists each match as "Disconnect abuse" does (Req. 315).

### Assertion expectation:
The fifth line of the body is "Match: 42, Date: 2025-10-31, Time: 09:22:09 UTC, Replay: ...".

## Test 218

### File residence:
`tests/report/custom_report.rs`, lines 71-78

### Purpose:
Verify that a report for "Custom" is made from fewer than 5 matches (Req. 316).

### Assertion expectation:
`make_in_steps` for "Custom" with 1 ticked recording succeeds.

## Test 219

### File residence:
`tests/report/custom_report.rs`, lines 80-84

### Purpose:
Verify that "Custom" with no ticked match of the player says so (Req. 317).

### Assertion expectation:
The error is "no ticked matches with the selected player".

## Test 220

### File residence:
`tests/report/custom_report.rs`, lines 86-91

### Purpose:
Verify that "Custom" writes "Subject: " with nothing after it in report.txt (Req. 318).

### Assertion expectation:
The first line of `report.txt` is "Subject: ".

## Test 221

### File residence:
`tests/report/custom_report.rs`, lines 93-96

### Purpose:
Verify that the subject of a report for "Custom" is empty (Req. 319).

### Assertion expectation:
`Report::subject` is "".

## Test 222

### File residence:
`tests/report/custom_report.rs`, lines 98-102

### Purpose:
Verify the tooltip of "Elo deflation" (Req. 320).

### Assertion expectation:
`Violation::EloDeflation.tooltip()` is the text of Req. 320.

## Test 223

### File residence:
`tests/report/custom_report.rs`, lines 104-108

### Purpose:
Verify the tooltip of "Disconnect abuse" (Req. 321).

### Assertion expectation:
`Violation::DisconnectAbuse.tooltip()` is the text of Req. 321.

## Test 224

### File residence:
`tests/report/custom_report.rs`, lines 110-113

### Purpose:
Verify the tooltip of "Custom" (Req. 322).

### Assertion expectation:
`Violation::Custom.tooltip()` is the text of Req. 322.

## Test 225

### File residence:
`tests/fetch/kinds_of_matches.rs`, lines 14-17

### Purpose:
Verify that "Ranked 1v1" is chosen when no choice has been saved (Req. 305).

### Assertion expectation:
`FetchKind::default()` is `FetchKind::Ranked1v1`.

## Test 226

### File residence:
`tests/fetch/kinds_of_matches.rs`, lines 19-23

### Purpose:
Verify that the kind of matches is read back as saved, so it is kept between runs (Req. 306).

### Assertion expectation:
`FetchKind::Any` saved as JSON reads back as `FetchKind::Any`.

## Test 227

### File residence:
`tests/fetch/kinds_of_matches.rs`, lines 25-31

### Purpose:
Verify that "Any" asks for the matches of every leaderboard (Req. 307).

### Assertion expectation:
The match list is asked for with no `leaderboard_ids`.

## Test 228

### File residence:
`tests/fetch/kinds_of_matches.rs`, lines 33-37

### Purpose:
Verify that "Any" fetches matches of every leaderboard (Req. 307).

### Assertion expectation:
Of matches of `ew_1v1`, `rm_1v1` and `unranked`, 3 are fetched.

## Test 229

### File residence:
`tests/fetch/kinds_of_matches.rs`, lines 39-43

### Purpose:
Verify that "Any" with an empty match list says the profile ID has no matches (Req. 309).

### Assertion expectation:
The error is "Profile ID 8908806 has no matches."

## Test 230

### File residence:
`tests/fetch/kinds_of_matches.rs`, lines 45-50

### Purpose:
Prevent a fetch with "Any" from failing on a player listed with profile ID -1 (regression).

### Assertion expectation:
A match whose list gives one player profile ID -1 is fetched: 1 recording is loaded.

## Test 231

### File residence:
`tests/fetch/cancelled_fetch.rs`, lines 29-32

### Purpose:
Verify that a fetch cancelled between two downloads keeps the recordings fetched before it (Req. 273).

### Assertion expectation:
Of matches 1, 2 and 3, cancelled after match 1 is downloaded, only match 1 is fetched.

## Test 232

### File residence:
`tests/fetch/cancelled_fetch.rs`, lines 34-39

### Purpose:
Verify that a fetch cancelled between two downloads asks for no more recordings (Draft Req. 324).

### Assertion expectation:
Cancelled after match 1 is downloaded, the recording of match 2 is never asked for.

## Test 233

### File residence:
`tests/gui/window_drawn.rs`, lines 52-58

### Purpose:
Verify that "Clear" in the "File" menu removes every recording held, clicked in the window (Req. 22, Rule 25).

### Assertion expectation:
With 2 recordings held, after "File" and "Clear" the footer shows `0 matches`.

## Test 234

### File residence:
`tests/gui/window_drawn.rs`, lines 60-66

### Purpose:
Verify that "Open" in the "File" menu shows the choice of where to open from (Req. 623, Rule 25).

### Assertion expectation:
After "File" and "Open", `Explore...` is shown.

## Test 235

### File residence:
`tests/gui/window_drawn.rs`, lines 68-74

### Purpose:
Verify that "Fetch by profile ID" shows a window with a "Fetch" button (Req. 95, Rule 25).

### Assertion expectation:
After "File" and "Fetch by profile ID", `Fetch` is shown.

## Test 236

### File residence:
`tests/gui/window_drawn.rs`, lines 83-88

### Purpose:
Verify that "+" raises the number of matches to fetch by 1, clicked in the window (Req. 137, Rule 25).

### Assertion expectation:
From the default of 50, one click of "+" shows `51`.

## Test 237

### File residence:
`tests/gui/window_drawn.rs`, lines 90-95

### Purpose:
Verify that "-" lowers the number of matches to fetch by 1, clicked in the window (Req. 138, Rule 25).

### Assertion expectation:
From the default of 50, one click of "-" shows `49`.

## Test 238

### File residence:
`tests/gui/window_drawn.rs`, lines 97-102

### Purpose:
Verify that clicking a column's heading in the window sorts the recording list by it (Req. 33, Rule 25).

### Assertion expectation:
Held in the order 3 s, 1 s, after a click of "Length" the row `00:00:01` is above `00:00:03`.

## Test 239

### File residence:
`tests/gui/window_drawn.rs`, lines 104-110

### Purpose:
Verify that clicking the same heading again in the window reverses the sort (Req. 34, Rule 25).

### Assertion expectation:
After "Length" and "Length ▲", the row `00:00:03` is above `00:00:01`.

## Test 240

### File residence:
`tests/gui/window_drawn.rs`, lines 112-117

### Purpose:
Verify that a row's "Remove" in the window removes its recording (Req. 35, Rule 25).

### Assertion expectation:
With 2 recordings held, after the first "Remove" the footer shows `1 match`.

## Test 241

### File residence:
`tests/gui/window_drawn.rs`, lines 119-126

### Purpose:
Verify that a ticked checkbox and "Remove selected" in the window remove that recording (Req. 110, 113, Rule 25).

### Assertion expectation:
With 2 recordings held, one ticked, after "Remove selected" the footer shows `1 match`.

## Test 242

### File residence:
`tests/gui/window_drawn.rs`, lines 128-133

### Purpose:
Verify that selecting a row in the window shows its recording in the detail pane (Req. 36, Rule 25).

### Assertion expectation:
After a click of the row's length, the detail pane's heading `Match` is shown.

## Test 243

### File residence:
`tests/gui/window_drawn.rs`, lines 135-138

### Purpose:
Verify that the window names a dropped file that cannot be loaded (Req. 9, Rule 25).

### Assertion expectation:
After a drop of a file that is no recording, `Could not load broken.aoe2record` is shown.

## Test 244

### File residence:
`tests/gui/window_drawn.rs`, lines 140-145

### Purpose:
Verify that "Dismiss errors" in the window removes the error messages (Req. 205, Rule 25).

### Assertion expectation:
After "Dismiss errors", no text holding `Could not load` is shown.

## Test 245

### File residence:
`tests/gui/window_drawn.rs`, lines 147-152

### Purpose:
Verify that Ctrl+O in the window shows the same choice as "Open" (Req. 5, Rule 25).

### Assertion expectation:
After Ctrl+O, `Explore...` is shown.

## Test 246

### File residence:
`tests/gui/window_drawn.rs`, lines 154-159

### Purpose:
Verify that "Options" shows the setting of replacing or adding recordings (Req. 12, Rule 25).

### Assertion expectation:
After "Options", `Add to the recordings held` is shown.

## Test 247

### File residence:
`tests/gui/window_drawn.rs`, lines 161-168

### Purpose:
Verify that a player picked in the averages panel is counted as picked (Req. 85, Rule 25).

### Assertion expectation:
After "0 picked" and a click of "Alice" in its list, `1 picked` is shown.

## Test 248

### File residence:
`tests/gui/window_drawn.rs`, lines 182-185

### Purpose:
Verify that the Options window has the checkbox "Wait between each match fetch" (Req. 323).

### Assertion expectation:
With "Options" clicked, `Wait between each match fetch` is shown.

## Test 249

### File residence:
`tests/gui/window_drawn.rs`, lines 187-190

### Purpose:
Verify that the match fetch delay checkbox is unticked when no setting has been saved (Req. 324).

### Assertion expectation:
`Options::default().delay_on` is false.

## Test 250

### File residence:
`tests/gui/window_drawn.rs`, lines 192-195

### Purpose:
Verify that the match fetch delay checkbox stands after the checkbox of Requirement 263 (Req. 325).

### Assertion expectation:
In the Options window, the retry checkbox is drawn above `Wait between each match fetch`.

## Test 251

### File residence:
`tests/gui/window_drawn.rs`, lines 197-200

### Purpose:
Verify that the slider is shown with "second" at 1 while the checkbox is ticked (Req. 326, 333).

### Assertion expectation:
With the checkbox clicked and the delay at 1, the text ` second` is shown after the slider's value.

## Test 252

### File residence:
`tests/gui/window_drawn.rs`, lines 202-205

### Purpose:
Verify that no slider is shown while the match fetch delay checkbox is unticked (Req. 327).

### Assertion expectation:
With "Options" clicked and the checkbox left alone, no text shown holds ` second`.

## Test 253

### File residence:
`tests/gui/window_drawn.rs`, lines 207-210

### Purpose:
Verify that the slider stands after the match fetch delay checkbox (Req. 328).

### Assertion expectation:
With the checkbox clicked, `Wait between each match fetch` is drawn above ` second`.

## Test 254

### File residence:
`tests/fetch/arriving.rs`, lines 46-56

### Purpose:
Verify that a recording fetched is shown as soon as it is fetched (Req. 340).

### Assertion expectation:
Of two matches, 1 recording has been told as fetched when the second match is about to be asked for.

## Test 255

### File residence:
`tests/fetch/arriving.rs`, lines 58-64

### Purpose:
Verify that "replace" removes the recordings held before when the first is shown (Req. 341).

### Assertion expectation:
Holding 1, a fetch of 2 holds 1 at the first arrival, 2 at the second and 2 when the fetch has ended.

## Test 256

### File residence:
`tests/fetch/arriving.rs`, lines 66-72

### Purpose:
Verify that a fetch that fetches no recording keeps the recordings held before (Req. 342).

### Assertion expectation:
Holding 1, a fetch of 2 matches that nobody saved still holds 1 recording.

## Test 257

### File residence:
`tests/fetch/arriving.rs`, lines 74-79

### Purpose:
Verify that the profile ID's player is selected when the first recording is shown (Req. 343).

### Assertion expectation:
At the first arrival the selected player has profile ID 8908806.

## Test 258

### File residence:
`tests/fetch/arriving.rs`, lines 81-90

### Purpose:
Verify that a recording shown during a fetch stands where the sort puts it (Req. 344).

### Assertion expectation:
Sorted by length and holding a 3 s game, an arriving 1 s game is first: `lasting_1000.aoe2record`.

## Test 259

### File residence:
`tests/fetch/arriving.rs`, lines 92-101

### Purpose:
Verify that the message of Requirement 99 is not shown before the fetch ends (Req. 345).

### Assertion expectation:
When match 2 arrives after match 1 had no recording, the collection holds 0 errors.

## Test 260

### File residence:
`tests/fetch/delayed.rs`, lines 32-35

### Purpose:
Verify that the match fetch delay is at least 1 second (Req. 329).

### Assertion expectation:
`FetchDelay::new(0)` is 1.

## Test 261

### File residence:
`tests/fetch/delayed.rs`, lines 37-40

### Purpose:
Verify that the match fetch delay is at most 5 seconds (Req. 330).

### Assertion expectation:
`FetchDelay::new(6)` is 5.

## Test 262

### File residence:
`tests/fetch/delayed.rs`, lines 42-45

### Purpose:
Verify that the match fetch delay is 1 second when none has been saved (Req. 332).

### Assertion expectation:
`FetchDelay::default()` is 1.

## Test 263

### File residence:
`tests/fetch/delayed.rs`, lines 47-50

### Purpose:
Verify that the match fetch delay is waited between one match and the next (Req. 334).

### Assertion expectation:
With a delay of 2, the waits before 3 matches are 0, 2 and 2 seconds.

## Test 264

### File residence:
`tests/fetch/delayed.rs`, lines 52-56

### Purpose:
Verify that a win streak fetch waits the match fetch delay between its matches (Req. 335).

### Assertion expectation:
With a delay of 2, the waits before the 3 matches of a win streak are 0, 2 and 2 seconds.

## Test 265

### File residence:
`tests/fetch/delayed.rs`, lines 58-63

### Purpose:
Verify that no match fetch delay is waited after a match that had a retry wait (Req. 336).

### Assertion expectation:
With a delay of 2 and a 429 for match 2 of 3, the waits before the matches are 0, 2 and 0 seconds.

## Test 266

### File residence:
`tests/synthetic/old_patches.rs`, lines 9-14

### Purpose:
Verify that a recording of save version 64.3 gives its players' names (Req. 63).

### Assertion expectation:
A made-up recording of save version 64.3 with two used slots gives the names `Alice` and `Bob`.

## Test 267

### File residence:
`tests/synthetic/old_patches.rs`, lines 16-20

### Purpose:
Verify that a recording older than save version 61.5 gives its map size (Req. 51).

### Assertion expectation:
A made-up recording of save version 37 with a map of 220 tiles a side gives `Large`.

## Test 268

### File residence:
`tests/synthetic/old_patches.rs`, lines 22-26

### Purpose:
Verify that a recording older than save version 61.5 gives its AI difficulty (Req. 53).

### Assertion expectation:
A made-up recording of save version 37 with the difficulty 2 gives `Moderate`.

## Test 269

### File residence:
`tests/synthetic/old_patches.rs`, lines 28-32

### Purpose:
Verify that a recording that holds no date played shows "N/A" as its date played.

### Assertion expectation:
A made-up recording of save version 20.16, which has no date played, gives `N/A`.

## Test 270

### File residence:
`tests/synthetic/old_patches.rs`, lines 34-38

### Purpose:
Verify that a recording older than save version 26.16 gives its map size (Req. 51).

### Assertion expectation:
A made-up recording of save version 20.16 with a map of 220 tiles a side gives `Large`.

## Test 271

### File residence:
`tests/synthetic/old_patches.rs`, lines 40-47

### Purpose:
Verify that a real recording of save version 64.3 is read, against `temp/test_261209.aoe2record` (Req. 37, 51).

### Assertion expectation:
Its date played, map size and players are `2025-06-16 15:26:18 UTC Large 8`. Ignored without `--ignored`.

## Test 272

### File residence:
`tests/gui/table_columns.rs`, lines 57-60

### Purpose:
Verify that "Has chats" is "Yes" for a recording with a chat message (Req. 348).

### Assertion expectation:
A made-up recording with the chat `gg` at one second gives `Yes`.

## Test 273

### File residence:
`tests/gui/table_columns.rs`, lines 62-65

### Purpose:
Verify that "Has chats" is "No" for a recording without a chat message (Req. 349).

### Assertion expectation:
A made-up recording with no chat gives `No`.

## Test 274

### File residence:
`tests/gui/table_columns.rs`, lines 67-70

### Purpose:
Verify that a "Yes" of "Has chats" stands after the icon `chat_on_normal.png` (Req. 350).

### Assertion expectation:
The cell of a recording with chat names the icon file `chat_on_normal.png`.

## Test 275

### File residence:
`tests/gui/table_columns.rs`, lines 72-75

### Purpose:
Verify that a "No" of "Has chats" stands after the icon `chat_off_normal.png` (Req. 351).

### Assertion expectation:
The cell of a recording without chat names the icon file `chat_off_normal.png`.

## Test 276

### File residence:
`tests/gui/table_columns.rs`, lines 77-81

### Purpose:
Verify that "Export recordings" gives each recording's "Has chats" (Req. 352).

### Assertion expectation:
The CSV file of one recording with chat ends with `,Yes`.

## Test 277

### File residence:
`tests/gui/table_columns.rs`, lines 83-86

### Purpose:
Verify that the recording list has "Outcome" while a player is selected (Req. 353).

### Assertion expectation:
The columns shown with a selected player and none hidden hold `Outcome`.

## Test 278

### File residence:
`tests/gui/table_columns.rs`, lines 88-91

### Purpose:
Verify that the recording list has "APM" while a player is selected (Req. 354).

### Assertion expectation:
The columns shown with a selected player and none hidden hold `Apm`.

## Test 279

### File residence:
`tests/gui/table_columns.rs`, lines 93-96

### Purpose:
Verify that the recording list has no "Outcome" while no player is selected (Req. 355).

### Assertion expectation:
The columns shown without a selected player do not hold `Outcome`.

## Test 280

### File residence:
`tests/gui/table_columns.rs`, lines 98-101

### Purpose:
Verify that the recording list has no "APM" while no player is selected (Req. 356).

### Assertion expectation:
The columns shown without a selected player do not hold `Apm`.

## Test 281

### File residence:
`tests/gui/table_columns.rs`, lines 103-106

### Purpose:
Verify that "Outcome" is "Victory" for a recording the selected player won (Req. 359).

### Assertion expectation:
With Bob resigned and Alice selected, the cell's text is `Victory`.

## Test 282

### File residence:
`tests/gui/table_columns.rs`, lines 108-111

### Purpose:
Verify that "Outcome" is "Defeat" for a recording the selected player lost (Req. 360).

### Assertion expectation:
With Bob resigned and Bob selected, the cell's text is `Defeat`.

## Test 283

### File residence:
`tests/gui/table_columns.rs`, lines 113-116

### Purpose:
Verify that "Outcome" is "N/A" when the selected player neither won nor lost (Req. 361).

### Assertion expectation:
With no resignation and Alice selected, the cell's text is `N/A`.

## Test 284

### File residence:
`tests/gui/table_columns.rs`, lines 118-121

### Purpose:
Verify that a "Victory" stands after the icon `winner.png` (Req. 362).

### Assertion expectation:
With Bob resigned and Alice selected, the cell names the icon file `winner.png`.

## Test 285

### File residence:
`tests/gui/table_columns.rs`, lines 123-126

### Purpose:
Verify that a "Defeat" stands after the icon `defeated.png` (Req. 363).

### Assertion expectation:
With Bob resigned and Bob selected, the cell names the icon file `defeated.png`.

## Test 286

### File residence:
`tests/gui/table_columns.rs`, lines 128-131

### Purpose:
Verify that an "N/A" of "Outcome" stands after the icon `not_available.png` (Req. 364).

### Assertion expectation:
With no resignation and Alice selected, the cell names the icon file `not_available.png`.

## Test 287

### File residence:
`tests/gui/table_columns.rs`, lines 133-137

### Purpose:
Verify that "APM" shows the selected player's APM in that recording (Req. 365).

### Assertion expectation:
With 3 commands of Alice in 60 in-game seconds at speed 1.7 and Alice selected, the text is `5`.

## Test 288

### File residence:
`tests/gui/table_columns.rs`, lines 139-142

### Purpose:
Verify that "APM" is empty for a recording the selected player did not play in (Req. 366).

### Assertion expectation:
With a player selected who is not in the recording, the cell's text is empty.

## Test 289

### File residence:
`tests/gui/table_columns.rs`, lines 144-147

### Purpose:
Verify that "Game version" shows the build that saved the recording (Req. 370).

### Assertion expectation:
A made-up recording with the build 185872 gives `185872`.

## Test 290

### File residence:
`tests/gui/table_columns.rs`, lines 149-154

### Purpose:
Verify that the Options window has a tab "Downloads" (Req. 372).

### Assertion expectation:
With "Options" clicked, `Downloads` is shown.

## Test 291

### File residence:
`tests/gui/table_columns.rs`, lines 156-161

### Purpose:
Verify that the Options window has a tab "Table" (Req. 373).

### Assertion expectation:
With "Options" clicked, `Table` is drawn.

## Test 292

### File residence:
`tests/gui/table_columns.rs`, lines 163-168

### Purpose:
Verify that "Downloads" is the tab shown when the Options window is opened (Req. 374).

### Assertion expectation:
With "Table" clicked and then "Options" again, `New recordings:` is drawn.

## Test 293

### File residence:
`tests/gui/table_columns.rs`, lines 170-173

### Purpose:
Verify that the settings the Options window had stand in the "Downloads" tab (Req. 375).

### Assertion expectation:
With "Table" clicked, `New recordings:` is not drawn.

## Test 294

### File residence:
`tests/gui/table_columns.rs`, lines 175-180

### Purpose:
Verify that "Table" has a checkbox for each column, labelled with its heading (Req. 376, 377).

### Assertion expectation:
With "Table" clicked and no player selected, every heading is drawn, "Outcome" and "APM" too.

## Test 295

### File residence:
`tests/gui/table_columns.rs`, lines 182-188

### Purpose:
Verify that a column is shown only while its checkbox is ticked (Req. 378).

### Assertion expectation:
With the checkbox "Map" clicked, `Map` is drawn once, as the checkbox, not as a heading too.

## Test 296

### File residence:
`tests/gui/table_columns.rs`, lines 190-193

### Purpose:
Verify that "Game version" is hidden when no setting has been saved (Req. 636).

### Assertion expectation:
`Options::default()` hides `Column::GameVersion`.

## Test 297

### File residence:
`tests/gui/table_columns.rs`, lines 195-202

### Purpose:
Verify that sorting by "APM" orders by number, not by text, keeping `Column::order` under CRAP 10 (Req. 33).

### Assertion expectation:
Of two recordings with an APM of 20 and of 5 for the selected player, the one of 5 stands first.

## Test 298

### File residence:
`tests/match_details.rs`, lines 121-124

### Purpose:
Verify that a game of more than two teams of one player each has the team format "Free for all" (Req. 380).

### Assertion expectation:
Three players without a team, teams locked, give `Free for all`.

## Test 299

### File residence:
`tests/match_details.rs`, lines 126-129

### Purpose:
Verify that a game whose teams are not locked has the team format "Open diplomacy" (Req. 381).

### Assertion expectation:
Two players in two teams, teams not locked, give `Open diplomacy`.

## Test 300

### File residence:
`tests/match_details.rs`, lines 131-134

### Purpose:
Verify that "Open diplomacy" holds before "Free for all" and the format of numbers (Req. 382).

### Assertion expectation:
Three players without a team, teams not locked, give `Open diplomacy`.

## Test 301

### File residence:
`tests/gui/table_look.rs`, lines 59-63

### Purpose:
Verify that a "No" of "Drop/Disconnect" stands after the icon `connect_good.png` (Req. 383).

### Assertion expectation:
The cell of a recording marked as not dropped names `connect_good.png`.

## Test 302

### File residence:
`tests/gui/table_look.rs`, lines 65-69

### Purpose:
Verify that a "Yes" of "Drop/Disconnect" stands after the icon `connect_very_slow.png` (Req. 384).

### Assertion expectation:
The cell of a recording marked as dropped names `connect_very_slow.png`.

## Test 303

### File residence:
`tests/gui/table_look.rs`, lines 71-74

### Purpose:
Verify that a "Ranked" of "Ranked" stands after the icon `game_ranked.png` (Req. 385).

### Assertion expectation:
The cell of a ranked recording names `game_ranked.png`.

## Test 304

### File residence:
`tests/gui/table_look.rs`, lines 76-79

### Purpose:
Verify that an "Unranked" of "Ranked" stands after the icon `game_unranked.png` (Req. 386).

### Assertion expectation:
The cell of an unranked recording names `game_unranked.png`.

## Test 305

### File residence:
`tests/gui/table_look.rs`, lines 81-84

### Purpose:
Verify that a map of the recording list stands after the picture of that map (Req. 387).

### Assertion expectation:
The "Map" cell of a recording on Arabia names `rm_arabia.png`.

## Test 306

### File residence:
`tests/gui/table_look.rs`, lines 86-90

### Purpose:
Verify that the map of the detail pane stands after the picture of that map (Req. 388).

### Assertion expectation:
The "Map" row of `match_cells` of a recording on Arabia names `rm_arabia.png`.

## Test 307

### File residence:
`tests/gui/table_look.rs`, lines 92-95

### Purpose:
Verify that a civilisation of the player table stands after the picture of that civilisation (Req. 389).

### Assertion expectation:
`civilization_cell` of a player of the Britons names `britons.png`.

## Test 308

### File residence:
`tests/gui/table_look.rs`, lines 97-101

### Purpose:
Verify that a map without a picture is shown by its name alone (Req. 390).

### Assertion expectation:
The "Map" cell of a recording on Great Wall has the text `Great Wall` and no icon.

## Test 309

### File residence:
`tests/gui/table_look.rs`, lines 103-107

### Purpose:
Verify that a civilisation without a picture is shown by its name alone (Req. 391).

### Assertion expectation:
`civilization_cell` of a player whose civilisation has the unknown number 999 has the text `N/A` and no icon.

## Test 310

### File residence:
`tests/gui/table_look.rs`, lines 109-112

### Purpose:
Verify that the "Downloads" tab has the header "Respecting API rate limits" (Req. 392).

### Assertion expectation:
The Options window, on "Downloads", shows `Respecting API rate limits`.

## Test 311

### File residence:
`tests/gui/table_look.rs`, lines 114-118

### Purpose:
Verify that the checkbox of Requirement 263 stands under the header of the rate limits (Req. 393).

### Assertion expectation:
The top of the checkbox's label is below the bottom of the header.

## Test 312

### File residence:
`tests/gui/table_look.rs`, lines 120-124

### Purpose:
Verify that the checkbox of Requirement 323 stands under the header of the rate limits (Req. 394).

### Assertion expectation:
The top of "Wait between each match fetch" is below the bottom of the header.

## Test 313

### File residence:
`tests/gui/table_look.rs`, lines 126-129

### Purpose:
Verify that the "Table" tab has the header "Columns" (Req. 395).

### Assertion expectation:
The Options window, on "Table", shows `Columns`.

## Test 314

### File residence:
`tests/gui/table_look.rs`, lines 131-136

### Purpose:
Verify that the checkboxes of the columns stand under the header "Columns" (Req. 396).

### Assertion expectation:
The highest label of the twelve checkboxes is below the bottom of the header.

## Test 315

### File residence:
`tests/gui/table_look.rs`, lines 138-145

### Purpose:
Verify that the checkboxes of the columns stand in two columns (Req. 397).

### Assertion expectation:
The labels of the twelve checkboxes start at 2 places from the left, counted 10 pixels apart or more.

## Test 316

### File residence:
`tests/gui/table_look.rs`, lines 147-150

### Purpose:
Verify that the "Table" tab has the header "Display" (Req. 398).

### Assertion expectation:
The Options window, on "Table", shows `Display`.

## Test 317

### File residence:
`tests/gui/table_look.rs`, lines 152-158

### Purpose:
Verify that the drop-down menu of "Display" has its three choices (Req. 399).

### Assertion expectation:
With the menu clicked, "Icons & labels", "Icons" and "Labels" are all shown; a failure lists the missing.

## Test 318

### File residence:
`tests/gui/table_look.rs`, lines 160-163

### Purpose:
Verify that the choice of display is "Icons & labels" when no setting has been saved (Req. 400).

### Assertion expectation:
The display of `Options::default()` is labelled `Icons & labels`.

## Test 319

### File residence:
`tests/gui/table_look.rs`, lines 165-168

### Purpose:
Verify that "Icons & labels" shows a value that has an icon as its icon and its label (Req. 401).

### Assertion expectation:
`Display::IconsAndLabels` gives the "Has chats" cell back unchanged.

## Test 320

### File residence:
`tests/gui/table_look.rs`, lines 170-173

### Purpose:
Verify that "Icons" shows a value that has an icon as its icon alone (Req. 402).

### Assertion expectation:
`Display::Icons` gives the "Has chats" cell with its icon and an empty text.

## Test 321

### File residence:
`tests/gui/table_look.rs`, lines 175-178

### Purpose:
Verify that "Labels" shows a value that has an icon as its label alone (Req. 403).

### Assertion expectation:
`Display::Labels` gives the "Has chats" cell with its text and no icon.

## Test 322

### File residence:
`tests/gui/table_look.rs`, lines 180-183

### Purpose:
Verify that a value without an icon is shown as its label whatever the choice of display (Req. 404).

### Assertion expectation:
`Display::Icons` leaves the "Length" cell of a recording of one second as `00:00:01`.

## Test 323

### File residence:
`tests/gui/table_look.rs`, lines 185-188

### Purpose:
Verify that the recording list has the column "Civilisation" while a player is selected (Req. 405).

### Assertion expectation:
`Column::shown(true, &[])` holds `Column::Civilisation`.

## Test 324

### File residence:
`tests/gui/table_look.rs`, lines 190-193

### Purpose:
Verify that the recording list has no column "Civilisation" while no player is selected (Req. 406).

### Assertion expectation:
`Column::shown(false, &[])` does not hold `Column::Civilisation`.

## Test 325

### File residence:
`tests/gui/table_look.rs`, lines 195-198

### Purpose:
Verify that "Civilisation" stands directly after "APM" (Req. 407).

### Assertion expectation:
In `Column::shown(true, &[])`, `Column::Civilisation` is the column after `Column::Apm`.

## Test 326

### File residence:
`tests/gui/table_look.rs`, lines 200-203

### Purpose:
Verify that "Civilisation" shows the civilisation the selected player played (Req. 408).

### Assertion expectation:
For Alice, who played the Britons, the cell has the text `Britons`.

## Test 327

### File residence:
`tests/gui/table_look.rs`, lines 205-208

### Purpose:
Verify that "Civilisation" is empty for a recording the selected player did not play in (Req. 409).

### Assertion expectation:
For a player not in the recording, the cell has an empty text and no icon.

## Test 328

### File residence:
`tests/gui/table_look.rs`, lines 210-213

### Purpose:
Verify that a civilisation of "Civilisation" stands after the picture of that civilisation (Req. 410).

### Assertion expectation:
For Alice, who played the Britons, the cell names `britons.png`.

## Test 329

### File residence:
`tests/gui/table_dragged.rs`, lines 37-42

### Purpose:
Verify that dragging a heading moves its column to where the heading is dropped (Req. 411).

### Assertion expectation:
With "Map" dragged onto "Length", the heading "Map" stands right of the heading "Length".

## Test 330

### File residence:
`tests/gui/table_dragged.rs`, lines 44-51

### Purpose:
Verify that dragging the right border of a column changes its width (Req. 412).

### Assertion expectation:
With the border before "Length" dragged 60 pixels right, "Length" stands over 40 pixels further right.

## Test 331

### File residence:
`tests/gui/table_dragged.rs`, lines 53-58

### Purpose:
Verify that the order of the columns is kept between runs (Req. 413).

### Assertion expectation:
Options with "Map" moved before "Match ID", written as JSON and read again, arrange "Map" first.

## Test 332

### File residence:
`tests/gui/table_dragged.rs`, lines 60-65

### Purpose:
Verify that the widths of the columns are kept between runs (Req. 414).

### Assertion expectation:
Options with "Map" 200 wide, written as JSON and read again, give "Map" the width 200.

## Test 333

### File residence:
`tests/gui/table_dragged.rs`, lines 67-73

### Purpose:
Verify that the content of a cell stands at the left of its cell (Req. 415).

### Assertion expectation:
With "Map" widened by 100 pixels, "Arabia" starts less than 30 pixels right of the heading "Map".

## Test 334

### File residence:
`tests/gui/table_browsed.rs`, lines 112-115

### Purpose:
Verify that pressing the down arrow key selects the recording below the selected one (Req. 416).

### Assertion expectation:
With two recordings held and the key pressed twice, the length `00:00:09` of the second is shown twice.

## Test 335

### File residence:
`tests/gui/table_browsed.rs`, lines 117-120

### Purpose:
Verify that pressing the up arrow key selects the recording above the selected one (Req. 417).

### Assertion expectation:
With two recordings held and the key pressed twice, the length `00:00:05` of the first is shown twice.

## Test 336

### File residence:
`tests/gui/table_browsed.rs`, lines 122-125

### Purpose:
Verify that the down arrow key keeps the last recording selected (Req. 418).

### Assertion expectation:
With the last of three recordings selected, `step(true)` leaves `selected` at `Some(2)`.

## Test 337

### File residence:
`tests/gui/table_browsed.rs`, lines 127-130

### Purpose:
Verify that the up arrow key keeps the first recording selected (Req. 419).

### Assertion expectation:
With the first of three recordings selected, `step(false)` leaves `selected` at `Some(0)`.

## Test 338

### File residence:
`tests/gui/table_browsed.rs`, lines 132-135

### Purpose:
Verify that the down arrow key selects the first recording while none is selected (Req. 420).

### Assertion expectation:
With no recording selected, `step(true)` gives `Some(0)`.

## Test 339

### File residence:
`tests/gui/table_browsed.rs`, lines 137-140

### Purpose:
Verify that the up arrow key selects the last recording while none is selected (Req. 421).

### Assertion expectation:
With no recording of three selected, `step(false)` gives `Some(2)`.

## Test 340

### File residence:
`tests/averaging.rs`, lines 101-105

### Purpose:
Verify that a win rate is followed by the wins and the recordings counted (Req. 422).

### Assertion expectation:
Alice, with one win and one loss, has `win_rate_shown()` of `50% (1/2)`.

## Test 341

### File residence:
`tests/averaging.rs`, lines 107-111

### Purpose:
Verify that the recordings counted are those the win rate does not leave out (Req. 423).

### Assertion expectation:
With one recording won and one without a winner, `decided` is 1.

## Test 342

### File residence:
`tests/gui/table_columns.rs`, lines 216-219

### Purpose:
Verify that sorting by "Outcome" puts "Victory" before "Defeat" (Req. 424).

### Assertion expectation:
With a defeat held before a victory, the recording first after the sort is the victory, `1`.

## Test 343

### File residence:
`tests/gui/table_columns.rs`, lines 221-224

### Purpose:
Verify that sorting by "Outcome" puts "Defeat" before "N/A" (Req. 425).

### Assertion expectation:
With a recording without a winner held before a defeat, the first after the sort is the defeat, `1`.

## Test 344

### File residence:
`tests/gui/table_columns.rs`, lines 226-230

### Purpose:
Verify that the APM of the player table is "N/A" for a recording shorter than 00:00:10 (Req. 426).

### Assertion expectation:
`apm` of a player with one command in a recording of 9,999 milliseconds is `None`.

## Test 345

### File residence:
`tests/gui/table_columns.rs`, lines 232-235

### Purpose:
Verify that the "APM" of the recording list is "N/A" for a recording shorter than 00:00:10 (Req. 427).

### Assertion expectation:
The "APM" cell of a recording of 9,999 milliseconds has the text `N/A`.

## Test 346

### File residence:
`tests/gui/table_look.rs`, lines 215-218

### Purpose:
Verify that the "Report player" button shows the icon `report_player_normal.png` (Req. 428).

### Assertion expectation:
`Icon::of_report(false, false)` names `report_player_normal.png`.

## Test 347

### File residence:
`tests/gui/table_look.rs`, lines 220-223

### Purpose:
Verify that the "Report player" button shows `report_player_hover.png` while the pointer is over it (Req. 429).

### Assertion expectation:
`Icon::of_report(true, false)` names `report_player_hover.png`.

## Test 348

### File residence:
`tests/gui/table_look.rs`, lines 225-228

### Purpose:
Verify that the "Report player" button shows `report_player_active.png` while it is pressed (Req. 430).

### Assertion expectation:
`Icon::of_report(true, true)` names `report_player_active.png`.

## Test 349

### File residence:
`tests/gui/table_browsed.rs`, lines 142-145

### Purpose:
Verify that a click on a value with Shift held ticks every recording with that value (Req. 431).

### Assertion expectation:
Of Arabia, Arena, Arabia, a Shift click on the first "Map" leaves the third ticked.

## Test 350

### File residence:
`tests/gui/table_browsed.rs`, lines 147-150

### Purpose:
Verify that a click on a value with Shift held unticks every other recording (Req. 432).

### Assertion expectation:
Of Arabia, Arena, Arabia with Arena ticked, a Shift click on the first "Map" leaves Arena unticked.

## Test 351

### File residence:
`tests/gui/table_browsed.rs`, lines 152-155

### Purpose:
Verify that a click on a value with Ctrl held ticks every recording without that value (Req. 433).

### Assertion expectation:
Of Arabia, Arena, Arabia, a Ctrl click on the first "Map" leaves Arena ticked.

## Test 352

### File residence:
`tests/gui/table_browsed.rs`, lines 157-160

### Purpose:
Verify that a click on a value with Ctrl held unticks every recording with that value (Req. 434).

### Assertion expectation:
With the first Arabia ticked, a Ctrl click on its "Map" leaves it unticked.

## Test 353

### File residence:
`tests/gui/table_browsed.rs`, lines 162-165

### Purpose:
Verify that a click on a value with Ctrl and Shift held ticks every recording with that value (Req. 435).

### Assertion expectation:
Of Arabia, Arena, Arabia, a Ctrl and Shift click on the first "Map" leaves the third ticked.

## Test 354

### File residence:
`tests/gui/table_browsed.rs`, lines 167-170

### Purpose:
Verify that a click on a value with Ctrl and Shift held leaves every other recording as it was (Req. 436).

### Assertion expectation:
With Arena ticked, a Ctrl and Shift click on the "Map" of an Arabia leaves Arena ticked.

## Test 355

### File residence:
`tests/gui/table_browsed.rs`, lines 172-176

### Purpose:
Verify that the window has a search bar directly below the player card (Req. 437).

### Assertion expectation:
The top of the hint "Search" is below the bottom of "No player selected" of the player card.

## Test 356

### File residence:
`tests/gui/table_browsed.rs`, lines 178-181

### Purpose:
Verify that the recording list shows only the recordings that match the text of the search bar (Req. 438).

### Assertion expectation:
With Arabia and Arena held and "arena" typed, `Arabia` is not shown.

## Test 357

### File residence:
`tests/gui/table_browsed.rs`, lines 183-186

### Purpose:
Verify that the recording list shows every recording held while the search bar is empty (Req. 439).

### Assertion expectation:
With three recordings held and no text, `shown()` is `[0, 1, 2]`.

## Test 358

### File residence:
`tests/gui/table_browsed.rs`, lines 188-191

### Purpose:
Verify that a recording matches a text that is part of the name of one of its players (Req. 440).

### Assertion expectation:
Of two recordings, only the second, with Carol, is shown for `caro`.

## Test 359

### File residence:
`tests/gui/table_browsed.rs`, lines 193-196

### Purpose:
Verify that a recording matches a text that is part of the name of its map (Req. 441).

### Assertion expectation:
Of Arabia and Arena, only the second is shown for `aren`.

## Test 360

### File residence:
`tests/gui/table_browsed.rs`, lines 198-202

### Purpose:
Verify that a recording matches a text that is part of the civilisation of one of its players (Req. 442).

### Assertion expectation:
Of two recordings, only the second, with a player of the Franks, is shown for `frank`.

## Test 361

### File residence:
`tests/gui/table_browsed.rs`, lines 204-209

### Purpose:
Verify that a recording matches a text that is part of the text of one of its chat messages (Req. 443).

### Assertion expectation:
Of two recordings, only the second, where "good luck" was said, is shown for `luck`.

## Test 362

### File residence:
`tests/gui/table_browsed.rs`, lines 211-214

### Purpose:
Verify that a recording matches a text that is part of its game version (Req. 444).

### Assertion expectation:
Of two recordings of different builds, only the second is shown for `1858`.

## Test 363

### File residence:
`tests/gui/table_browsed.rs`, lines 216-219

### Purpose:
Verify that a match takes no account of upper and lower case (Req. 445).

### Assertion expectation:
Of Arabia and Arena, only the second is shown for `ARENA`.

## Test 364

### File residence:
`tests/gui/table_browsed.rs`, lines 221-224

### Purpose:
Verify that a recording matches a text that is part of its game type (Req. 446).

### Assertion expectation:
Of a game of RM and one of EW, only the second is shown for `ew`.

## Test 365

### File residence:
`tests/gui/table_browsed.rs`, lines 226-229

### Purpose:
Verify that a recording matches a text that is part of its team format (Req. 447).

### Assertion expectation:
Of two recordings, only the second, of "Open diplomacy", is shown for `diplomacy`.

## Test 366

### File residence:
`tests/gui/table_browsed.rs`, lines 231-235

### Purpose:
Verify that a text of several words matches a recording that every one of its words matches (Req. 448).

### Assertion expectation:
Of Arena, Arena with Carol and Arabia with Carol, only the second is shown for `arena carol`.

## Test 367

### File residence:
`tests/gui/table_browsed.rs`, lines 237-240

### Purpose:
Verify that a recording that the search bar hides stays held (Req. 449).

### Assertion expectation:
With Arabia and Arena held and the text `arena`, `recordings` still holds 2.

## Test 368

### File residence:
`tests/gui/table_browsed.rs`, lines 242-245

### Purpose:
Verify that the footer bar shows the recordings shown and held while the search bar holds a text (Req. 450).

### Assertion expectation:
With one of three recordings matching, `footer()` is `1/3 matches`.

## Test 369

### File residence:
`tests/gui/table_browsed.rs`, lines 247-250

### Purpose:
Verify that the averages panel shows averages over the recordings shown only (Req. 451).

### Assertion expectation:
With two recordings held and "arena" typed, one is shown, so `Averages` is not shown.

## Test 370

### File residence:
`tests/gui/table_browsed.rs`, lines 252-258

### Purpose:
Verify that no recording is selected when the search bar hides the selected recording (Req. 452).

### Assertion expectation:
With the hidden first recording selected, `unselect_hidden()` leaves `selected` at `None`.

## Test 371

### File residence:
`tests/gui/table_browsed.rs`, lines 260-266

### Purpose:
Verify that the arrow keys pass over the recordings that the search bar hides (Req. 453).

### Assertion expectation:
Of Arabia, Arena, Arabia with `arabia` searched, `step(true)` from the first gives `Some(2)`.

## Test 372

### File residence:
`tests/gui/table_browsed.rs`, lines 268-271

### Purpose:
Verify that the search bar shows the hint "Search" while it is empty (Req. 454).

### Assertion expectation:
A window just opened shows `Search`.

## Test 373

### File residence:
`tests/gui/table_browsed.rs`, lines 273-278

### Purpose:
Verify that "Remove selected" removes a ticked recording that the search bar hides (Req. 455).

### Assertion expectation:
With the hidden one of two recordings ticked, `remove_ticked()` leaves 1 held.

## Test 374

### File residence:
`tests/gui/table_browsed.rs`, lines 280-283

### Purpose:
Verify that "Export recordings" gives a recording that the search bar hides (Req. 456).

### Assertion expectation:
With Arena hidden by the text `arabia`, the CSV text of the recordings holds `Arena`.

## Test 375

### File residence:
`tests/gui/table_browsed.rs`, lines 285-289

### Purpose:
Verify that "Export players" gives the players of a recording that the search bar hides (Req. 457).

### Assertion expectation:
With the recording of Carol hidden, the CSV text of the players holds `Carol`.

## Test 376

### File residence:
`tests/gui/table_browsed.rs`, lines 291-300

### Purpose:
Verify that a report for "Custom" includes a ticked recording that the search bar hides (Req. 458).

### Assertion expectation:
With the hidden one of two recordings ticked, the report made holds 1 recording.

## Test 377

### File residence:
`tests/gui/table_browsed.rs`, lines 302-305

### Purpose:
Verify that the footer bar shows "1/1 match" when one recording is held (Req. 459).

### Assertion expectation:
With one recording held and matching, `footer()` is `1/1 match`.

## Test 378

### File residence:
`tests/gui/global_tab.rs`, lines 95-100

### Purpose:
Verify that the Options window has a tab "Global" (Req. 460).

### Assertion expectation:
With "Options" clicked, `Global` is shown.

## Test 379

### File residence:
`tests/gui/global_tab.rs`, lines 102-105

### Purpose:
Verify that the "Global" tab has a header "Time" (Req. 461).

### Assertion expectation:
With the tab clicked, `Time` is shown.

## Test 380

### File residence:
`tests/gui/global_tab.rs`, lines 107-111

### Purpose:
Verify that the radio buttons "24 hours" and "12 hours" stand under "Time" (Req. 462).

### Assertion expectation:
With the tab clicked, both `24 hours` and `12 hours` are shown.

## Test 381

### File residence:
`tests/gui/global_tab.rs`, lines 113-116

### Purpose:
Verify that "24 hours" is chosen when no setting has been saved (Req. 463).

### Assertion expectation:
`Time::default().hours` is `Hours::TwentyFour`.

## Test 382

### File residence:
`tests/gui/global_tab.rs`, lines 118-121

### Purpose:
Verify that a time of day is shown from 00:00:00 to 23:59:59 with "24 hours" (Req. 464).

### Assertion expectation:
The date played of 2026-12-12 15:07:09 UTC is shown with ` 15:07:09 `.

## Test 383

### File residence:
`tests/gui/global_tab.rs`, lines 123-126

### Purpose:
Verify that a time of day is shown with AM or PM with "12 hours" (Req. 465).

### Assertion expectation:
The date played of 2026-12-12 15:07:09 UTC is shown with ` 03:07:09 PM `.

## Test 384

### File residence:
`tests/gui/global_tab.rs`, lines 128-131

### Purpose:
Verify that a drop-down menu "Time zone" stands under "Time" (Req. 466).

### Assertion expectation:
With the tab clicked, `Time zone` is shown.

## Test 385

### File residence:
`tests/gui/global_tab.rs`, lines 133-136

### Purpose:
Verify that the first choice of "Time zone" is "UTC" (Req. 467).

### Assertion expectation:
The label of `Zone::choices()[0]` is `UTC`.

## Test 386

### File residence:
`tests/gui/global_tab.rs`, lines 138-141

### Purpose:
Verify that the second choice of "Time zone" is "Local" (Req. 468).

### Assertion expectation:
The label of `Zone::choices()[1]` is `Local`.

## Test 387

### File residence:
`tests/gui/global_tab.rs`, lines 143-147

### Purpose:
Verify that the whole hours from "UTC -12" to "UTC +12" follow "Local" in that order (Req. 469).

### Assertion expectation:
The choices after the second are the offsets -12 to 12 without 0, in that order.

## Test 388

### File residence:
`tests/gui/global_tab.rs`, lines 149-152

### Purpose:
Verify that a choice with a commonly known name is followed by that name in brackets (Req. 470).

### Assertion expectation:
The label of `Zone::Offset(2)` is `UTC +2 (EET)`.

## Test 389

### File residence:
`tests/gui/global_tab.rs`, lines 154-157

### Purpose:
Verify that "UTC" is chosen when no setting has been saved (Req. 471).

### Assertion expectation:
`Time::default().zone` is `Zone::Utc`.

## Test 390

### File residence:
`tests/gui/global_tab.rs`, lines 159-162

### Purpose:
Verify that a date played is shown in the time zone chosen (Req. 472).

### Assertion expectation:
In UTC +3, the date played of 12:00:00 UTC is shown with ` 15:00:00 `.

## Test 391

### File residence:
`tests/gui/global_tab.rs`, lines 164-167

### Purpose:
Verify that the time zone of "Local" is that of the user's computer (Req. 473).

### Assertion expectation:
A date played in January shows the time of day that `chrono::Local` gives for it.

## Test 392

### File residence:
`tests/gui/global_tab.rs`, lines 169-172

### Purpose:
Verify that a drop-down menu "Date" stands under "Time" (Req. 474).

### Assertion expectation:
With the tab clicked, `Date` is shown.

## Test 393

### File residence:
`tests/gui/global_tab.rs`, lines 174-177

### Purpose:
Verify that the first choice of "Date" is "YYYY-MM-DD" (Req. 475).

### Assertion expectation:
The label of `DateForm::ALL[0]` is `YYYY-MM-DD`.

## Test 394

### File residence:
`tests/gui/global_tab.rs`, lines 179-183

### Purpose:
Verify that the other choices of "Date" are "DD/MM/YYYY", "MM/DD/YYYY" and "DD.MM.YYYY" (Req. 476).

### Assertion expectation:
The labels after the first are `DD/MM/YYYY`, `MM/DD/YYYY`, `DD.MM.YYYY`.

## Test 395

### File residence:
`tests/gui/global_tab.rs`, lines 185-188

### Purpose:
Verify that "YYYY-MM-DD" is chosen when no setting has been saved (Req. 477).

### Assertion expectation:
`Time::default().date` is `DateForm::YearFirst`.

## Test 396

### File residence:
`tests/gui/global_tab.rs`, lines 190-194

### Purpose:
Verify that a date played is shown in the form chosen in "Date" (Req. 478).

### Assertion expectation:
1 July 2026 is `2026-07-01`, `01/07/2026`, `07/01/2026`, `01.07.2026` in the four forms.

## Test 397

### File residence:
`tests/gui/global_tab.rs`, lines 196-199

### Purpose:
Verify that the "Global" tab has a header "UI" (Req. 479).

### Assertion expectation:
With the tab clicked, `UI` is shown.

## Test 398

### File residence:
`tests/gui/global_tab.rs`, lines 201-206

### Purpose:
Verify that the radio buttons "Brief" and "Verbose" stand after the text "Labels" (Req. 480).

### Assertion expectation:
The left of both `Brief` and `Verbose` is right of the right of `Labels`.

## Test 399

### File residence:
`tests/gui/global_tab.rs`, lines 208-211

### Purpose:
Verify that "Brief" is chosen when no setting has been saved (Req. 481).

### Assertion expectation:
`Global::default().labels` is `Labels::Brief`.

## Test 400

### File residence:
`tests/gui/global_tab.rs`, lines 213-216

### Purpose:
Verify that a game type is written out with "Verbose" (Req. 482).

### Assertion expectation:
The "Game type" cell of a game of RM has the text `Random Map`.

## Test 401

### File residence:
`tests/gui/global_tab.rs`, lines 218-221

### Purpose:
Verify that "APM" is written "Actions per minute" with "Verbose" (Req. 483).

### Assertion expectation:
`Labels::Verbose.text("APM")` is `Actions per minute`.

## Test 402

### File residence:
`tests/gui/global_tab.rs`, lines 223-226

### Purpose:
Verify that the sizes of a team format are joined by " vs " with "Verbose" (Req. 484).

### Assertion expectation:
The "Team format" cell of a game of two players has the text `1 vs 1`.

## Test 403

### File residence:
`tests/gui/global_tab.rs`, lines 228-233

### Purpose:
Verify that "Global" stands directly before "Downloads" (Req. 485).

### Assertion expectation:
The right of the tab `Global` is left of the left of the tab `Downloads`.

## Test 404

### File residence:
`tests/gui/global_tab.rs`, lines 235-238

### Purpose:
Verify that the choices under "Time" hold for a date played in the recording list (Req. 486).

### Assertion expectation:
With "12 hours", the "Date played" cell of a recording played at 15:07:09 UTC holds `PM`.

## Test 405

### File residence:
`tests/gui/global_tab.rs`, lines 240-244

### Purpose:
Verify that the choices under "Time" hold for a date played in the detail pane (Req. 487).

### Assertion expectation:
With "12 hours", the "Date played" row of `match_cells` holds `PM`.

## Test 406

### File residence:
`tests/gui/global_tab.rs`, lines 246-249

### Purpose:
Verify that a CSV file gives a date played as "YYYY-MM-DD", in 24 hours and in UTC (Req. 488).

### Assertion expectation:
The CSV text of a recording played then holds `2026-12-12 15:07:09 UTC`.

## Test 407

### File residence:
`tests/gui/global_tab.rs`, lines 251-259

### Purpose:
Verify that a report's text gives a date played as "YYYY-MM-DD", in 24 hours and in UTC (Req. 489).

### Assertion expectation:
The text of a "Custom" report holds `Date: 2026-12-12, Time: 15:07:09 UTC`.

## Test 408

### File residence:
`tests/gui/global_tab.rs`, lines 261-264

### Purpose:
Verify that a date played is followed by the commonly known name of its time zone (Req. 490).

### Assertion expectation:
In UTC +2 in December, the date played ends with ` EET`.

## Test 409

### File residence:
`tests/gui/global_tab.rs`, lines 266-269

### Purpose:
Verify that a date played in a time zone without a commonly known name is followed by its offset (Req. 491).

### Assertion expectation:
In UTC +11, the date played ends with ` UTC +11`.

## Test 410

### File residence:
`tests/gui/global_tab.rs`, lines 271-277

### Purpose:
Verify that the time zones have the commonly known names of the requirement (Req. 492).

### Assertion expectation:
The eighteen offsets named give HST to NZST in their order; a failure shows both lists.

## Test 411

### File residence:
`tests/gui/global_tab.rs`, lines 279-282

### Purpose:
Verify that the choices of "Time zone" do not include "UTC +0" (Req. 493).

### Assertion expectation:
`Zone::choices()` does not hold `Zone::Offset(0)`.

## Test 412

### File residence:
`tests/gui/global_tab.rs`, lines 284-287

### Purpose:
Verify that a checkbox "Account for daylight savings" stands under "Time" (Req. 494).

### Assertion expectation:
With the tab clicked, `Account for daylight savings` is shown.

## Test 413

### File residence:
`tests/gui/global_tab.rs`, lines 289-292

### Purpose:
Verify that "Account for daylight savings" is ticked when no setting has been saved (Req. 495).

### Assertion expectation:
`Time::default().daylight` is true.

## Test 414

### File residence:
`tests/gui/global_tab.rs`, lines 294-297

### Purpose:
Verify that a date played in the summer time of the time zone is shown in it while the checkbox is ticked (Req. 496).

### Assertion expectation:
In UTC +2, the date played of 1 July 12:00:00 UTC is shown with ` 15:00:00 `.

## Test 415

### File residence:
`tests/gui/global_tab.rs`, lines 299-302

### Purpose:
Verify that a date played is shown in the standard time of the time zone while the checkbox is unticked (Req. 497).

### Assertion expectation:
In UTC +2, unticked, the date played of 1 July 12:00:00 UTC is shown with ` 14:00:00 `.

## Test 416

### File residence:
`tests/gui/global_tab.rs`, lines 304-307

### Purpose:
Verify that "N/A" is written "Not available" with "Verbose" (Req. 498).

### Assertion expectation:
`Labels::Verbose.text("N/A")` is `Not available`.

## Test 417

### File residence:
`tests/gui/global_tab.rs`, lines 309-312

### Purpose:
Verify that the choice of labels does not change a CSV file (Req. 499).

### Assertion expectation:
The CSV text of a game of RM holds `,RM,`.

## Test 418

### File residence:
`tests/gui/global_tab.rs`, lines 314-317

### Purpose:
Verify that the summer time of CET and EET runs between the last Sundays of March and October at 01:00 UTC (Req. 501).

### Assertion expectation:
In UTC +2 in 2026, the second before and the second of each turn give EET, EEST, EEST, EET.

## Test 419

### File residence:
`tests/gui/global_tab.rs`, lines 319-322

### Purpose:
Verify that the summer time of North America runs from the second Sunday of March to the first of November (Req. 502).

### Assertion expectation:
In UTC -5 in 2026, the second before and the second of each turn give EST, EDT, EDT, EST.

## Test 420

### File residence:
`tests/gui/global_tab.rs`, lines 324-327

### Purpose:
Verify that the summer time of AEST runs from the first Sunday of October to the first Sunday of April (Req. 503).

### Assertion expectation:
In UTC +10 in 2026, the second before and the second of each turn give AEDT, AEST, AEST, AEDT.

## Test 421

### File residence:
`tests/gui/global_tab.rs`, lines 329-332

### Purpose:
Verify that the summer time of NZST runs from the last Sunday of September to the first Sunday of April (Req. 504).

### Assertion expectation:
In UTC +12 in 2026, the second before and the second of each turn give NZDT, NZST, NZST, NZDT.

## Test 422

### File residence:
`tests/gui/global_tab.rs`, lines 334-338

### Purpose:
Verify that a choice of "Time zone" that the requirements do not name has no summer time (Req. 505).

### Assertion expectation:
Of the whole hours, only -9 to -4, 1, 2, 10 and 12 have summer time; a failure shows both lists.

## Test 423

### File residence:
`tests/gui/global_tab.rs`, lines 340-344

### Purpose:
Verify that a date played shown in summer time is followed by the summer name of its time zone (Req. 506).

### Assertion expectation:
The ten time zones with summer time give AKDT to NZDT in their order; a failure shows both lists.

## Test 424

### File residence:
`tests/gui/global_tab.rs`, lines 346-349

### Purpose:
Verify that "Local", while ticked, shows a date played in the computer's time, summer time included (Req. 507).

### Assertion expectation:
A date played on 1 July shows the time of day that `chrono::Local` gives for it.

## Test 425

### File residence:
`tests/gui/global_tab.rs`, lines 351-355

### Purpose:
Verify that a date played is shown in the standard time of the computer with "Local" while unticked (Req. 508).

### Assertion expectation:
A date played on 1 July shows the time of day of the lesser offset of January and July.

## Test 426

### File residence:
`tests/gui/global_tab.rs`, lines 357-362

### Purpose:
Verify that a date played is followed by the name of its offset with "Local" (Req. 509).

### Assertion expectation:
Unticked, "Local" shows a date played as the whole hour of the computer's standard offset does.

## Test 427

### File residence:
`tests/gui/global_tab.rs`, lines 364-367

### Purpose:
Verify that the checkbox of daylight savings is disabled while the time zone chosen has no summer time (Req. 510).

### Assertion expectation:
`Zone::Utc.has_summer()`, which enables the checkbox, is false.

## Test 428

### File residence:
`tests/gui/global_tab.rs`, lines 369-372

### Purpose:
Verify that a checkbox "Show seconds" stands under "Time" (Req. 511).

### Assertion expectation:
With the tab clicked, `Show seconds` is shown.

## Test 429

### File residence:
`tests/gui/global_tab.rs`, lines 374-377

### Purpose:
Verify that "Show seconds" is ticked when no setting has been saved (Req. 512).

### Assertion expectation:
`Time::default().seconds` is true.

## Test 430

### File residence:
`tests/gui/global_tab.rs`, lines 379-382

### Purpose:
Verify that the time of day of a date played is shown without its seconds while "Show seconds" is unticked (Req. 513).

### Assertion expectation:
The date played of 12:28:56 UTC ends with ` 12:28 UTC`.

## Test 431

### File residence:
`tests/gui/global_tab.rs`, lines 384-387

### Purpose:
Verify that "Show seconds" does not change how a game length is shown (Req. 514).

### Assertion expectation:
Unticked, the "Length" cell of a recording of one second has the text `00:00:01`.

## Test 432

### File residence:
`tests/gui/global_tab.rs`, lines 389-392

### Purpose:
Verify that no choice under "Time" changes how a game length is shown (Req. 515).

### Assertion expectation:
With every choice of time changed, the "Length" cell has the text `00:00:01`.

## Test 433

### File residence:
`tests/gui/global_tab.rs`, lines 394-397

### Purpose:
Verify that no choice under "Time" changes how the time of a chat message is shown (Req. 516).

### Assertion expectation:
A chat message said after one second is written starting `[00:00:01]`.

## Test 434

### File residence:
`tests/gui/table_browsed.rs`, lines 307-315

### Purpose:
Prevent the search bar from losing the keyboard when the detail pane disappears (regression, Req. 438).

### Assertion expectation:
With a recording selected, "arena" then "zzz" typed leave no recording shown: `Arena` is not shown.

## Test 435

### File residence:
`tests/players_and_chat.rs`, lines 210-213

### Purpose:
Verify that a player who typed the cheat code "i r winner" won (Draft Req. 517).

### Assertion expectation:
In a match with cheats, after player 1 typed cheat 114, the outcome of player 1 is shown as `Won`.

## Test 436

### File residence:
`tests/players_and_chat.rs`, lines 215-218

### Purpose:
Verify that the opponent of a player who typed "i r winner" lost (Draft Req. 518).

### Assertion expectation:
In a match with cheats, after player 1 typed cheat 114, the outcome of player 2 is shown as `Lost`.

## Test 437

### File residence:
`tests/players_and_chat.rs`, lines 220-223

### Purpose:
Verify that a player who typed the cheat code "black death" won (Draft Req. 519).

### Assertion expectation:
In a match with cheats, after player 1 typed cheat 105, the outcome of player 1 is shown as `Won`.

## Test 438

### File residence:
`tests/players_and_chat.rs`, lines 225-228

### Purpose:
Verify that the opponent of a player who typed "black death" lost (Draft Req. 520).

### Assertion expectation:
In a match with cheats, after player 1 typed cheat 105, the outcome of player 2 is shown as `Lost`.

## Test 439

### File residence:
`tests/players_and_chat.rs`, lines 230-233

### Purpose:
Verify that a cheat code decides no outcome in a match without cheats enabled (Draft Req. 547).

### Assertion expectation:
In a match without cheats, after player 1 typed cheat 114, the outcome of player 1 is shown as `N/A`.

## Test 440

### File residence:
`tests/raw/raw_menu.rs`, lines 24-27

### Purpose:
Verify that the menu of a recording has the item "Export raw text" (Req. 653).

### Assertion expectation:
After a right-click on a row, `Export raw text` is shown.

## Test 441

### File residence:
`tests/raw/raw_menu.rs`, lines 29-37

### Purpose:
Verify that "Export raw text" stands last in the menu of a recording (Req. 654).

### Assertion expectation:
No text of the menu stands under `Export raw text`; a failure lists those that do.

## Test 442

### File residence:
`tests/raw/raw_menu.rs`, lines 39-44

### Purpose:
Verify that the "File" menu does not have the item "Export raw text" (Req. 667).

### Assertion expectation:
After "File" is clicked, `Export raw text` is not shown.

## Test 443

### File residence:
`tests/raw/raw_text.rs`, lines 49-55

### Purpose:
Verify that "Export raw text" saves the text of the row's recording (Req. 655).

### Assertion expectation:
The file that `raw_export(0)` saves holds `raw_text` of the first recording's file.

## Test 444

### File residence:
`tests/raw/raw_text.rs`, lines 57-60

### Purpose:
Verify that the text file is proposed under the recording's file name with ".txt" (Req. 529).

### Assertion expectation:
For the selected `game.aoe2record`, the name of `raw_export` is `game.txt`.

## Test 445

### File residence:
`tests/raw/raw_text.rs`, lines 62-65

### Purpose:
Verify that the text file starts with a part headed "Header" (Req. 530).

### Assertion expectation:
The first line of the raw text is `Header`.

## Test 446

### File residence:
`tests/raw/raw_text.rs`, lines 67-74

### Purpose:
Verify that the part "Header" gives each row of the detail pane's match data (Req. 531).

### Assertion expectation:
Each row of `match_rows` is a line of the raw text, as `label: value`; none is missing.

## Test 447

### File residence:
`tests/raw/raw_text.rs`, lines 76-79

### Purpose:
Verify that the part "Header" gives each player of the player table on a line (Req. 532).

### Assertion expectation:
The raw text of a recording of 2 players has 2 lines starting `Player: `.

## Test 448

### File residence:
`tests/raw/raw_text.rs`, lines 81-84

### Purpose:
Verify that the part "Header" says that the rest of the header is left out (Req. 533).

### Assertion expectation:
A line of the raw text is `The rest of the header is left out.`

## Test 449

### File residence:
`tests/raw/raw_text.rs`, lines 86-91

### Purpose:
Verify that the part "Body" stands after the part "Header" (Req. 534).

### Assertion expectation:
The line `Body` comes after the line `The rest of the header is left out.`

## Test 450

### File residence:
`tests/raw/raw_text.rs`, lines 93-96

### Purpose:
Verify that "Body" gives a line for each operation that is no sync and no view lock (Req. 535, 694, 695).

### Assertion expectation:
A sync, an action, a chat and a postgame block give 3 lines with a game time.

## Test 451

### File residence:
`tests/raw/raw_text.rs`, lines 98-101

### Purpose:
Verify that a line starts with the game time of its operation (Req. 536).

### Assertion expectation:
The line of an action after a sync of 1500 ms starts with `00:00:01.500  `.

## Test 452

### File residence:
`tests/raw/raw_text.rs`, lines 103-107

### Purpose:
Verify that a line names the kind of its operation (Req. 537).

### Assertion expectation:
An action, a chat and a postgame block give the kinds `action`, `chat`, `postgame block`.

## Test 453

### File residence:
`tests/raw/raw_text.rs`, lines 109-112

### Purpose:
Verify that the line of an action gives the name of the player who gave it (Req. 538).

### Assertion expectation:
The line of a command of player 1 holds `Alice`.

## Test 454

### File residence:
`tests/raw/raw_text.rs`, lines 114-117

### Purpose:
Verify that the line of an action gives the name of a kind that is known (Req. 539).

### Assertion expectation:
The line of a resignation holds `resign`.

## Test 455

### File residence:
`tests/raw/raw_text.rs`, lines 119-122

### Purpose:
Verify that the line of an action gives the number of a kind that is not known (Req. 540).

### Assertion expectation:
The line of an action of kind 9 holds `kind 9`.

## Test 456

### File residence:
`tests/raw/raw_text.rs`, lines 124-127

### Purpose:
Verify that the line of an action gives its bytes as hexadecimal numbers (Req. 541).

### Assertion expectation:
The line of the resignation of player 2 ends with `0b 02 01 00 00`.

## Test 457

### File residence:
`tests/raw/raw_text.rs`, lines 129-132

### Purpose:
Verify that the line of a cheat code gives the cheat code's text (Req. 542).

### Assertion expectation:
The line of cheat 114 holds `cheat code "i r winner"`.

## Test 458

### File residence:
`tests/raw/raw_text.rs`, lines 134-137

### Purpose:
Verify that "Body" gives no line for a sync (Req. 694).

### Assertion expectation:
The raw text of a sync and an action does not hold `sync`.

## Test 459

### File residence:
`tests/raw/raw_text.rs`, lines 139-142

### Purpose:
Verify that the line of a chat gives the text of the chat (Req. 544).

### Assertion expectation:
The line of the chat message "gg" holds `"message":"gg"`.

## Test 460

### File residence:
`tests/raw/raw_text.rs`, lines 144-147

### Purpose:
Verify that "Body" gives no line for a view lock (Req. 695).

### Assertion expectation:
The raw text of a view lock and an action does not hold `view lock`.

## Test 461

### File residence:
`tests/raw/raw_text.rs`, lines 149-152

### Purpose:
Verify that the line of the postgame block gives its bytes as hexadecimal numbers (Req. 546).

### Assertion expectation:
The line of the postgame block ends with `ce a4 59 b1 05 db 7b 43`.

## Test 462

### File residence:
`tests/filter/filter_by_length.rs`, lines 63-68

### Purpose:
Verify that the button "Filter" stands directly to the right of the search bar (Req. 548).

### Assertion expectation:
`Filter` starts right of the end of `Search`, with its middle within the search bar's height.

## Test 463

### File residence:
`tests/filter/filter_by_length.rs`, lines 70-73

### Purpose:
Verify that the button "Filter" opens a window titled "Filter" (Req. 549).

### Assertion expectation:
After a click on `Filter`, the text `Filter` is shown twice: the button and the title.

## Test 464

### File residence:
`tests/filter/filter_by_length.rs`, lines 75-78

### Purpose:
Verify that the "Filter" window has a header "Game length" (Req. 550).

### Assertion expectation:
After a click on `Filter`, `Game length` is shown.

## Test 465

### File residence:
`tests/filter/filter_by_length.rs`, lines 80-83

### Purpose:
Verify that the left knob of the slider sets the minimum game length (Req. 552).

### Assertion expectation:
A drag from a quarter of the slider towards its middle changes the left field from `00:00:00`.

## Test 466

### File residence:
`tests/filter/filter_by_length.rs`, lines 85-88

### Purpose:
Verify that the right knob of the slider sets the maximum game length (Req. 553).

### Assertion expectation:
A drag from three quarters of the slider towards its middle changes the right field from `100:00:00`.

## Test 467

### File residence:
`tests/filter/filter_by_length.rs`, lines 90-93

### Purpose:
Verify that the left end of the slider stands for the game length 00:00:00 (Req. 554).

### Assertion expectation:
`LengthFilter::seconds_at(0.0)` is 0.

## Test 468

### File residence:
`tests/filter/filter_by_length.rs`, lines 95-98

### Purpose:
Verify that the right end of the slider stands for the game length 100:00:00 (Req. 555).

### Assertion expectation:
`LengthFilter::seconds_at(1.0)` is 360000.

## Test 469

### File residence:
`tests/filter/filter_by_length.rs`, lines 100-103

### Purpose:
Verify that a text field left of the slider shows the minimum game length (Req. 556).

### Assertion expectation:
After a drag of the left knob, two game lengths are still shown, the minimum first from the left.

## Test 470

### File residence:
`tests/filter/filter_by_length.rs`, lines 105-109

### Purpose:
Verify that a text field right of the slider shows the maximum game length (Req. 557).

### Assertion expectation:
The game length furthest to the right in the "Filter" window is `100:00:00`.

## Test 471

### File residence:
`tests/filter/filter_by_length.rs`, lines 111-114

### Purpose:
Verify that a game length typed in the left text field becomes the minimum (Req. 558).

### Assertion expectation:
With `00:10:00` typed over the left field, the left field shows `00:10:00`.

## Test 472

### File residence:
`tests/filter/filter_by_length.rs`, lines 116-119

### Purpose:
Verify that a game length typed in the right text field becomes the maximum (Req. 559).

### Assertion expectation:
With `02:00:00` typed over the right field, the right field shows `02:00:00`.

## Test 473

### File residence:
`tests/filter/filter_by_length.rs`, lines 121-124

### Purpose:
Verify that the text fields show a game length as hours, minutes and seconds (Req. 560).

### Assertion expectation:
A minimum of 3723 seconds is shown as `01:02:03`.

## Test 474

### File residence:
`tests/filter/filter_by_length.rs`, lines 126-129

### Purpose:
Verify that the minimum game length is 00:00:00 when the application starts (Req. 561).

### Assertion expectation:
The minimum of a new collection is shown as `00:00:00`.

## Test 475

### File residence:
`tests/filter/filter_by_length.rs`, lines 131-134

### Purpose:
Verify that the maximum game length is 100:00:00 when the application starts (Req. 562).

### Assertion expectation:
The maximum of a new collection is shown as `100:00:00`.

## Test 476

### File residence:
`tests/filter/filter_by_length.rs`, lines 136-139

### Purpose:
Verify that a recording shorter than the minimum game length is not shown (Req. 563).

### Assertion expectation:
Of games of 1, 10 and 100 minutes, a minimum of 10 minutes shows the second and third.

## Test 477

### File residence:
`tests/filter/filter_by_length.rs`, lines 141-144

### Purpose:
Verify that a recording longer than the maximum game length is not shown (Req. 564).

### Assertion expectation:
Of games of 1, 10 and 100 minutes, a maximum of 10 minutes shows the first and second.

## Test 478

### File residence:
`tests/filter/filter_by_length.rs`, lines 146-149

### Purpose:
Verify that a recording hidden by the game length filter stays held (Req. 565).

### Assertion expectation:
With two of three recordings hidden, 3 recordings are held.

## Test 479

### File residence:
`tests/outcome/site_outcome.rs`, lines 51-54

### Purpose:
Verify that a result given by ageofempires.com is the player's outcome (Req. 521).

### Assertion expectation:
With "Win" answered for Alice and no resignation in the recording, her outcome is `Won`.

## Test 480

### File residence:
`tests/outcome/site_outcome.rs`, lines 56-59

### Purpose:
Verify that resignations decide when ageofempires.com gives no result (Req. 522).

### Assertion expectation:
With no result answered and a resignation of Alice, her outcome is `Lost`.

## Test 481

### File residence:
`tests/outcome/site_outcome.rs`, lines 61-68

### Purpose:
Verify that the match of a recording fetched is the match that was fetched (Req. 523).

### Assertion expectation:
The recording fetched for match 42 has the `match_id` 42.

## Test 482

### File residence:
`tests/outcome/site_outcome.rs`, lines 70-74

### Purpose:
Verify that a file named "AgeIIDE_Replay_" and a number is asked for by that number (Req. 524).

### Assertion expectation:
Opening `AgeIIDE_Replay_7.aoe2record` asks with `"matchId":7`.

## Test 483

### File residence:
`tests/outcome/site_outcome.rs`, lines 76-79

### Purpose:
Verify that "Winner" shows the winner of a result of ageofempires.com (Req. 672, 676).

### Assertion expectation:
With "Win" answered for Alice and no resignation, "Winner" is `Alice`.

## Test 484

### File residence:
`tests/outcome/site_outcome.rs`, lines 81-84

### Purpose:
Verify that "Winner" is the winner the recording holds, whatever ageofempires.com answers (Req. 671).

### Assertion expectation:
With Alice resigned and "Win" answered for Alice, "Winner" is `Bob`.

## Test 485

### File residence:
`tests/outcome/site_outcome.rs`, lines 86-89

### Purpose:
Verify that an answer with HTTP status 204 is told apart from every other answer (Req. 566).

### Assertion expectation:
`status_failure` of status 204 is `Failure::NoContent`.

## Test 486

### File residence:
`tests/outcome/site_outcome.rs`, lines 91-94

### Purpose:
Verify that "Drop/Disconnect" is "Yes" for a match answered with HTTP 204 and no content (Req. 566).

### Assertion expectation:
With `Failure::NoContent` answered for match 7, the column's value is `Yes`.

## Test 487

### File residence:
`tests/outcome/site_outcome.rs`, lines 96-99

### Purpose:
Verify that "Drop/Disconnect" is "No" for a match answered with a result (Req. 567).

### Assertion expectation:
With "Win" and "Loss" answered for match 7, the column's value is `No`.

## Test 488

### File residence:
`tests/outcome/site_outcome.rs`, lines 101-104

### Purpose:
Verify that "Drop/Disconnect" is "N/A" for a match answered with the text "null" (Req. 568).

### Assertion expectation:
With `null` answered for match 7, the column's value is `N/A`.

## Test 489

### File residence:
`tests/outcome/site_outcome.rs`, lines 106-109

### Purpose:
Verify that "Drop/Disconnect" is "N/A" for a match that ageofempires.com gives no answer for (Req. 570).

### Assertion expectation:
With a failure "no network" for match 7, the column's value is `N/A`.

## Test 490

### File residence:
`tests/menu/recording_menu.rs`, lines 40-43

### Purpose:
Verify that right-clicking a row shows a menu with "Open containing folder" (Req. 572, 573).

### Assertion expectation:
After a right click on "Arabia", "Open containing folder" is shown.

## Test 491

### File residence:
`tests/menu/recording_menu.rs`, lines 45-48

### Purpose:
Verify that the menu has the item "View match in ageofempires.com" (Req. 574).

### Assertion expectation:
After a right click on "Arabia", "View match in ageofempires.com" is shown.

## Test 492

### File residence:
`tests/menu/recording_menu.rs`, lines 50-53

### Purpose:
Verify that the menu has the item "View match in aoe2insights.com" (Req. 575).

### Assertion expectation:
After a right click on "Arabia", "View match in aoe2insights.com" is shown.

## Test 493

### File residence:
`tests/menu/recording_menu.rs`, lines 55-58

### Purpose:
Verify that the menu has the item "View match in aoe2companion.com" (Req. 576).

### Assertion expectation:
After a right click on "Arabia", "View match in aoe2companion.com" is shown.

## Test 494

### File residence:
`tests/menu/recording_menu.rs`, lines 60-65

### Purpose:
Verify that the items of the menu stand in the order of Requirements 573 to 576 (Req. 577).

### Assertion expectation:
The tops of the four items, in that order, rise strictly.

## Test 495

### File residence:
`tests/menu/recording_menu.rs`, lines 67-73

### Purpose:
Verify that "Open containing folder" opens the folder with the file selected (Req. 578, 579).

### Assertion expectation:
`reveal` of a file is `explorer`, `/select,` and the file's path.

## Test 496

### File residence:
`tests/menu/recording_menu.rs`, lines 75-79

### Purpose:
Verify that "View match in ageofempires.com" opens the match's page (Req. 580).

### Assertion expectation:
For match 42 the page is `.../stats/match-details/?matchId=42&game=age2&profileId=1001`.

## Test 497

### File residence:
`tests/menu/recording_menu.rs`, lines 81-85

### Purpose:
Verify that "View match in aoe2insights.com" opens the match's page (Req. 581).

### Assertion expectation:
For match 42 the page is `https://www.aoe2insights.com/match/42/`.

## Test 498

### File residence:
`tests/menu/recording_menu.rs`, lines 87-91

### Purpose:
Verify that "View match in aoe2companion.com" opens the match's page (Req. 582).

### Assertion expectation:
For match 42 the page is `https://www.aoe2companion.com/matches/42`.

## Test 499

### File residence:
`tests/menu/recording_menu.rs`, lines 93-97

### Purpose:
Verify that a recording with no match ID has no page to view, so that its items are disabled (Req. 583).

### Assertion expectation:
For `a.aoe2record` the page of each of the three sites is `None`.

## Test 500

### File residence:
`tests/report/chat_report.rs`, lines 89-93

### Purpose:
Verify that the choices are "Elo deflation", "Disconnect abuse", "Chat messages" and "Custom" (Req. 584).

### Assertion expectation:
The names of `Violation::ALL` are those four, in that order.

## Test 501

### File residence:
`tests/report/chat_report.rs`, lines 95-99

### Purpose:
Verify that only the selected player's chat messages get a checkbox (Req. 585, 591, 606).

### Assertion expectation:
Of "hi" by Bob and "gg" and "noob" by Alice, `own` is false, true, true.

## Test 502

### File residence:
`tests/report/chat_report.rs`, lines 101-104

### Purpose:
Verify that the chat messages are grouped by match (Req. 586).

### Assertion expectation:
Two recordings with chat give 2 groups.

## Test 503

### File residence:
`tests/report/chat_report.rs`, lines 106-110

### Purpose:
Verify that a group is headed by the date and time its match was played (Req. 587).

### Assertion expectation:
The heading is `2025-10-31 09:22:09 UTC`.

## Test 504

### File residence:
`tests/report/chat_report.rs`, lines 112-117

### Purpose:
Verify that the groups are in the order the matches were played (Req. 588).

### Assertion expectation:
Of "late" and "early", held in that order, the groups are `early.aoe2record`, `late.aoe2record`.

## Test 505

### File residence:
`tests/report/chat_report.rs`, lines 119-122

### Purpose:
Verify that a chat message shows its time, its audience and its text (Req. 589, 590, 602).

### Assertion expectation:
The second line of the group is `[00:00:01] Alice (All): gg`.

## Test 506

### File residence:
`tests/report/chat_report.rs`, lines 124-127

### Purpose:
Verify that the other players' chat messages are shown in their places, with their sender (Req. 603, 604).

### Assertion expectation:
The first line of the group is `[00:00:01] Bob (All): hi`.

## Test 507

### File residence:
`tests/report/chat_report.rs`, lines 129-133

### Purpose:
Verify that a match in which the selected player sent no chat message is not shown (Req. 585).

### Assertion expectation:
A recording in which only Bob said "hi" gives no group.

## Test 508

### File residence:
`tests/report/chat_report.rs`, lines 135-139

### Purpose:
Verify that a report for "Chat messages" includes only matches with a ticked chat message (Req. 593).

### Assertion expectation:
Of two recordings, one with a quoted message, 1 is included.

## Test 509

### File residence:
`tests/report/chat_report.rs`, lines 141-144

### Purpose:
Verify that "Make report" with no chat message ticked says so and makes no report (Req. 594, 595).

### Assertion expectation:
The error is `no chat messages ticked`.

## Test 510

### File residence:
`tests/report/chat_report.rs`, lines 146-151

### Purpose:
Verify that the body tells how many chat messages are quoted and names the zip file (Req. 596).

### Assertion expectation:
The third line is "The following 2 chat messages were sent by the reported player. You can find ...".

## Test 511

### File residence:
`tests/report/chat_report.rs`, lines 153-157

### Purpose:
Verify that the body has one line for each match, as Requirement 200 describes (Req. 597).

### Assertion expectation:
The fifth line is `Match: 42, Date: 2025-10-31, Time: 09:22:09 UTC, Replay: AgeIIDE_Replay_42.aoe2record`.

## Test 512

### File residence:
`tests/report/chat_report.rs`, lines 159-162

### Purpose:
Verify that a ticked chat message is quoted under the line of its match (Req. 598, 601).

### Assertion expectation:
The seventh line is `00:00:02 [All] "noob"`.

## Test 513

### File residence:
`tests/report/chat_report.rs`, lines 164-167

### Purpose:
Verify that a quote names the player that the chat message was sent to (Req. 601).

### Assertion expectation:
The sixth line is `00:00:01 [To Bob] "psst"`.

## Test 514

### File residence:
`tests/report/chat_report.rs`, lines 169-175

### Purpose:
Verify that Requirements 258 and 259 do not apply to a report for "Chat messages" (Req. 599).

### Assertion expectation:
`make_in_steps` with 1 match is `Ok`.

## Test 515

### File residence:
`tests/report/chat_report.rs`, lines 177-180

### Purpose:
Verify that "Chat messages" has its tooltip (Req. 600).

### Assertion expectation:
The tooltip is "Report the ticked chat messages that the reported player sent."

## Test 516

### File residence:
`tests/report/chat_report.rs`, lines 182-187

### Purpose:
Verify that "report.txt" for "Chat messages" starts with its subject (Req. 607).

### Assertion expectation:
The first line of "report.txt" is `Subject: Inappropriate chat messages`.

## Test 517

### File residence:
`tests/report/chat_report.rs`, lines 189-192

### Purpose:
Verify that the text field "Subject" holds "Inappropriate chat messages" (Req. 608).

### Assertion expectation:
The subject of the report is `Inappropriate chat messages`.

## Test 518

### File residence:
`tests/report/chat_report.rs`, lines 194-197

### Purpose:
Verify that a chat message of the selected player has a checkbox that ticks it; keeps `group` under CRAP 10 (Req. 591).

### Assertion expectation:
After a click on `[00:00:01] Alice (All): gg` in the drawn list, the recording's `quoted` is `[1]`.

## Test 519

### File residence:
`tests/report/chat_report.rs`, lines 199-203

### Purpose:
Verify that "Make report" for "Chat messages" says when the selected player sent no chat message at all.

### Assertion expectation:
The error is `no chat messages available for selected player`.

## Test 520

### File residence:
`tests/outcome/team_winner.rs`, lines 20-23

### Purpose:
Verify that a team wins when every other team resigned whole, though one of its own resigned (Req. 686).

### Assertion expectation:
In a 2v2 with players 1, 3 and 4 resigned, "Winner" is `Team 1`.

## Test 521

### File residence:
`tests/columns/match_id_column.rs`, lines 19-22

### Purpose:
Verify that "Match ID" shows the number in a recording's file name (Req. 632).

### Assertion expectation:
For `AgeIIDE_Replay_42.aoe2record`, the value of `Column::MatchId` is `42`.

## Test 522

### File residence:
`tests/columns/match_id_column.rs`, lines 24-27

### Purpose:
Verify that "Match ID" is "N/A" for a file name without such a number (Req. 633).

### Assertion expectation:
For `MP Replay.aoe2record`, the value of `Column::MatchId` is `N/A`.

## Test 523

### File residence:
`tests/columns/match_id_column.rs`, lines 29-32

### Purpose:
Verify that "Match ID" is hidden when no setting has been saved (Req. 635).

### Assertion expectation:
`Options::default()` hides `Column::MatchId`.

## Test 524

### File residence:
`tests/folders/local_only.rs`, lines 12-18

### Purpose:
Verify that "Open" does not show the choice "Previous downloads" (Req. 624).

### Assertion expectation:
After "File" and "Open", `Previous downloads` is not shown.

## Test 525

### File residence:
`tests/folders/local_only.rs`, lines 20-24

### Purpose:
Verify that "Save fetched recordings in" does not offer "Downloads" (Req. 626).

### Assertion expectation:
With "Options" clicked, `Downloads` is drawn once: the tab alone.

## Test 526

### File residence:
`tests/folders/local_only.rs`, lines 26-31

### Purpose:
Verify that "Save fetched recordings in" offers "Local" and "Custom" (Req. 625).

### Assertion expectation:
With "Options" clicked, both `Local` and `Custom` are shown; a failure lists the one missing.

## Test 527

### File residence:
`tests/duplicates/one_row.rs`, lines 44-47

### Purpose:
Verify that a recording opened takes the place of its duplicate while duplicates are not allowed (Req. 650, 660).

### Assertion expectation:
Of two recordings with one date played and the same players, opened in turn, only `second.aoe2record` is held.

## Test 528

### File residence:
`tests/duplicates/one_row.rs`, lines 49-52

### Purpose:
Verify that a duplicate is loaded while duplicates are allowed (Req. 661).

### Assertion expectation:
Of two duplicates opened in turn with `single` false, 2 are held.

## Test 529

### File residence:
`tests/duplicates/one_row.rs`, lines 54-60

### Purpose:
Verify that only one of two duplicates opened together is loaded (Req. 664).

### Assertion expectation:
With the options as first saved, two duplicates dropped on the window give the footer `1 match`.

## Test 530

### File residence:
`tests/duplicates/one_row.rs`, lines 62-65

### Purpose:
Verify that no message is shown about a duplicate that is replaced (Req. 665).

### Assertion expectation:
After a duplicate was replaced, `has_messages` is false.

## Test 531

### File residence:
`tests/duplicates/one_row.rs`, lines 67-76

### Purpose:
Verify that a recording fetched takes the place of its duplicate (Req. 666).

### Assertion expectation:
A recording that arrives from a fetch while its duplicate is held leaves only `second.aoe2record` held.

## Test 532

### File residence:
`tests/duplicates/one_row.rs`, lines 78-84

### Purpose:
Verify that the "Table" tab has the checkbox "Allow duplicate matches in the table" (Req. 651).

### Assertion expectation:
With "Options" and "Table" clicked, `Allow duplicate matches in the table` is shown.

## Test 533

### File residence:
`tests/duplicates/one_row.rs`, lines 86-89

### Purpose:
Verify that "Allow duplicate matches in the table" is unticked when no setting has been saved (Req. 652).

### Assertion expectation:
`Options::default().duplicates` is false.

## Test 534

### File residence:
`tests/duplicates/one_row.rs`, lines 91-94

### Purpose:
Verify that a recording with another date played is no duplicate (Req. 650).

### Assertion expectation:
Two recordings of the same players played a second apart are both held.

## Test 535

### File residence:
`tests/duplicates/one_row.rs`, lines 96-101

### Purpose:
Verify that a recording with other players is no duplicate (Req. 650).

### Assertion expectation:
Two recordings of one date played, one with Carol for Bob, are both held.

## Test 536

### File residence:
`tests/report/uncompressed.rs`, lines 72-75

### Purpose:
Verify that "Skip compression when possible" is unticked when no setting has been saved (Req. 638).

### Assertion expectation:
`Options::default().skip_compression` is false.

## Test 537

### File residence:
`tests/report/uncompressed.rs`, lines 77-82

### Purpose:
Verify that the choice of "Skip compression when possible" is kept between runs (Req. 639).

### Assertion expectation:
Options with it ticked, written as JSON and read again, have it ticked.

## Test 538

### File residence:
`tests/report/uncompressed.rs`, lines 84-87

### Purpose:
Verify that a report of 5 matches without compression holds each recording as a file (Req. 641).

### Assertion expectation:
The report's folder holds 5 files ending in `.aoe2record`.

## Test 539

### File residence:
`tests/report/uncompressed.rs`, lines 89-92

### Purpose:
Verify that a recording held as a file of its own keeps its file name (Req. 642).

### Assertion expectation:
The first recording in the report's folder is `m0.aoe2record`.

## Test 540

### File residence:
`tests/report/uncompressed.rs`, lines 94-97

### Purpose:
Verify that a report of 5 matches without compression holds no zip file (Req. 643).

### Assertion expectation:
No file of the report's folder ends in `.zip`; a failure lists those that do.

## Test 541

### File residence:
`tests/report/uncompressed.rs`, lines 99-102

### Purpose:
Verify that a report of more than 5 matches holds zip files though compression is skipped (Req. 644).

### Assertion expectation:
With 6 matches the only zip file of the report's folder is `replay_files.zip`.

## Test 542

### File residence:
`tests/report/uncompressed.rs`, lines 104-109

### Purpose:
Verify that "report.txt" of a report with no zip file says the replay files are attachments (Req. 645).

### Assertion expectation:
`report.txt` holds `You can find their replay files as attachments.`

## Test 543

### File residence:
`tests/report/uncompressed.rs`, lines 111-114

### Purpose:
Verify that the progress line of a report with no zip file is "Aggregating files of replays..." (Req. 646).

### Assertion expectation:
`Step::Aggregating.working_for(Packing::Loose)` is `Aggregating files of replays...`.

## Test 544

### File residence:
`tests/report/uncompressed.rs`, lines 116-121

### Purpose:
Verify that the progress window is told that a report of 5 matches holds no zip file (Req. 646).

### Assertion expectation:
The first step reported by `make_in_steps` carries `Packing::Loose`.

## Test 545

### File residence:
`tests/report/uncompressed.rs`, lines 123-129

### Purpose:
Verify that "Make report" removes the recordings an earlier report put in the folder (Req. 647).

### Assertion expectation:
After a second report of other recordings, the folder's first recording is `n0.aoe2record`.

## Test 546

### File residence:
`tests/report/uncompressed.rs`, lines 131-134

### Purpose:
Verify that a recording larger than 50 000 000 bytes is put in a zip file of its own (Req. 648).

### Assertion expectation:
The only zip file of the report's folder is `m0.aoe2record.zip`.

## Test 547

### File residence:
`tests/report/uncompressed.rs`, lines 136-143

### Purpose:
Verify that a recording whose own zip file is larger than 50 000 000 bytes gives a warning (Req. 649).

### Assertion expectation:
The warning is `Warning: replay file m0.aoe2record is larger than 50mb. It may not be possible to submit as ...`.

## Test 548

### File residence:
`tests/asking/asked_after.rs`, lines 77-82

### Purpose:
Verify that a recording opened is shown before ageofempires.com has answered about its match (Req. 656, 673).

### Assertion expectation:
With a server that does not answer, a file dropped on the window gives the footer `1 match`.

## Test 549

### File residence:
`tests/asking/asked_after.rs`, lines 84-89

### Purpose:
Verify that "Drop/Disconnect" shows a spinner while ageofempires.com has not answered (Req. 657).

### Assertion expectation:
With a server that does not answer, the row of a file dropped on the window shows no `N/A`.

## Test 550

### File residence:
`tests/asking/asked_after.rs`, lines 91-98

### Purpose:
Verify that "Drop/Disconnect" shows the answer once ageofempires.com has answered (Req. 658).

### Assertion expectation:
Once the made-up server answers HTTP 204 for a file dropped on the window, `Yes` is shown.

## Test 551

### File residence:
`tests/asking/asked_after.rs`, lines 100-105

### Purpose:
Verify that a recording that names no match shows no spinner in "Drop/Disconnect" (Req. 659).

### Assertion expectation:
`Column::DropDisconnect.awaits` is false for `a.aoe2record` after `await_site`.

## Test 552

### File residence:
`tests/asking/asked_after.rs`, lines 107-112

### Purpose:
Verify that a row whose "Drop/Disconnect" shows a spinner is sorted as one with "N/A" (Req. 668).

### Assertion expectation:
Sorted by "Drop/Disconnect", the awaiting recording stands before the one with "Yes", as "N/A" would.

## Test 553

### File residence:
`tests/asking/asked_after.rs`, lines 114-118

### Purpose:
Verify that a report takes a recording whose "Drop/Disconnect" shows a spinner as "N/A" (Req. 669).

### Assertion expectation:
"Disconnect abuse" of 5 awaiting ranked recordings gives `no violating matches found`.

## Test 554

### File residence:
`tests/asking/asked_after.rs`, lines 120-124

### Purpose:
Verify that an export writes "N/A" for a "Drop/Disconnect" that shows a spinner (Req. 670).

### Assertion expectation:
The CSV row of an awaiting recording ends with `Ranked,N/A,No`.

## Test 555

### File residence:
`tests/asking/asked_after.rs`, lines 126-133

### Purpose:
Verify that a recording fetched is shown before ageofempires.com has answered about its match (Req. 677).

### Assertion expectation:
The recording that a fetch returns is still `awaited`: the fetch did not ask about its match.

## Test 556

### File residence:
`tests/asking/asked_after.rs`, lines 135-138

### Purpose:
Verify that "Winner" shows a spinner while ageofempires.com has not answered (Req. 674).

### Assertion expectation:
`awaits_winner` is true for a recording with no winner that awaits the site.

## Test 557

### File residence:
`tests/asking/asked_after.rs`, lines 140-143

### Purpose:
Verify that "Outcome" shows a spinner while ageofempires.com has not answered (Req. 675).

### Assertion expectation:
`Column::Outcome.awaits` is true for a recording with no winner that awaits the site.

## Test 558

### File residence:
`tests/asking/asked_after.rs`, lines 145-151

### Purpose:
Verify that "Winner" is "N/A" when ageofempires.com has answered with no result (Req. 682).

### Assertion expectation:
After the answer `null`, "Winner" of the recording is `N/A`.

## Test 559

### File residence:
`tests/asking/asked_after.rs`, lines 153-158

### Purpose:
Verify that a row whose "Winner" shows a spinner is sorted as one with "N/A" (Req. 683).

### Assertion expectation:
Sorted by "Outcome", the awaiting recording stands after the one Alice lost, as "N/A" would.

## Test 560

### File residence:
`tests/asking/asked_after.rs`, lines 160-163

### Purpose:
Verify that a report takes a recording whose "Winner" shows a spinner as one with no winner (Req. 684).

### Assertion expectation:
"Elo deflation" of one short ranked awaiting recording gives an error: it is not a match the player lost.

## Test 561

### File residence:
`tests/asking/asked_after.rs`, lines 165-169

### Purpose:
Verify that an export writes "N/A" for a "Winner" that shows a spinner (Req. 685).

### Assertion expectation:
The first player's row of "Export players" for an awaiting recording ends with `N/A`.

## Test 562

### File residence:
`tests/asking/asked_after.rs`, lines 171-177

### Purpose:
Verify that "Check for drops" asks ageofempires.com about the match of each recording held (Req. 680).

### Assertion expectation:
After `check_drops`, `due` holds one query, for match 7.

## Test 563

### File residence:
`tests/asking/asked_after.rs`, lines 179-182

### Purpose:
Verify that the window has a button "Check for drops" (Req. 679).

### Assertion expectation:
`Check for drops` is shown in a window just opened.

## Test 564

### File residence:
`tests/startup/startup_load.rs`, lines 61-67

### Purpose:
Verify that the recordings loaded at startup are those played last (Req. 609).

### Assertion expectation:
Of three recordings played at 100, 300 and 200, `played_last` with 2 gives `new` then `middle`.

## Test 565

### File residence:
`tests/startup/startup_load.rs`, lines 69-72

### Purpose:
Verify that the recordings of the savegame folder are loaded when the application starts (Req. 609).

### Assertion expectation:
A window starting in a home whose savegame folder holds one recording shows `1 match`.

## Test 566

### File residence:
`tests/startup/startup_load.rs`, lines 74-77

### Purpose:
Verify that the "Global" tab has a checkbox "Open local recs on app startup" (Req. 610).

### Assertion expectation:
With "Options" and "Global" clicked, `Open local recs on app startup` is shown.

## Test 567

### File residence:
`tests/startup/startup_load.rs`, lines 79-82

### Purpose:
Verify that the "Global" tab has a header "Startup" (Req. 611).

### Assertion expectation:
With "Options" and "Global" clicked, `Startup` is shown.

## Test 568

### File residence:
`tests/startup/startup_load.rs`, lines 84-88

### Purpose:
Verify that the header "Startup" stands above every other header of the "Global" tab (Req. 612).

### Assertion expectation:
`Startup` ends above where `Time`, the next header, starts.

## Test 569

### File residence:
`tests/startup/startup_load.rs`, lines 90-95

### Purpose:
Verify that "Open local recs on app startup" stands under the header "Startup" (Req. 613).

### Assertion expectation:
The checkbox stands below `Startup` and above `Time`.

## Test 570

### File residence:
`tests/startup/startup_load.rs`, lines 97-100

### Purpose:
Verify that "Open local recs on app startup" is ticked when no setting has been saved (Req. 614).

### Assertion expectation:
`Options::default().startup` is true.

## Test 571

### File residence:
`tests/startup/startup_load.rs`, lines 102-106

### Purpose:
Verify that no recording is loaded at startup while the checkbox is unticked (Req. 615).

### Assertion expectation:
A window starting with `startup` false in a home with one recording shows `0 matches`.

## Test 572

### File residence:
`tests/startup/startup_load.rs`, lines 108-111

### Purpose:
Verify that no recording is loaded at startup when no savegame folder can be found (Req. 616).

### Assertion expectation:
A window starting in an empty home shows `0 matches`.

## Test 573

### File residence:
`tests/startup/startup_load.rs`, lines 113-116

### Purpose:
Verify that no message is shown at startup when no savegame folder can be found (Req. 617).

### Assertion expectation:
A window starting in an empty home does not mention `cannot be found`.

## Test 574

### File residence:
`tests/startup/startup_load.rs`, lines 118-123

### Purpose:
Verify that ageofempires.com is not asked about a recording loaded at startup (Req. 618).

### Assertion expectation:
After `AgeIIDE_Replay_7.aoe2record` was loaded at startup, the made-up server was asked 0 times.

## Test 575

### File residence:
`tests/accounts/account_choice.rs`, lines 53-56

### Purpose:
Verify that the first start with more than one savegame folder asks which account to use (Req. 619).

### Assertion expectation:
A window starting in a home with two accounts shows `Which account's savegame folder should be used?`.

## Test 576

### File residence:
`tests/accounts/account_choice.rs`, lines 58-61

### Purpose:
Verify that the question names each account by its player name (Req. 620).

### Assertion expectation:
With a made-up server naming the accounts Alice and Bob, `Bob` is shown.

## Test 577

### File residence:
`tests/accounts/account_choice.rs`, lines 63-71

### Purpose:
Verify that the player name of an account is fetched from aoe2companion.com by its Steam ID (Req. 678).

### Assertion expectation:
The one request is `https://data.aoe2companion.com/api/profiles?steam_id=76561198000000001`.

## Test 578

### File residence:
`tests/accounts/account_choice.rs`, lines 73-78

### Purpose:
Verify that the savegame folder is that of the account the user chose (Req. 621).

### Assertion expectation:
With Alice clicked, whose savegame folder holds one recording and Bob's two, `1 match` is shown.

## Test 579

### File residence:
`tests/accounts/account_choice.rs`, lines 80-86

### Purpose:
Verify that the account chosen is kept between runs (Req. 622).

### Assertion expectation:
Options with the second account, written as JSON and read again, give that account's savegame folder.

## Test 580

### File residence:
`tests/players_and_chat.rs`, lines 43-49

### Purpose:
Prevent the fifth player colour from being named "Teal" again: the game names it Cyan (regression).

### Assertion expectation:
A player with the fifth colour has the colour name `Cyan`.

## Test 581

### File residence:
`tests/players_and_chat.rs`, lines 36-41

### Purpose:
Verify that each of the eight player colours has a picture for its swatch (Req. 61).

### Assertion expectation:
`Icon::of_colour` gives a picture for all 8 colour names, Blue to Orange.

## Test 582

### File residence:
`tests/events/chat_events.rs`, lines 47-50

### Purpose:
Verify that the chat shows an advance as an event, with time, player and age (Req. 687-689, 692, 696, 698).

### Assertion expectation:
A notice of player 1 at 1000 ms gives the line `[00:00:01] Alice advanced to the Feudal Age.`.

## Test 583

### File residence:
`tests/events/chat_events.rs`, lines 52-55

### Purpose:
Verify that the chat shows a resignation as an event, with time and player (Req. 690, 691, 697).

### Assertion expectation:
A resignation of player 3 at 61 000 ms gives the line `[00:01:01] Bob resigned.`.

## Test 584

### File residence:
`tests/events/chat_events.rs`, lines 57-61

### Purpose:
Verify that events and chat messages stand together in the order of their in-game times (Req. 693).

### Assertion expectation:
Of a message, an advance and a message a second apart, the second line is the advance.

## Test 585

### File residence:
`tests/events/chat_events.rs`, lines 63-67

### Purpose:
Verify that an advance is written in English whatever the language of the notice (Req. 699).

### Assertion expectation:
A notice in Chinese gives the line `[00:00:01] Alice advanced to the Feudal Age.`.

## Test 586

### File residence:
`tests/events/chat_events.rs`, lines 69-73

### Purpose:
Verify that a player's next advance is to the age after the one the player was in (Req. 700).

### Assertion expectation:
The second notice of player 1 gives `Castle`, though its own text says Feudal.

## Test 587

### File residence:
`tests/events/chat_events.rs`, lines 75-81

### Purpose:
Verify that a player's first advance is to the age after the starting age (Req. 700).

### Assertion expectation:
With the starting age Castle, the first notice gives `advanced to the Imperial Age.`.

## Test 588

### File residence:
`tests/events/chat_events.rs`, lines 83-86

### Purpose:
Verify that "Has chats" is "No" for a recording with events and no chat message (Req. 701).

### Assertion expectation:
A recording with an advance and a resignation has `No` under "Has chats".

## Test 589

### File residence:
`tests/events/chat_events.rs`, lines 88-97

### Purpose:
Verify that the chat messages listed in the report window hold no events (Req. 702).

### Assertion expectation:
`chat_log` of a recording with an advance, one message and a resignation has 1 line.

## Test 590

### File residence:
`tests/events/chat_events.rs`, lines 99-102

### Purpose:
Verify that the text of an event is drawn in the colour of its player (Req. 703).

### Assertion expectation:
The span `Bob resigned.` has the colour of green, `00FB00`.

## Test 591

### File residence:
`tests/events/chat_events.rs`, lines 104-107

### Purpose:
Verify that the in-game time of an event is drawn in the colour of other text (Req. 704).

### Assertion expectation:
The span `[00:00:01] ` of an event has no colour of its own.

## Test 592

### File residence:
`tests/events/chat_events.rs`, lines 109-112

### Purpose:
Verify that the name of a chat message's sender is drawn in the sender's colour (Req. 705).

### Assertion expectation:
The span `Bob` of a message Bob sent has the colour of green, `00FB00`.

## Test 593

### File residence:
`tests/events/chat_events.rs`, lines 114-117

### Purpose:
Verify that the name of the player a chat message was sent to is in that player's colour (Req. 706).

### Assertion expectation:
The span `Carol` of a message sent to Carol has the colour of red, `FB0000`.

## Test 594

### File residence:
`tests/events/chat_events.rs`, lines 119-125

### Purpose:
Verify that a player colour in the chat is the one `player_colours.csv` gives (Req. 707).

### Assertion expectation:
The event of a player with the fifth colour has the colour the file gives for `cyan`.

## Test 595

### File residence:
`tests/events/chat_events.rs`, lines 127-144

### Purpose:
Verify that the detail pane draws the events in its chat (Req. 687, 690).

### Assertion expectation:
With the row clicked and the detail pane scrolled down, `[00:00:01] Bob resigned.` is shown.

## Test 596

### File residence:
`tests/rules.rs`, lines 48-54

### Purpose:
Enforce that no function is longer than 60 lines (Rule 11).

### Assertion expectation:
No function in `src/` or `tests/` spans more than 60 lines; a failure lists the file and line of each.

## Test 597

### File residence:
`tests/rules.rs`, lines 19-26

### Purpose:
Enforce that the code has no comments (Rule 10).

### Assertion expectation:
No `.rs` file in `src/` or `tests/` has a line starting with `//` or holding `/*`; a failure lists the files.
