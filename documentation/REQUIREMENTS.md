# Requirements

0. These requirements apply to aoe2-rec-parser on Windows, in English, for recordings saved by the current patch of
   Age of Empires II: Definitive Edition.

## Opening recordings

1. The application will load a recording that is dropped onto its window.
2. The application will load several recordings that are dropped onto its window together.
3. The application will have an "Open" item that shows the Windows file dialog for choosing recordings.
4. The file dialog will allow several recordings to be chosen at once.
5. Pressing Ctrl+O will show the same file dialog as the "Open" item.
6. The application will hold at most 500 recordings at a time.
7. When more than 500 recordings would be held, the application will load recordings only up to 500.
8. When recordings are skipped for the limit of 500, the application will show a warning that names each skipped file.
9. When a file cannot be loaded, the application will show a message that names the file and says why it failed.
10. When some files of a drop cannot be loaded, the application will still load the others.
11. When no file of a drop can be loaded, the application will keep the recordings it held before the drop.
12. The Options window will have a setting that chooses whether new recordings replace or are added to those held.
13. The setting of Requirement 12 will be "replace" when no setting has been saved.
14. While recordings are being loaded, the application will show the progress as "Parsing n/m".
15. The application will respond to the user while recordings are being loaded.

## Window

16. The window's title will be "AoE2 Rec Parser".
17. The application will show light or dark colours as Windows is set to show.
18. The application will open with the window size and position it had when it was last closed.
19. The application will keep the user's options between runs.
20. The window will have a menu bar with a "File" menu and an "Options" item.
21. The "File" menu will have the items "Open", "Export recordings", "Export players", "Clear" and "Exit".
22. "Clear" will remove every recording held.
23. "Exit" will close the application.

## Recording list

24. The recording list will have one row for each recording held.
25. The recording list will have a column "Date played".
26. The recording list will have a column "Map".
27. The recording list will have a column "Length".
28. The recording list will have a column "Team format".
29. The recording list will have a column "Game type".
30. The recording list will have a column "Ranked".
31. The recording list will have a column "Drop/Disconnect".
32. "Drop/Disconnect" will be true for a recording that has no recorded winner, and false otherwise.
33. Clicking a column's heading will sort the recording list by that column.
34. Clicking the same column's heading again will reverse the order of the sort.
35. Each row of the recording list will have a "Remove" button that removes that recording.
36. Selecting a row of the recording list will show that recording in the detail pane.

## Detail pane: match

37. The detail pane will show the date and time the game was played, as stored in the recording, in UTC.
38. Date and time will be shown as YYYY-MM-DD hh:mm:ss followed by "UTC".
39. The detail pane will show the length of the game in in-game time.
40. Every length of a game will be shown as hh:mm:ss.
41. The detail pane will show the map.
42. The detail pane will show the game type, such as RM, DM or EW.
43. The detail pane will show the team format.
44. The team format will be the size of each team joined by "v", such as 1v1, 2v1 or 1v1v1, counting AI players.
45. The detail pane will show whether the game was ranked or unranked.
46. For an unranked game, the detail pane will show the victory condition.
47. For an unranked game, the detail pane will show the starting age.
48. For an unranked game, the detail pane will show the starting resources.
49. For an unranked game, the detail pane will show the population limit.
50. For an unranked game, the detail pane will show the game speed as a number, such as 1.7x.
51. For an unranked game, the detail pane will show the map size.
52. For an unranked game, the detail pane will show the reveal map setting.
53. For an unranked game, the detail pane will show the AI difficulty.
54. For an unranked game, the detail pane will show whether teams were locked.
55. For an unranked game, the detail pane will show whether speed was locked.
56. For an unranked game, the detail pane will show the treaty length.
57. For an unranked game, the detail pane will show whether cheats were allowed.
58. For an unranked game, the detail pane will show whether the full tech tree was on.
59. For a ranked game, the detail pane will show none of the settings of Requirements 46 to 58.

## Detail pane: players

60. The detail pane will show the players in a table grouped by team.
61. The player table will show each player's colour as a swatch.
62. The player table will show each player's colour by name.
63. The player table will show each player's name.
64. The player table will show each player's civilisation.
65. The player table will show each player's rating.
66. The player table will show each player's profile ID.
67. The player table will show each player's APM.
68. A player's APM will be the number of the player's commands divided by the game's length in real-time minutes.
69. The player table will show each player's outcome, such as won or lost.

## Detail pane: chat

70. The detail pane will show the chat messages players sent during the game.
71. Each chat message will show the in-game time it was sent, as hh:mm:ss.
72. Each chat message will show its sender.
73. Each chat message will show whether it was sent to all, to the team or to one player.
74. A taunt will be shown as its text in brackets after its number, eg. "1 (Yes)" for taunt 1.
75. The detail pane will not show chat sent before the game started.

## Missing values

76. Any value that cannot be determined from a recording will be shown as "N/A".

## Averages panel

77. The averages panel will be shown only while two or more recordings are held.
78. The averages panel will show the mean length of the games held.
79. Players will be recognised across recordings by their profile ID.
80. AI players will be left out of every average.
81. Every player who occurs in every recording held will be a chosen player.
82. When there is a chosen player, the averages panel will show each chosen player's mean APM.
83. When there is a chosen player, the averages panel will not show pooled APM.
84. When there is no chosen player, the averages panel will show pooled APM.
85. The averages panel will let the user pick a player who occurs in more than one recording held.
86. A player the user picks will be a chosen player.
87. The averages panel will show each chosen player's win rate.
88. A win rate will leave out the recordings that have no recorded winner.

## Export

89. "Export recordings" will save a CSV file with one row for each recording held.
90. "Export players" will save a CSV file with one row for each player in each recording held.
91. Each export will show a Save As dialog for choosing where to save the file.
92. An exported CSV file will separate values with commas.
93. An exported CSV file will be encoded in UTF-8 with a byte order mark.

## Fetching recordings

94. The "File" menu will have an item "Fetch by profile ID".
95. "Fetch by profile ID" will show a window with a field for a profile ID and a "Fetch" button.
96. When "Ranked 1v1" is chosen, "Fetch" will fetch the recordings of the latest ranked 1v1 Random Map matches in the
    match list of the profile ID entered, as many as the number of matches to fetch.
97. The matches fetched will include matches that have no recorded winner.
98. When the player of the profile ID saved no recording of a match, the application will fetch one saved by another
    player of that match.
99. When no recording of a match can be fetched, the application will show a message that names the match ID.
100. Recordings fetched will replace or be added to those held, as the setting of Requirement 12 chooses.
101. While recordings are being fetched, the application will show the progress as "Fetching n/m".
102. The application will respond to the user while recordings are being fetched.
103. When the match list cannot be read, the application will show a message that says why.
104. When the match list of the profile ID is empty, the application will show a message that says so.
105. The application will save each recording fetched in a folder "downloads" beside the application's program file.

## Footer bar

106. The window will have a footer bar along its bottom edge.
107. The footer bar will show the number of rows in the recording list, as "n matches", such as "12 matches".
108. When the recording list has one row, the footer bar will show "1 match".

## Ticked recordings

109. The recording list will have a column of checkboxes, furthest to the left.
110. Clicking an unticked checkbox will tick it.
111. Clicking a ticked checkbox will untick it.
112. The window will have a "Remove selected" button above the recording list.
113. "Remove selected" will remove every recording whose checkbox is ticked.
114. "Remove selected" will be disabled while no checkbox is ticked.

## Where to open from

