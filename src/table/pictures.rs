include!(concat!(env!("OUT_DIR"), "/pictures.rs"));

macro_rules! icon {
    ($name:ident, $file:literal) => {
        pub const $name: Icon = Icon { file: $file, png: include_bytes!(concat!("../../assets/ui/", $file)) };
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Icon {
    file: &'static str,
    png: &'static [u8],
}

fn key(name: &str) -> String {
    name.chars().filter(char::is_ascii_alphanumeric).map(|letter| letter.to_ascii_lowercase()).collect()
}

fn pictured(table: &[(&'static str, &'static str, &'static [u8])], name: &str) -> Option<Icon> {
    let key = key(name);
    table.iter().find(|(named, _, _)| *named == key).map(|(_, file, png)| Icon { file, png })
}

impl Icon {
    icon!(CHAT_ON, "chat_on_normal.png");
    icon!(CHAT_OFF, "chat_off_normal.png");
    icon!(WINNER, "winner.png");
    icon!(DEFEATED, "defeated.png");
    icon!(NOT_AVAILABLE, "not_available.png");
    icon!(CONNECT_GOOD, "connect_good.png");
    icon!(CONNECT_VERY_SLOW, "connect_very_slow.png");
    icon!(GAME_RANKED, "game_ranked.png");
    icon!(GAME_UNRANKED, "game_unranked.png");

    icon!(REPORT_NORMAL, "report_player_normal.png");
    icon!(REPORT_HOVER, "report_player_hover.png");
    icon!(REPORT_ACTIVE, "report_player_active.png");

    icon!(BLUE, "colours/1_blue.png");
    icon!(RED, "colours/2_red.png");
    icon!(GREEN, "colours/3_green.png");
    icon!(YELLOW, "colours/4_yellow.png");
    icon!(CYAN, "colours/5_cyan.png");
    icon!(PURPLE, "colours/6_purple.png");
    icon!(GRAY, "colours/7_gray.png");
    icon!(ORANGE, "colours/8_orange.png");

    const COLOURS: [Icon; 8] =
        [Self::BLUE, Self::RED, Self::GREEN, Self::YELLOW, Self::CYAN, Self::PURPLE, Self::GRAY, Self::ORANGE];

    pub fn of_colour(name: &str) -> Option<Icon> {
        let ending = format!("_{}.png", name.to_ascii_lowercase());
        Self::COLOURS.into_iter().find(|icon| icon.file.ends_with(&ending))
    }

    pub fn of_report(hovered: bool, pressed: bool) -> Icon {
        match (pressed, hovered) {
            (true, _) => Self::REPORT_ACTIVE,
            (false, true) => Self::REPORT_HOVER,
            (false, false) => Self::REPORT_NORMAL,
        }
    }

    pub fn file(self) -> &'static str {
        self.file
    }

    pub fn png(self) -> &'static [u8] {
        self.png
    }

    pub fn of_map(name: &str) -> Option<Icon> {
        pictured(MAPS, name)
    }

    pub fn of_civilization(name: &str) -> Option<Icon> {
        pictured(CIVILIZATIONS, name)
    }
}
