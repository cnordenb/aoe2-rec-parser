#[path = "../gui/driver.rs"]
mod driver;

use driver::Driver;

fn options() -> Driver {
    let mut driver = Driver::new();
    driver.click("Options");
    driver
}

#[test]
fn test_253_save_fetched_recordings_in_offers_local_and_custom() {
    let driver = options();
    let missing: Vec<&str> = ["Local", "Custom"].into_iter().filter(|choice| !driver.shows(choice)).collect();
    assert_eq!(missing, Vec::<&str>::new());
}