115. "Open" will show a choice of "Local", "Previous downloads" and "Explore...", before any file dialog.
116. "Local" will show the file dialog in the savegame folder.
117. The savegame folder will be the folder "savegame" in a folder under
     "%USERPROFILE%\Games\Age of Empires 2 DE\".
118. When no savegame folder can be found, "Local" will show the message "savegame folder cannot be found".
119. The message of Requirement 118 will have the buttons "Explore..." and "Cancel".
120. "Explore..." in the message of Requirement 118 will show the file dialog.
121. "Cancel" in the message of Requirement 118 will close the message without showing a file dialog.
122. "Previous downloads" will show the file dialog in the folder "downloads" of Requirement 105.
123. "Explore..." will show the file dialog where Windows last left it.

## Selected player

124. Clicking a player in the detail pane's player table will make that player the selected player.
125. The application will show the selected player's name.
126. The application will show the selected player's profile ID.
127. The application will show the selected player's Steam ID.
128. When the selected player's Steam ID cannot be found, the application will show "N/A" in its place.

## Number of matches to fetch

129. The "Fetch by profile ID" window will have a number of matches to fetch.
130. The number of matches to fetch will be 50 when no number has been saved.
131. The application will keep the number of matches to fetch between runs.
132. The number of matches to fetch will be at least 1.
133. The number of matches to fetch will be at most 100.
134. A number typed below 1 will be set to 1.
135. A number typed above 100 will be set to 100.
136. The window will have a field in which the number of matches to fetch can be typed.
137. The window will have a "+" button that raises the number of matches to fetch by 1.
138. The window will have a "-" button that lowers the number of matches to fetch by 1.
139. The window will have a slider that sets the number of matches to fetch.

## Win streak

140. The "Fetch by profile ID" window will have a "Current win streak" button.
141. The current win streak will be the number of the profile ID's latest ranked 1v1 wins that ageofempires.com shows
     as its current win streak.
142. "Current win streak" will fetch the recordings of every ranked 1v1 Random Map match of the profile ID that
     started from the oldest to the newest win of the current win streak.
143. When the profile ID has no current win streak, "Current win streak" will show a message that the profile ID is
     not on a win streak, so that fetching by win streak is unavailable.
144. Recordings fetched by "Current win streak" will be held even beyond the limit of Requirement 6.
145. When a match that the profile ID's player lost started within the win streak fetched, the application will show a
     message that names the match ID.
146. The message of Requirement 145 will ask the user to check the win streak on ageofempires.com.
147. When a match that the profile ID's player lost started within the win streak fetched, "Current win streak" will
     still fetch every match of the win streak.

## Too many requests

148. When a server answers a fetch with HTTP status 429, the application will stop fetching.
149. When fetching stops for HTTP status 429, the application will show a message that says the server received too
     many requests.
150. When fetching stops for HTTP status 429, the application will hold the recordings fetched before it, as the
     setting of Requirement 12 chooses.
151. The message of Requirement 149 will name the match ID of each match not fetched.

## Player card

152. The window will have a player card above the recording list, to the right of the averages panel.
153. The player card will show the selected player's name.
154. The player card will show the selected player's profile ID.
155. The player card will show the selected player's Steam ID.
156. When there is no selected player, the player card will show "No player selected".
157. The selected player will stay selected when another recording is selected.
158. When recordings have been fetched by profile ID, the player of that profile ID will be the selected player.
159. The name of a player made the selected player by a fetch will be the name that ageofempires.com shows for the
     profile ID.
160. When ageofempires.com shows no name for the profile ID, the player card will show "N/A" as the name.

## Winner

161. The detail pane will show "Winner" after "Ranked".
162. When the recorded winner is a team of one player, "Winner" will show that player's name.
163. When the recorded winner is a team of more than one player, "Winner" will show "Team n", where n is the team's
     number in the detail pane's player table.
164. When a recording has no recorded winner, "Winner" will show "N/A".

## Report player

165. The window will have a "Report player" button to the right of the player card.
166. "Report player" will be disabled while there is no selected player with a profile ID.
167. (RESCINDED. Replaced by REQ-584.)
168. The window will have a "Make report" button.
169. A report will include only recordings held in which the selected player played.
170. A report for "Elo deflation" will include only ranked matches.
171. A report for "Elo deflation" will include only matches whose length is under 00:10:00.
172. A report for "Elo deflation" will include only matches that the selected player lost.
173. A report for "Disconnect abuse" will include only matches that have no recorded winner.
174. When no match is included, "Make report" will show the message "no violating matches found".
175. When no match is included, "Make report" will make no report.
176. "Make report" will make a folder in a folder "reports" beside the application's program file, named after the
     selected player's name and profile ID, such as "Hera 8908806".
177. When the selected player's name is not known, the folder will be named after the profile ID alone.
178. A character that Windows does not allow in a folder name will be replaced by "_" in the folder's name.
179. The folder will hold a text file "report.txt".
180. The first line of "report.txt" will be "Subject: " followed by the choice of Requirement 167, save for a report
     for "Custom". This requirement provides exception for requirement 607.
181. The body of "report.txt" will start with "Reporting player name (profile ID n, Steam ID s)." with the selected
     player's name, profile ID and Steam ID.
182. After the line of Requirement 181, "report.txt" will have one line for each match included.
183. Each line of Requirement 182 will be the date and time the match was played, as YYYY-MM-DD hh:mm:ss UTC.
184. The lines of Requirement 182 will be in the order the matches were played, the oldest first.
185. The folder will hold a zip file "replay_files.zip" that holds the recording of each match included.
186. When the folder already exists, "Make report" will replace the files of Requirements 179 and 185 in it.
187. When the report is made, the application will open its folder in the Windows file manager.
188. When the report is made, the application will open
     https://support.ageofempires.com/hc/en-us/requests/new?ticket_form_id=360001706471 in the default web browser.

     ## Fields that are not known

189. When the selected player's Steam ID is not known, the line of Requirement 181 will leave out ", Steam ID s".
190. When the selected player's name is not known, the line of Requirement 181 will leave out the name.

## The text of a report for disconnect abuse

191. When the profile ID's current win streak is known, the line of Requirement 181 for "Disconnect abuse" will go on
     with: ' They currently have a "win streak" of w according to
     https://www.ageofempires.com/stats/?profileId=p&game=age2&matchType=3. This "win streak" spans at least n ranked
     games with a "win rate" of 100%: w/n.'
192. In Requirement 191, w will be the current win streak and p the profile ID.
193. In Requirements 191, 194 and 195, n will be the number of matches included.
194. The line of Requirement 181 for "Disconnect abuse" will end with: ' This blatant disconnect abuse constitutes
     engaging in behaviour to purposefully undermine matches and goes against the spirit of the game. This is counter
     to World's Edge's code of conduct.'
195. After a blank line, "report.txt" for "Disconnect abuse" will go on with 'The following n matches are disconnects
     within the span of the "win streak". You can find their replay files in replay_files.zip.' when the current
     win streak is known.
196. When the current win streak is not known, the text of Requirement 195 will leave out ' within the span of the
     "win streak"'.
197. When the current win streak is known, a report for "Disconnect abuse" will include only matches that started
     from the oldest to the newest win of the current win streak.
198. The current win streak of a profile ID will be the one that "Current win streak" read last for the profile ID
     since the application was started.
199. A report will ask no server for the current win streak.

## The line of each match

