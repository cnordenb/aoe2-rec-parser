# Draft requirements 189 to 203

To be copied into `REQUIREMENTS.md` by the chief developer once settled; not built until then. With them,
Requirements 182 and 183 would apply to "Elo deflation" only, and Requirement 181 would hold the name and the Steam
ID only when known (Requirements 189 and 190).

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
