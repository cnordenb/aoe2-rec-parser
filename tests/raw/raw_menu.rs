#[path = "../gui/driver.rs"]
mod driver;

use driver::Driver;

fn file_menu() -> Driver {
    let mut driver = Driver::new();
    driver.click("File");
    driver
}

#[test]
fn test_440_the_file_menu_has_the_item_export_raw_text() {
    assert!(file_menu().shows("Export raw text"));
}

fn top((text, place): (String, eframe::egui::Rect)) -> (String, f32) {
    (text, place.top())
}

#[test]
fn test_441_export_raw_text_stands_directly_after_export_players() {
    let driver = file_menu();
    let players = driver.place_of("Export players");
    let item = |place: &eframe::egui::Rect| place.left() == players.left() && place.top() >= players.bottom();
    let mut later: Vec<(String, f32)> = driver.texts().into_iter().filter(|(_, place)| item(place)).map(top).collect();
    later.sort_by(|a, b| a.1.total_cmp(&b.1));
    assert_eq!(later.first().map(|(text, _)| text.as_str()), Some("Export raw text"));
}