200. After a blank line, "report.txt" for "Disconnect abuse" will have one line for each match included, as "Match:
     i, Date: YYYY-MM-DD, Time: hh:mm:ss UTC, Replay: f", with the match ID, the date and time the match was played,
     and the recording's file name.
201. The match ID will be the number in a recording's file name of the form "AgeIIDE_Replay_i.aoe2record".
202. When a recording's file name holds no match ID, the line of Requirement 200 will leave out "Match: i, ".
203. "report.txt" will show no field as "N/A".

## Dismissing messages

204. While the window shows an error message, it will have a "Dismiss errors" button.
205. "Dismiss errors" will remove every error message the window shows.
206. "Dismiss errors" will also remove the warning of Requirement 8 that names the recordings skipped.

## The subject and the body

207. When the report is made, the report window will show a text field "Subject" holding the choice of Requirement
     167 and 608.
208. When the report is made, the report window will show a text field "Body" holding the text of Requirements 181 to
     203.
209. The user will be able to edit the text of "Subject".
210. The user will be able to edit the text of "Body".
211. The report window will have a "Copy" button beside "Subject".
212. The report window will have a "Copy" button beside "Body".
213. "Copy" beside "Subject" will copy the text of "Subject" to the clipboard.
214. "Copy" beside "Body" will copy the text of "Body" to the clipboard.

## Replay files in parts

215. The folder will hold zip files that together hold the recording of each match included.
216. (RESCINDED.)
217. The recordings will be put in the zip files in the order the matches were played, the oldest first.
218. When there is more than one zip file, they will be named "replay_files_1.zip", "replay_files_2.zip", and so on,
     in that order.

219. "Make report" will remove from the folder every zip file that an earlier report made and this one does not.

## More than five zip files

220. When a report makes more than 5 zip files, the report window will show the warning "The support form takes at
     most 5 attachments; this report has n zip files.", with n the number of zip files.

## Edits

221. An edit of "Subject" or "Body" will be kept until the next report is made or the report window is closed.
222. The application will save no edit of "Subject" or "Body".

## Replay files in parts

223. When there is one zip file, it will be named "replay_files.zip".
224. When there are more than one zip file, the text of Requirement 195 will name them "replay_files_1.zip",
     "replay_files_2.zip", and so on, in place of "replay_files.zip".

## The report window

225. The report window will open centred in the application's window.
226. The user will be able to resize the report window.
227. (RESCINDED.)

## The player of a fetch that fails

228. When a fetch by profile ID fails, the player of that profile ID will be the selected player.

## Zip files of at most 50 MB

229. No zip file of Requirement 215 will be larger than 50 000 000 bytes.
230. A new zip file will be started only when the next recording would make the zip file larger than 50 000 000
     bytes.

## Resizing and moving the report window

231. While the user resizes the report window by a corner, that corner will stay under the pointer.
232. While the user resizes the report window by a corner, the opposite corner will stay where it was.
233. The user will be able to move the report window outside the application's window.

## Waiting

234. Whenever the user has to wait for the application, the application will show a message saying what it is
     doing.
235. While the selected player's Steam ID is being looked up, the report window will show "Looking up the Steam
     ID..." beside "Make report".

## The progress of a report

236. When the user clicks "Make report", the application will show a progress window.
237. The progress window will show the line "Finding violating matches...".
238. The progress window will show the line "Aggregating zip files of replays...".
239. The progress window will show the line "Generating report draft...".
240. The progress window will show its lines in the order of Requirements 237 to 239.
241. When the matches included in the report are chosen, the "..." of "Finding violating matches..." will be
     replaced by a green checkmark.
242. When the zip files of Requirement 215 are written, the "..." of "Aggregating zip files of replays..." will be
     replaced by a green checkmark.
243. When "Subject" and "Body" are filled in, the "..." of "Generating report draft..." will be replaced by a green
     checkmark.

## Waiting for a fetch

244. While the match list of a fetch by profile ID is read, the application will show "Reading the match list...".
245. While the win streak of a fetch by profile ID is read, the application will show "Reading the win streak...".
246. Beside each message of Requirement 234, the application will show a spinner.

## Where fetched recordings are saved

247. The Options window will have a setting "Save fetched recordings in".
248. The setting of Requirement 247 will offer the choices "Local", "Downloads" and "Custom".
249. With "Downloads", the application will save each recording fetched in a folder "downloads" beside the
     application's program file.
250. With "Local", the application will save each recording fetched in the savegame folder of Requirement 117.
251. With "Custom", the application will save each recording fetched in the folder the user chose for "Custom".
252. Choosing "Custom" will show the Windows folder dialog for choosing its folder.
253. When the folder dialog of Requirement 252 is closed without a folder, the setting will keep its earlier choice.
254. The Options window will show the folder chosen for "Custom".
255. The setting of Requirement 247 will be "Downloads" when no setting has been saved.
256. When "Local" is set and no savegame folder can be found, a fetch will show the message "savegame folder cannot be
     found".
257. When "Local" is set and no savegame folder can be found, a fetch will fetch no recording.

## Too few violating matches

258. When 1 to 4 matches are included, "Make report" will show the message "not enough data".
259. When 1 to 4 matches are included, "Make report" will make no report.

## The player card cleared

260. When recordings are opened, by drop or by "Open", there will be no selected player.
261. When "Clear" is chosen, there will be no selected player.
262. When a fetch by profile ID starts, there will be no selected player.

## Waiting and retrying after too many requests

263. The Options window will have a checkbox "Automatically wait and retry fetch for remaining recordings after HTTP
     429".
264. The checkbox of Requirement 263 will be ticked when no setting has been saved.
265. While the checkbox of Requirement 263 is ticked, after a server answers a request of a fetch with HTTP status 429,
     the application will wait and then make that request again.
266. Requirement 265 will apply to the requests for recordings, for the match list and for the win streak alike.
267. The wait of Requirement 265 will last the number of seconds the answer's "Retry-After" header gives.
268. When the "Retry-After" header gives a date, the wait of Requirement 265 will last until that date.
269. When the answer has no "Retry-After" header, the wait of Requirement 265 will last 60 seconds.
270. During the wait of Requirement 265, the application will show "Retrying in n seconds...", with n the seconds
     left of the wait.
271. While fetching, the application will show a button "Cancel Fetch".
272. "Cancel Fetch" will stop the fetch.
273. When "Cancel Fetch" stops the fetch, the application will hold the recordings fetched before it, as the setting
     of Requirement 12 chooses.
274. When the first request after a wait of Requirement 265 is answered with HTTP status 429, the application will
     stop fetching.
275. While the checkbox of Requirement 263 is ticked, Requirements 148 to 151 will hold only for the stop of
     Requirement 274.
276. When the "Retry-After" header of the answer that stopped fetching gave a date, the message of Requirement 149 will
     show that date and time as YYYY-MM-DD hh:mm:ss followed by "UTC".
277. When the "Retry-After" header of the answer that stopped fetching gave a number of seconds, the message of
     Requirement 149 will show the date and time that many seconds after the answer, as YYYY-MM-DD hh:mm:ss followed
     by "UTC".

## Help

278. The menu bar will have a "Help" menu after the "Options" item.
279. The "Help" menu will have the items "Support", "Donate" and "About".
280. "Support" will show a window with the text "If you have any questions or feedback regarding AoE2 Rec Parser, you
     can reach out at nordenbrink.fi/contact. You can also DM hjoerleif on Discord."
281. "nordenbrink.fi/contact" in the text of Requirement 280 will be a link that opens https://nordenbrink.fi/contact
     in the default web browser.
