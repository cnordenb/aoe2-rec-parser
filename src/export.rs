use crate::{Column, Held, Recording, shown};

const BYTE_ORDER_MARK: char = '\u{feff}';
const PLAYER_HEADINGS: [&str; 10] =
    ["File", "Date played", "Team", "Name", "Colour", "Civilization", "Rating", "Profile ID", "APM", "Outcome"];

fn field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

fn line(values: &[String]) -> String {
    let fields: Vec<String> = values.iter().map(|value| field(value)).collect();
    format!("{}\r\n", fields.join(","))
}

fn document(headings: Vec<String>, rows: Vec<Vec<String>>) -> String {
    let mut text = String::from(BYTE_ORDER_MARK);
    text.push_str(&line(&headings));
    rows.iter().for_each(|row| text.push_str(&line(row)));
    text
}

pub fn recordings_csv(held: &[Held]) -> String {
    let mut headings = vec![String::from("File")];
    let columns = Column::shown(false, &[]);
    headings.extend(columns.iter().map(|column| column.heading().to_owned()));
    let rows = held.iter().map(|held| {
        let mut row = vec![held.file.clone()];
        row.extend(columns.iter().map(|column| column.value(&held.recording, None)));
        row
    });
    document(headings, rows.collect())
}

pub fn player_values(game: &Recording) -> Vec<Vec<String>> {
    let teams = game.teams();
    let numbered =
        teams.iter().enumerate().flat_map(|(index, team)| team.iter().map(move |player| (index + 1, *player)));
    numbered
        .map(|(team, player)| {
            vec![
                team.to_string(),
                player.name.clone(),
                shown(player.colour.map(|colour| colour.name)),
                shown(player.civilization),
                shown(player.rating),
                shown(player.profile_id),
                shown(game.apm(player).map(|apm| format!("{apm:.0}"))),
                shown(player.outcome),
            ]
        })
        .collect()
}

fn player_rows(held: &Held) -> Vec<Vec<String>> {
    let game = &held.recording;
    let named = [held.file.clone(), game.played_at.to_string()];
    player_values(game).into_iter().map(|values| named.iter().cloned().chain(values).collect()).collect()
}

pub fn players_csv(held: &[Held]) -> String {
    let headings = PLAYER_HEADINGS.iter().map(|heading| String::from(*heading)).collect();
    document(headings, held.iter().flat_map(player_rows).collect())
}
