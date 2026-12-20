#[path = "../gui/driver.rs"]
mod driver;

use driver::Driver;

fn options() -> Driver {
    let mut driver = Driver::new();
    driver.click("Options");
    driver
}

#[test]
fn test_524_open_does_not_show_the_choice_previous_downloads() {
    let mut driver = Driver::new();
    driver.click("File");
    driver.click("Open");
    assert!(!driver.shows("Previous downloads"));
}

#[test]
fn test_525_save_fetched_recordings_in_does_not_offer_downloads() {
    let named = options().texts().into_iter().filter(|(text, _)| text == "Downloads").count();
    assert_eq!(named, 1);
}

#[test]
fn test_526_save_fetched_recordings_in_offers_local_and_custom() {
    let driver = options();
    let missing: Vec<&str> = ["Local", "Custom"].into_iter().filter(|choice| !driver.shows(choice)).collect();
    assert_eq!(missing, Vec::<&str>::new());
}