282. The window of "Support" will have the title "Support".
283. The window of "Support" will have a button that closes it.
284. "Donate" will open https://ko-fi.com/hjoerleif in the default web browser.
285. "About" will show a window with the line "AoE2 Rec Parser, version [VERSION]" where version is current version number.
286. The window of "About" will show the line 'Created by Carl Nordenbrink, alias "Hjörleif".'.
287. The window of "About" will show the line 'Age of Empires II © Microsoft Corporation. AoE2 Rec Parser was created
     under Microsoft's "Game Content Usage Rules" using assets from Age of Empires II: Definitive Edition, and it is
     not endorsed by or affiliated with Microsoft.'.
288. The lines of Requirements 285 to 287 will be shown in that order.
289. "Game Content Usage Rules" in the line of Requirement 287 will be a link that opens
     https://www.xbox.com/en-US/developers/rules in the default web browser.
290. The version of Requirement 285 will be the version of the application's program file.
291. The window of "About" will have the title "About".
292. The window of "About" will have a button that closes it.

## The icon

293. The application's program file will have the icon "aoe2-rec-parser.ico".
294. The application's window will show the icon "aoe2-rec-parser.ico" in its title bar.
295. The application's window will show the icon "aoe2-rec-parser.ico" in the taskbar.
296. The report window will show the icon "aoe2-rec-parser.ico" in its title bar.

## External links

297. Every menu item, button or link that opens a page in the default web browser will show the icon "external.ico"
     right after its text.
     
## About: the source and thanks

298. The window of "About" will show the line "AoE2 Rec Parser is free and open source software:
     https://github.com/cnordenb/aoe2-rec-parser".
299. "https://github.com/cnordenb/aoe2-rec-parser" in the line of Requirement 298 will be a link that opens that
     address in the default web browser.
300. The window of "About" will show the line "Special thanks to happyleavesaoc for aoc-mgz and to Dennis Keil for
     the aoe2companion API."
301. The lines of Requirements 298 and 300 will be shown after the line of Requirement 287, in that order.
302. "aoc-mgz" in the line of Requirement 300 will be a link that opens https://github.com/happyleavesaoc/aoc-mgz in
     the default web browser.

## The kind of matches to fetch

303. The "Fetch by profile ID" window will have the radio buttons "Any" and "Ranked 1v1".
304. The radio buttons of Requirement 303 will stand to the right of the "Current win streak" button, on its row.
305. "Ranked 1v1" will be chosen when no choice has been saved.
306. The application will keep the choice of Requirement 303 between runs, in the file that keeps the number of
     matches to fetch.
307. When "Any" is chosen, "Fetch" will fetch the recordings of the latest publicly available matches of every kind in
     the match list of the profile ID entered, as many as the number of matches to fetch.
308. The choice of Requirement 303 will not change which matches "Current win streak" fetches.
309. When "Any" is chosen and the match list of the profile ID is empty, the message of Requirement 104 will say that
     the profile ID has no matches.

## Tooltips on buttons

A button is what performs an action when clicked, such as "Fetch"; what only opens a menu, such as "File" or "Open",
is not one.

310. A button will have a tooltip when the mouse cursor hovers over it.
311. A tooltip will be a simple sentence starting with a verb in imperative.

## Reports of ranked matches, and the custom report

312. A report for "Disconnect abuse" will include only ranked matches.
313. A report for "Custom" will include only the ticked recordings.
314. After the line of Requirement 181 and a blank line, "report.txt" for "Custom" will go on with "The following
     concerned matches are attached in z.", with z the names of the zip files as Requirement 224 gives them.
315. After a blank line, "report.txt" for "Custom" will have one line for each match included, as Requirement 200
     gives it.
316. Requirements 258 and 259 will not apply to a report for "Custom".
317. When no ticked recording has the selected player, "Make report" for "Custom" will show the message "no ticked
     matches with the selected player".
318. For a report for "Custom", the first line of "report.txt" will be "Subject: " with nothing after it.
319. For a report for "Custom", the text field "Subject" of Requirement 207 will be empty.

## Tooltips on the choices of a report

320. "Elo deflation" in the report window will have the tooltip "Report the ranked matches shorter than 10 minutes
     that the reported player lost."
321. "Disconnect abuse" in the report window will have the tooltip "Report every ranked match found with no recorded
     winner in which the reported player played."
322. "Custom" in the report window will have the tooltip "Report the ticked matches in which the reported player
     played."

## The match fetch delay

323. The Options window will have a checkbox "Wait between each match fetch".
324. The checkbox of Requirement 323 will be unticked when no setting has been saved.
325. The checkbox of Requirement 323 will stand directly after the checkbox of Requirement 263.
326. While the checkbox of Requirement 323 is ticked, the Options window will show a slider that sets the match fetch
     delay.
327. While the checkbox of Requirement 323 is unticked, the Options window will not show the slider of Requirement 326.
328. The slider of Requirement 326 will stand directly after the checkbox of Requirement 323.
329. The match fetch delay will be at least 1 second.
330. The match fetch delay will be at most 5 seconds.
331. The match fetch delay will be a whole number of seconds.
332. The match fetch delay will be 1 second when no delay has been saved.
333. The slider of Requirement 326 will show the match fetch delay followed by "seconds".
334. While the checkbox of Requirement 323 is ticked, a fetch will wait the match fetch delay after its last request
     for one match and before its first request for the next.
335. Requirement 334 will apply to "Fetch" and to "Current win streak" alike.
336. When a fetch waited as Requirement 265 says for a match, it will not wait the match fetch delay before the next
     match.
337. During the match fetch delay, the application will show the progress of Requirement 101.
338. When the checkbox of Requirement 323 is changed during a fetch, the change will hold from that fetch's next match.
339. When the match fetch delay is changed during a fetch, the change will hold from that fetch's next match.

## Recordings shown as they are fetched

340. A recording fetched will be shown in the recording list as soon as it is fetched.
341. When the setting of Requirement 12 is "replace", the recordings held before a fetch will be removed when the
     first recording of the fetch is shown.
342. When a fetch fetches no recording, the application will keep the recordings it held before the fetch.
343. The player of Requirement 158 will become the selected player when the first recording of the fetch is shown.
344. A recording shown during a fetch will stand in the recording list where the sort of the recording list puts it.
345. The message of Requirement 99 will be shown when the fetch ends.
## The "Has chats" column

346. The recording list will have a column "Has chats".
347. "Has chats" will stand directly after "Drop/Disconnect".
348. "Has chats" will be "Yes" for a recording that has at least one chat message of Requirement 70.
349. "Has chats" will be "No" for a recording that has no chat message of Requirement 70.
350. A "Yes" of Requirement 348 will stand directly after the icon `chat_on_normal.png`.
351. A "No" of Requirement 349 will stand directly after the icon `chat_off_normal.png`.
352. "Export recordings" will give each recording's "Has chats" as "Yes" or "No".

## Columns of the selected player

353. While a player is selected, the recording list will have a column "Outcome".
354. While a player is selected, the recording list will have a column "APM".
355. While no player is selected, the recording list will not have the column "Outcome".
356. While no player is selected, the recording list will not have the column "APM".
357. "Outcome" will stand directly after "Has chats".
358. "APM" will stand directly after "Outcome".
359. "Outcome" will be "Victory" for a recording that the selected player won.
360. "Outcome" will be "Defeat" for a recording that the selected player lost.
361. "Outcome" will be "N/A" for a recording in which the selected player neither won nor lost.
362. A "Victory" of Requirement 359 will stand directly after the icon `winner.png`.
363. A "Defeat" of Requirement 360 will stand directly after the icon `defeated.png`.
364. An "N/A" of Requirement 361 will stand directly after the icon `not_available.png`.
365. "APM" will show the APM of Requirement 67 that the selected player has in that recording.
366. "APM" will be empty for a recording that the selected player did not play in.

