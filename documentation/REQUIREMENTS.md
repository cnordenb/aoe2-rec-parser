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
64. The player table will show each player's civilization.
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
167. "Report player" will show a window with a choice of "Elo deflation", "Disconnect abuse" and "Custom".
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
     for "Custom".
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
     167.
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