## Recordings of every patch

367. The application will load a recording saved by any patch of Age of Empires II: Definitive Edition.
368. "Date played" will be "N/A" for a recording that holds no date played.

## The "Game version" column

369. The recording list will have a column "Game version".
370. "Game version" will show the number of the game's build that saved the recording, such as "145651".
371. "Game version" will stand directly after "Date played".

## Tabs of the Options window

372. The Options window will have a tab "Downloads".
373. The Options window will have a tab "Table".
374. "Downloads" will be the tab shown when the Options window is opened.
375. Every setting that the Options window had before it had tabs will stand in the "Downloads" tab.
376. The "Table" tab will have one checkbox for each column of the recording list that has a heading.
377. Each checkbox of Requirement 376 will be labelled with its column's heading.
378. The recording list will show a column of Requirement 376 only while its checkbox is ticked.
379. Each checkbox of Requirement 376 will be ticked when no setting has been saved.

## Team formats with a name

380. The team format will be "Free for all" for a game of more than two teams in which every team has one player.
381. The team format will be "Open diplomacy" for a game whose teams are not locked.
382. Requirement 381 will hold before Requirement 380 and before Requirement 44.

## Icons of "Drop/Disconnect" and "Ranked"

383. In the recording list, a "No" of "Drop/Disconnect" will stand directly after the icon `connect_good.png`.
384. In the recording list, a "Yes" of "Drop/Disconnect" will stand directly after the icon `connect_very_slow.png`.
385. In the recording list, a "Ranked" of "Ranked" will stand directly after the icon `game_ranked.png`.
386. In the recording list, an "Unranked" of "Ranked" will stand directly after the icon `game_unranked.png`.

## Icons of maps and civilisations

387. In the recording list, a map's name will stand directly after the picture of that map in `assets/maps/`.
388. In the detail pane, the map's name will stand directly after the picture of that map in `assets/maps/`.
389. In the player table, a civilisation's name will stand directly after the picture of that civilisation in
     `assets/civs/`.
390. A map that has no picture in `assets/maps/` will be shown by its name alone.
391. A civilisation that has no picture in `assets/civs/` will be shown by its name alone.

## Headers of the Options window

392. The "Downloads" tab will have a header "Respecting API rate limits".
393. The checkbox of Requirement 263 will stand under the header of Requirement 392.
394. The checkbox of Requirement 323 will stand under the header of Requirement 392.
395. The "Table" tab will have a header "Columns".
396. The checkboxes of Requirement 376 will stand under the header of Requirement 395.
397. The checkboxes of Requirement 376 will stand in two columns.
398. The "Table" tab will have a header "Display".
399. Under the header of Requirement 398 there will be a drop-down menu with the choices "Icons & labels", "Icons"
     and "Labels".
400. The choice of Requirement 399 will be "Icons & labels" when no setting has been saved.
401. With "Icons & labels", a value that has an icon will be shown as its icon followed by its label.
402. With "Icons", a value that has an icon will be shown as its icon alone.
403. With "Labels", a value that has an icon will be shown as its label alone.
404. A value that has no icon will be shown as its label, whatever the choice of Requirement 399.

## The "Civilisation" column

405. While a player is selected, the recording list will have a column "Civilisation".
406. While no player is selected, the recording list will not have the column "Civilisation".
407. "Civilisation" will stand directly after "APM".
408. "Civilisation" will show the civilisation that the selected player played in that recording.
409. "Civilisation" will be empty for a recording that the selected player did not play in.
410. A civilisation of Requirement 408 will stand directly after the picture of that civilisation in `assets/civs/`.

## The order and width of columns

411. Dragging a column's heading in the recording list will move that column to where the heading is dropped.
412. Dragging the right border of a column in the recording list will change that column's width.
413. The application will keep the order of the columns between runs.
414. The application will keep the widths of the columns between runs.
415. The content of each cell of the recording list will stand at the left of its cell.

## Browsing the recording list with the arrow keys

416. Pressing the down arrow key will select the recording directly below the selected recording in the recording
     list.
417. Pressing the up arrow key will select the recording directly above the selected recording in the recording
     list.
418. Pressing the down arrow key while the last recording of the recording list is selected will keep it selected.
419. Pressing the up arrow key while the first recording of the recording list is selected will keep it selected.
420. Pressing the down arrow key while no recording is selected will select the first recording of the recording
     list.
421. Pressing the up arrow key while no recording is selected will select the last recording of the recording list.

## Wins and total beside a win rate

422. A win rate of Requirement 87 will be followed by the player's wins and the recordings counted, as
     "39% (39/100)".
423. The recordings counted of Requirement 422 will be the recordings that the win rate does not leave out.

## The order of "Outcome"

424. Sorting the recording list by "Outcome" will put "Victory" before "Defeat".
425. Sorting the recording list by "Outcome" will put "Defeat" before "N/A".

## APM of a short game

426. The APM of Requirement 67 will be "N/A" for a recording shorter than 00:00:10.
427. The "APM" of Requirement 365 will be "N/A" for a recording shorter than 00:00:10.

## The icon of "Report player"

428. The "Report player" button will show the icon `report_player_normal.png`.
429. While the pointer is over it, the "Report player" button will show the icon `report_player_hover.png` instead.
430. While it is pressed, the "Report player" button will show the icon `report_player_active.png` instead.

## Ticking recordings by a value

431. Clicking a value of a column of the recording list while Shift is held will tick every recording that has that
     value in that column.
432. The click of Requirement 431 will untick every other recording.
433. Clicking a value of a column of the recording list while Ctrl is held will tick every recording that does not
     have that value in that column.
434. The click of Requirement 433 will untick every recording that has that value in that column.
435. Clicking a value of a column of the recording list while Ctrl and Shift are held will tick every recording
     that has that value in that column.
436. The click of Requirement 435 will leave every other recording ticked or unticked as it was.

## The search bar

437. The window will have a search bar directly below the player card.
438. While the search bar holds a text, the recording list will show only the recordings that match that text.
439. While the search bar is empty, the recording list will show every recording held.
440. A recording will match a text that is part of the name of one of its players.
441. A recording will match a text that is part of the name of its map.
442. A recording will match a text that is part of the name of the civilisation of one of its players.
443. A recording will match a text that is part of the text of one of its chat messages.
444. A recording will match a text that is part of its game version.
445. A match of Requirements 440 to 444, 446 and 447 will take no account of upper and lower case.
446. A recording will match a text that is part of its game type.
447. A recording will match a text that is part of its team format.
448. A text of several words will match a recording that every one of its words matches.
449. A recording that the search bar hides will stay held.
450. While the search bar holds a text, the footer bar will show the number of recordings shown and the number
     held, as "2/71 matches".
451. While the search bar holds a text, the averages panel will show averages over the recordings shown only.
452. When the search bar hides the selected recording, no recording will be selected.
453. The arrow keys of Requirements 416 to 421 will pass over the recordings that the search bar hides.
454. While the search bar is empty, it will show the hint "Search".
455. "Remove selected" will remove a ticked recording that the search bar hides.
456. "Export recordings" will give a recording that the search bar hides.
457. "Export players" will give the players of a recording that the search bar hides.
458. A report for "Custom" will include a ticked recording that the search bar hides.
459. When one recording is held, the footer bar of Requirement 450 will show "1/1 match".

## The "Global" tab: time

460. The Options window will have a tab "Global".
461. The "Global" tab will have a header "Time".
462. Under the header "Time" there will be the radio buttons "24 hours" and "12 hours".
463. "24 hours" will be chosen when no setting has been saved.
464. With "24 hours", a time of day will be shown from 00:00:00 to 23:59:59.
465. With "12 hours", a time of day will be shown from 12:00:00 AM to 11:59:59 PM, as "03:07:09 PM".
466. Under the header "Time" there will be a drop-down menu "Time zone".
467. The first choice of "Time zone" will be "UTC".
468. The second choice of "Time zone" will be "Local".
469. After "Local", the choices of "Time zone" will be the whole hours from "UTC -12" to "UTC +12", in that order.
470. A choice of Requirement 469 that has a commonly known name will be followed by that name in brackets, as
     "UTC +2 (EET)".
471. "UTC" will be chosen when no setting has been saved.
472. A date played will be shown in the time zone chosen.
473. With "Local", the time zone will be that of the user's computer.
474. Under the header "Time" there will be a drop-down menu "Date".
475. The first choice of "Date" will be "YYYY-MM-DD".
476. After "YYYY-MM-DD", the choices of "Date" will be "DD/MM/YYYY", "MM/DD/YYYY" and "DD.MM.YYYY".
477. "YYYY-MM-DD" will be chosen when no setting has been saved.
478. A date played will be shown in the form chosen in "Date".

## The "Global" tab: labels

479. The "Global" tab will have a header "UI".
480. Under the header "UI" there will be the radio buttons "Brief" and "Verbose", after the text "Labels".
481. "Brief" will be chosen when no setting has been saved.
482. With "Verbose", a game type will be written out, as "Random Map" for "RM".
483. With "Verbose", "APM" will be written "Actions per minute".
484. With "Verbose", the sizes of a team format will be joined by " vs ", as "1 vs 1" for "1v1".

## The "Global" tab: what was settled after the first draft

485. "Global" will stand directly before "Downloads".
486. The choices under the header "Time" will hold for a date played in the recording list.
487. The choices under the header "Time" will hold for a date played in the detail pane.
488. A CSV file will give a date played as "YYYY-MM-DD", in 24 hours and in UTC, whatever is chosen under "Time".
489. A report's text will give a date played as "YYYY-MM-DD", in 24 hours and in UTC, whatever is chosen under
     "Time".
490. A date played will be followed by the commonly known name of its time zone, as "EET".
491. A date played in a time zone without a commonly known name will be followed by its offset, as "UTC +11".
492. The commonly known names will be: -10 HST, -9 AKST, -8 PST, -7 MST, -6 CST, -5 EST, -4 AST, -3 BRT, +1 CET,
     +2 EET, +3 MSK, +4 GST, +5 PKT, +7 ICT, +8 CST, +9 JST, +10 AEST, +12 NZST.
493. The choices of Requirement 469 will not include "UTC +0".
494. Under the header "Time" there will be a checkbox "Account for daylight savings".
495. The checkbox of Requirement 494 will be ticked when no setting has been saved.
496. While the checkbox of Requirement 494 is ticked, a date played that falls in the summer time of the time zone
     chosen will be shown in that summer time.
497. While the checkbox of Requirement 494 is unticked, a date played will be shown in the standard time of the
     time zone chosen.
498. With "Verbose", "N/A" will be written "Not available".
499. The choice of Requirement 480 will not change a CSV file.
500. The choice of Requirement 480 will not change a report's text.

## The "Global" tab: daylight saving time

501. The summer time of CET and of EET will run from 01:00 UTC on the last Sunday of March to 01:00 UTC on the last
     Sunday of October.
502. The summer time of AKST, PST, MST, CST of UTC -6, EST and AST will run from 02:00 standard time on the second
     Sunday of March to 02:00 summer time on the first Sunday of November.
503. The summer time of AEST will run from 02:00 standard time on the first Sunday of October to 03:00 summer time
     on the first Sunday of April.
504. The summer time of NZST will run from 02:00 standard time on the last Sunday of September to 03:00 summer time
     on the first Sunday of April.
505. A choice of "Time zone" that Requirements 501 to 504 do not name will have no summer time, save "Local".
506. A date played shown in summer time will be followed by the summer name of its time zone: AKDT, PDT, MDT, CDT,
     EDT, ADT, CEST, EEST, AEDT or NZDT.
507. With "Local", while the checkbox of Requirement 494 is ticked, a date played will be shown in the time of the
     user's computer, its summer time included.
508. With "Local", while the checkbox of Requirement 494 is unticked, a date played will be shown in the standard
     time of the user's computer.
509. With "Local", a date played will be followed by the name that Requirements 492 and 506 give its offset.
510. The checkbox of Requirement 494 will be disabled while the time zone chosen has no summer time.

## The "Global" tab: seconds

511. Under the header "Time" there will be a checkbox "Show seconds".
512. The checkbox of Requirement 511 will be ticked when no setting has been saved.
513. While the checkbox of Requirement 511 is unticked, the time of day of a date played will be shown without its
     seconds, cut off and not rounded, as "12:28 UTC" for "12:28:56 UTC".
514. The checkbox of Requirement 511 will not change how a game length is shown.
515. No choice under the header "Time" will change how a game length is shown.
516. No choice under the header "Time" will change how the time of a chat message is shown.

## Winning cheat codes

517. In a match with cheats enabled, a player who typed the cheat code "i r winner" will have the outcome "Won".
518. In a match with cheats enabled, when a player typed the cheat code "i r winner", every player of another team
     will have the outcome "Lost".
519. In a match with cheats enabled, a player who typed the cheat code "black death" will have the outcome "Won".
520. In a match with cheats enabled, when a player typed the cheat code "black death", every player of another
     team will have the outcome "Lost".
547. In a match without cheats enabled, a cheat code will not decide any player's outcome.

## The outcome from ageofempires.com

521. When ageofempires.com gives a result for the match of a recording, each player's outcome will be the result
     that ageofempires.com gives for that player.
522. When ageofempires.com gives no result for the match of a recording, each player's outcome will be decided
     from the resignations in the recording.
523. The match of a recording fetched will be the match that was fetched.
524. The match of a recording opened from a file named "AgeIIDE_Replay_" and a number will be the match of that
     number.

## "Export raw text"

525. The "File" menu will have the item "Export raw text".
526. "Export raw text" will stand directly after "Export players".
527. "Export raw text" will be disabled while no recording is selected.
528. "Export raw text" will save a text file of the selected recording.
529. The file dialog of "Export raw text" will propose the recording's file name with the ending ".txt".
530. The text file will start with a part headed "Header".
531. The part "Header" will give each row of the detail pane's match data, one a line.
532. The part "Header" will give each player of the player table, one a line.
533. The part "Header" will say that the rest of the header is left out.
534. After the part "Header", the text file will have a part headed "Body".
535. The part "Body" will give every operation of the recording's body, one a line, in the order of the file.
536. Each line of an operation will start with the game time of the operation, as hours, minutes, seconds and
     milliseconds. This is can be overridden by REQ-694 and REQ-695.
537. Each line of an operation will name the kind of the operation: action, sync, view lock, chat or postgame
     block. This is can be overridden by REQ-694 and REQ-695.
538. The line of an action will give the name of the player who gave it.
539. The line of an action will give the name of the action's kind when the kind is known.
540. The line of an action will give the number of the action's kind when the kind is not known.
541. The line of an action will give the action's bytes as hexadecimal numbers separated by spaces.
542. The line of a cheat code will give the cheat code's text when its cheat number is known.
543. The line of a sync will give the milliseconds by which it moves the game's clock on.
544. The line of a chat will give the text of the chat.
545. The line of a view lock will give its bytes as hexadecimal numbers separated by spaces.
546. The line of the postgame block will give its bytes as hexadecimal numbers separated by spaces.

## The game length filter

548. The window will have a button "Filter" directly to the right of the search bar.
549. The button "Filter" will open a window titled "Filter".
550. The "Filter" window will have a header "Game length".
551. Under the header "Game length" there will be a slider with two knobs.
552. The left knob of the slider will set the minimum game length.
553. The right knob of the slider will set the maximum game length.
554. The left end of the slider will stand for the game length 00:00:00.
555. The right end of the slider will stand for the game length 100:00:00.
556. Directly to the left of the slider there will be a text field that shows the minimum game length.
557. Directly to the right of the slider there will be a text field that shows the maximum game length.
558. A game length typed in the text field of Requirement 556 will become the minimum game length.
559. A game length typed in the text field of Requirement 557 will become the maximum game length.
560. The text fields of Requirements 556 and 557 will show a game length as hours, minutes and seconds, as
     "00:00:00".
561. The minimum game length will be 00:00:00 when the application starts.
562. The maximum game length will be 100:00:00 when the application starts.
563. The recording list will not show a recording whose game length is shorter than the minimum game length.
564. The recording list will not show a recording whose game length is longer than the maximum game length.
565. A recording that the game length filter hides will stay held.

## "Drop/Disconnect" by ageofempires.com

566. "Drop/Disconnect" will be "Yes" for a recording whose match ageofempires.com answers with HTTP 204 and no
     content.
567. "Drop/Disconnect" will be "No" for a recording whose match ageofempires.com answers with HTTP 200 and a
     result, "Win" or "Loss".
568. "Drop/Disconnect" will be "N/A" for a recording whose match ageofempires.com answers with HTTP 200 and the
     text "null".
569. "Drop/Disconnect" will be "N/A" for a recording that names no match.
570. "Drop/Disconnect" will be "N/A" for a recording whose match ageofempires.com gives no answer or another
     answer for.
571. A report for "Disconnect abuse" will include only matches whose "Drop/Disconnect" is "Yes".

Requirements 566 to 570 would replace Requirement 32, and Requirement 571 would replace Requirement 173.

## The menu of a recording

572. Right-clicking a row of the recording list will show a menu for that row's recording.
573. The menu will have the item "Open containing folder".
574. The menu will have the item "View match in ageofempires.com".
575. The menu will have the item "View match in aoe2insights.com".
576. The menu will have the item "View match in aoe2companion.com".
577. The items of the menu will stand in the order of Requirements 573 to 576.
578. "Open containing folder" will open the folder that holds the recording's file in the Windows file manager.
579. "Open containing folder" will select the recording's file in the Windows file manager.
580. "View match in ageofempires.com" will open the match's page on ageofempires.com in the default web browser.
581. "View match in aoe2insights.com" will open the match's page on aoe2insights.com in the default web browser.
582. "View match in aoe2companion.com" will open the match's page on aoe2companion.com in the default web browser.
583. The items of Requirements 574 to 576 will be disabled for a recording that has no match ID.

## The report "Chat messages"

584. "Report player" will show a window with a choice of "Elo deflation", "Disconnect abuse", "Chat messages" and
     "Custom".
585. While "Chat messages" is chosen, the report window will show the chat messages that the selected player sent
     in the recordings held.
586. The chat messages of Requirement 585 will be grouped by match.
587. Each group of Requirement 586 will be headed by the date and time its match was played, as
     YYYY-MM-DD hh:mm:ss UTC.
588. The groups of Requirement 586 will be in the order the matches were played, the oldest first.
589. Each chat message of Requirement 585 will show the in-game time it was sent, as hh:mm:ss.
590. Each chat message of Requirement 585 will show its text.
591. Each chat message of Requirement 585 will have a checkbox.
592. The checkbox of a chat message will be unticked when the report window opens.
593. A report for "Chat messages" will include only matches that have a ticked chat message.
594. When no chat message is ticked, "Make report" for "Chat messages" will show the message "no chat messages
     ticked".
595. When no chat message is ticked, "Make report" for "Chat messages" will make no report.
596. After the line of Requirement 181 and a blank line, "report.txt" for "Chat messages" will go on with "The
     following n chat messages were sent by the reported player. You can find their replay files in
     replay_files.zip.", with n the number of chat messages ticked.
597. After a blank line, "report.txt" for "Chat messages" will have one line for each match included, as Requirement
     200 describes.
598. Under the line of its match, "report.txt" for "Chat messages" will quote each ticked chat message of that match
     on a line of its own, as 'hh:mm:ss [k] "text"', with the in-game time it was sent, k and its text.
599. Requirements 258 and 259 will not apply to a report for "Chat messages".
600. "Chat messages" in the report window will have the tooltip "Report the ticked chat messages that the reported
     player sent."

601. In Requirement 598, k will be "All", "Team" or "To" and a player's name, as the detail pane shows whether the
     chat message was sent to all, to the team or to one player.
602. Each chat message of Requirement 585 will show whether it was sent to all, to the team or to one player.
603. While "Chat messages" is chosen, the report window will also show, in their places among the chat messages of
     Requirement 585, the chat messages that other players sent in the same matches.
604. Each chat message of Requirement 603 will show its sender.
605. The chat messages of Requirement 603 will be shown in grey.
606. The chat messages of Requirement 603 will have no checkbox.
607. For a report for "Chat messages", the first line of "report.txt" will be "Subject: Inappropriate chat
     messages".
608. For a report for "Chat messages", the text field "Subject" of Requirement 207 will hold "Inappropriate chat
     messages".

## Recordings of the savegame folder loaded at startup

609. When the application starts, it will load the 100 recordings of the savegame folder that were played last.
610. The "Global" tab will have a checkbox "Open local recs on app startup".
611. The "Global" tab will have a header "Startup".
612. The header "Startup" will stand above every other header of the "Global" tab.
613. The checkbox "Open local recs on app startup" will stand under the header "Startup".
614. The checkbox "Open local recs on app startup" will be ticked when no setting has been saved.
615. While the checkbox "Open local recs on app startup" is unticked, the application will load no recording when
     it starts.
616. When no savegame folder can be found, the application will load no recording when it starts.
617. When no savegame folder can be found, the application will show no message when it starts.
618. The application will send no request to ageofempires.com for a recording loaded when it starts.

## "Check for drops"

679. The window will have a button "Check for drops".
680. "Check for drops" will ask ageofempires.com about the match of each recording held.

## Several accounts

619. When the application starts for the first time and finds more than one savegame folder, it will ask the user
     which account's savegame folder to use.
620. The question of which account to use will name each account by its player name.
678. The player name of an account will be fetched from aoe2companion.com by the Steam ID that names the
     folder of its savegame folder.
621. The savegame folder will be the savegame folder of the account the user chose.
622. The application will keep the account the user chose between runs.

## No folder "downloads"

623. "Open" will show a choice of "Local" and "Explore...", before any file dialog.
624. "Open" will not show the choice "Previous downloads".
625. The setting "Save fetched recordings in" will offer the choices "Local" and "Custom".
626. The setting "Save fetched recordings in" will not offer the choice "Downloads".
627. The setting "Save fetched recordings in" will be "Local" when no setting has been saved.
628. When the setting saved for "Save fetched recordings in" is "Downloads", the setting will be "Local".
629. The application will not create a folder "downloads" beside the application's program file.
630. The application will move no file.

## The "Match ID" column

631. The recording list will have a column "Match ID".
632. The column "Match ID" will show the number in a recording's file name of the form
     "AgeIIDE_Replay_<number>.aoe2record".
633. The column "Match ID" will show "N/A" for a recording whose file name has no such number.
634. The column "Match ID" will stand directly to the left of "Date played" when no order of the columns has been
     saved.
635. The column "Match ID" will be hidden when no setting has been saved.
636. The column "Game version" will be hidden when no setting has been saved.

## "Skip compression when possible"

637. The report window will have a checkbox "Skip compression when possible".
638. The checkbox "Skip compression when possible" will be unticked when no setting has been saved.
639. The application will keep the choice of "Skip compression when possible" between runs.
640. The checkbox "Skip compression when possible" will have the tooltip "Skip compressing matches to zip file if
     they are 5 or fewer".
641. While "Skip compression when possible" is ticked, a report of 5 or fewer matches included will hold the
     recording of each match included as a file of its own in the report's folder.
642. A recording held in the report's folder as a file of its own will keep its own file name.
643. While "Skip compression when possible" is ticked, a report of 5 or fewer matches included will hold no zip
     file, save for the zip files of recordings larger than 50 000 000 bytes.
644. While "Skip compression when possible" is ticked, a report of more than 5 matches included will hold zip
     files as it does while the checkbox is unticked.
645. For a report that holds no zip file, "report.txt" will say "You can find their replay files as attachments."
     in place of the sentence that names the zip files.
646. For a report that holds no zip file, the progress window will show the line "Aggregating files of
     replays..." in place of "Aggregating zip files of replays...".
647. "Make report" will remove from the report's folder every recording that an earlier report put there and this
     one does not.

## A recording larger than 50 MB in a report without zip files

648. While "Skip compression when possible" is ticked, a recording larger than 50 000 000 bytes of a report of 5
     or fewer matches included will be put in a zip file of its own.
649. When the zip file of a recording larger than 50 000 000 bytes is itself larger than 50 000 000 bytes, the
     report window will show the message "Warning: replay file f is larger than 50mb. It may not be possible to
     submit as attachment on ageofempires.com", with f the recording's file name.

## One row for a match

650. A recording will be a duplicate of another when both have the same date played and the same players.
651. The "Table" tab of the Options window will have a checkbox "Allow duplicate matches in the table".
652. The checkbox "Allow duplicate matches in the table" will be unticked when no setting has been saved.
660. While "Allow duplicate matches in the table" is unticked, a recording opened will take the place of a
     recording already held that it is a duplicate of.
661. While "Allow duplicate matches in the table" is ticked, the application will load a recording that is a
     duplicate of a recording already held.
664. While "Allow duplicate matches in the table" is unticked, the application will load only one of two
     recordings opened together that are duplicates of each other.
665. The application will show no message about a duplicate that is not loaded or that is replaced.
666. While "Allow duplicate matches in the table" is unticked, a recording fetched will take the place of a
     recording already held that it is a duplicate of.

## "Export raw text" in the menu of a recording

653. The menu shown by right-clicking a row of the recording list will have the item "Export raw text".
654. "Export raw text" will stand last in that menu.
655. "Export raw text" in that menu will save a text file of that row's recording.
667. The "File" menu will not have the item "Export raw text".

## "Drop/Disconnect" asked for after loading

656. The application will show a recording opened from disk in the recording list before ageofempires.com has
     answered about its match.
657. While ageofempires.com has not yet answered about a recording's match, "Drop/Disconnect" will show a spinner
     for that recording.
658. When ageofempires.com has answered about a recording's match, "Drop/Disconnect" will show "Yes", "No" or
     "N/A" for that recording, as the answer says.
659. A recording that names no match will show no spinner in "Drop/Disconnect".
668. A row whose "Drop/Disconnect" shows a spinner will be sorted as a row whose "Drop/Disconnect" is "N/A".
669. A report will take a recording whose "Drop/Disconnect" shows a spinner as one whose "Drop/Disconnect" is
     "N/A".
670. An export will write "N/A" for a "Drop/Disconnect" that shows a spinner.
677. The application will show a recording fetched in the recording list before ageofempires.com has answered
     about its match.

## The winner by the recording first

These would replace the rule built now, by which the result of ageofempires.com comes before the recording's.

671. "Winner" will be the winner that the recording holds, when the recording holds one.
672. When a recording holds no winner, the application will ask ageofempires.com for the result of its match.
673. The application will show a recording in the recording list before ageofempires.com has answered about its
     result.
674. While ageofempires.com has not yet answered about a recording's result, "Winner" will show a spinner for
     that recording.
675. While ageofempires.com has not yet answered about a recording's result, "Outcome" will show a spinner for
     that recording.
676. When ageofempires.com has answered with a result, "Winner" will show the winner of that result.
681. When ageofempires.com has answered with a result, "Outcome" will show the selected player's outcome of that
     result.
682. When ageofempires.com has answered with no result, "Winner" will show "N/A".
683. A row whose "Winner" shows a spinner will be sorted as a row whose "Winner" is "N/A".
684. A report will take a recording whose "Winner" shows a spinner as one that has no winner.
685. An export will write "N/A" for a "Winner" that shows a spinner.

## The winner of a team game

Now a team with one player who resigned can never be the winner by the recording.

686. When every player of every team but one has resigned, the winner that the recording holds will be the team
     of which not every player has resigned.

## Events in the chat of the detail pane

687. The chat of the detail pane will show an event for each time a player advanced to a new age.
688. The event of an advance will name the player who advanced.
689. The event of an advance will name the age the player advanced to.
690. The chat of the detail pane will show an event for each resignation in the recording.
691. The event of a resignation will name the player who resigned.
692. Each event will show the in-game time at which it happened, as hh:mm:ss.
693. The events and the chat messages will stand together in the order of their in-game times.

696. The event of an advance will read as the player's name, " advanced to the ", the age and a full stop, as
     "Bob advanced to the Castle Age."
697. The event of a resignation will read as the player's name and " resigned.", as "Bob resigned."
698. Each event will stand after its in-game time in square brackets, as a chat message does.
699. The event of an advance will be written in English, whatever the language of the game that saved the
     recording.
700. The age named in the event of a player's advance will be the age after the one the player was in, the
     starting age being the first.
701. "Has chats" will be "No" for a recording whose chat holds events and no chat message.
702. The chat messages listed in the report window will not hold events.
703. The text of an event after its in-game time will be drawn in the colour of the event's player.
704. The in-game time of an event will be drawn in the colour of other text.
705. In the chat of the detail pane, the name of a chat message's sender will be drawn in the sender's colour.
706. In the chat of the detail pane, the name of the player a chat message was sent to will be drawn in that
     player's colour.
707. A player's colour in the chat of the detail pane will be the colour that
     `assets/ui/colours/player_colours.csv` gives for that player colour, as 00FCFD for cyan.

## The raw text without syncs and view locks

694. The part "Body" of the raw text will not give a line for a sync.
695. The part "Body" of the raw text will not give a line for a view lock.