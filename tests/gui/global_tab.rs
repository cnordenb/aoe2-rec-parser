#[path = "driver.rs"]
mod driver;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::path::PathBuf;

use aoe2_rec_parser::{
    Column, DateForm, Global, Held, Hours, Labels, PlayedAt, Recording, Selected, SteamId, Time, Violation, Zone,
    load_held, make_report, parse,
};
use chrono::{Local, Offset, TimeZone};
use driver::Driver;
use synthetic::{Game, recording, said, sync};

const AFTERNOON: u32 = 1_797_088_029;
const NOON: u32 = 1_797_076_800;
const SUMMER_NOON: u32 = 1_782_907_200;
const HALF_PAST: u32 = 1_797_078_536;
const EU_START: u32 = 1_774_746_000;
const EU_END: u32 = 1_792_890_000;
const US_START: u32 = 1_772_953_200;
const US_END: u32 = 1_793_512_800;
const AU_END: u32 = 1_775_318_400;
const AU_START: u32 = 1_791_043_200;
const NZ_END: u32 = 1_775_311_200;
const NZ_START: u32 = 1_790_431_200;
const JANUARY: u32 = 1_768_478_400;
const WITH_SUMMER: [i8; 10] = [-9, -8, -7, -6, -5, -4, 1, 2, 10, 12];
const SUMMER_NAMES: [&str; 10] = ["AKDT", "PDT", "MDT", "CDT", "EDT", "ADT", "CEST", "EEST", "AEDT", "NZDT"];
const NAMED: [i8; 18] = [-10, -9, -8, -7, -6, -5, -4, -3, 1, 2, 3, 4, 5, 7, 8, 9, 10, 12];
const NAMES: &str = "HST AKST PST MST CST EST AST BRT CET EET MSK GST PKT ICT CST JST AEST NZST";

fn tab() -> Driver {
    let mut driver = Driver::new();
    driver.click("Options");
    driver.click("Global");
    driver
}

fn in_zone(zone: Zone) -> Time {
    Time { zone, ..Time::default() }
}

fn at(time: Time, seconds: u32) -> String {
    time.shown(PlayedAt::from_unix(seconds))
}

fn zone_name(hours: i8, seconds: u32) -> String {
    at(in_zone(Zone::Offset(hours)), seconds).rsplit(' ').next().unwrap().to_owned()
}

fn around(hours: i8, first: u32, second: u32) -> Vec<String> {
    [first - 1, first, second - 1, second].iter().map(|seconds| zone_name(hours, *seconds)).collect()
}

fn played(timestamp: u32) -> Recording {
    parse(&recording(&Game { timestamp, ..Game::default() }, &[sync(1000), said(1, 1, "gg")])).unwrap()
}

fn verbose() -> Global {
    Global { labels: Labels::Verbose, ..Global::default() }
}

fn twelve() -> Global {
    Global { time: Time { hours: Hours::Twelve, ..Time::default() }, ..Global::default() }
}

fn local_offset(seconds: u32) -> i64 {
    i64::from(Local.timestamp_opt(i64::from(seconds), 0).unwrap().offset().fix().local_minus_utc())
}

fn local_clock(seconds: u32, offset: i64) -> String {
    let second = (i64::from(seconds) + offset).rem_euclid(86_400);
    format!("{:02}:{:02}:{:02}", second / 3600, second / 60 % 60, second % 60)
}

#[test]
fn test_174_time_has_the_radio_buttons_of_24_and_12_hours() {
    let driver = tab();
    assert_eq!((driver.shows("24 hours"), driver.shows("12 hours")), (true, true));
}

#[test]
fn test_175_24_hours_is_chosen_when_no_setting_was_saved() {
    assert_eq!(Time::default().hours, Hours::TwentyFour);
}

#[test]
fn test_176_12_hours_shows_a_time_of_day_with_am_or_pm() {
    assert!(at(twelve().time, AFTERNOON).contains(" 03:07:09 PM "));
}

#[test]
fn test_177_time_has_the_drop_down_menu_time_zone() {
    assert!(tab().shows("Time zone"));
}

#[test]
fn test_178_the_first_choice_of_time_zone_is_utc() {
    assert_eq!(Zone::choices()[0].label(), "UTC");
}

#[test]
fn test_179_the_second_choice_of_time_zone_is_local() {
    assert_eq!(Zone::choices()[1].label(), "Local");
}

#[test]
fn test_180_after_local_stand_the_whole_hours_in_their_order() {
    let hours: Vec<Zone> = (-12..=12).filter(|hour| *hour != 0).map(Zone::Offset).collect();
    assert_eq!(Zone::choices()[2..], hours);
}

#[test]
fn test_181_a_choice_with_a_known_name_is_followed_by_it_in_brackets() {
    assert_eq!(Zone::Offset(2).label(), "UTC +2 (EET)");
}

#[test]
fn test_182_utc_is_chosen_when_no_setting_was_saved() {
    assert_eq!(Time::default().zone, Zone::Utc);
}

#[test]
fn test_183_local_is_the_time_zone_of_the_users_computer() {
    assert!(at(in_zone(Zone::Local), JANUARY).contains(&local_clock(JANUARY, local_offset(JANUARY))));
}

#[test]
fn test_184_time_has_the_drop_down_menu_date() {
    assert!(tab().shows("Date"));
}

#[test]
fn test_185_the_first_choice_of_date_is_year_month_day() {
    assert_eq!(DateForm::ALL[0].label(), "YYYY-MM-DD");
}

#[test]
fn test_186_the_other_choices_of_date_are_the_three_common_forms() {
    let labels: Vec<&str> = DateForm::ALL[1..].iter().map(|form| form.label()).collect();
    assert_eq!(labels, ["DD/MM/YYYY", "MM/DD/YYYY", "DD.MM.YYYY"]);
}

#[test]
fn test_187_year_month_day_is_chosen_when_no_setting_was_saved() {
    assert_eq!(Time::default().date, DateForm::YearFirst);
}

#[test]
fn test_188_a_date_played_is_shown_in_the_form_chosen() {
    let dates = DateForm::ALL.map(|date| at(Time { date, ..Time::default() }, SUMMER_NOON)[..10].to_owned());
    assert_eq!(dates, ["2026-07-01", "01/07/2026", "07/01/2026", "01.07.2026"]);
}

#[test]
fn test_189_the_global_tab_has_the_header_ui() {
    assert!(tab().shows("UI"));
}

#[test]
fn test_190_brief_and_verbose_stand_after_the_text_labels() {
    let driver = tab();
    let after = |wanted: &str| driver.place_of(wanted).left() > driver.place_of("Labels").right();
    assert_eq!((after("Brief"), after("Verbose")), (true, true));
}

#[test]
fn test_191_brief_is_chosen_when_no_setting_was_saved() {
    assert_eq!(Global::default().labels, Labels::Brief);
}

#[test]
fn test_192_verbose_writes_a_game_type_out() {
    assert_eq!(verbose().cell(Column::GameType, &played(NOON), None).text, "Random Map");
}

#[test]
fn test_193_verbose_writes_apm_out() {
    assert_eq!(Labels::Verbose.text("APM"), "Actions per minute");
}

#[test]
fn test_194_verbose_joins_the_sizes_of_a_team_format_by_vs() {
    assert_eq!(verbose().cell(Column::TeamFormat, &played(NOON), None).text, "1 vs 1");
}

#[test]
fn test_195_the_choices_of_time_hold_in_the_detail_pane() {
    let rows = twelve().match_cells(&played(AFTERNOON));
    assert!(rows.iter().any(|(label, cell)| *label == "Date played" && cell.text.contains("PM")));
}

#[test]
fn test_196_a_reports_text_gives_a_date_played_in_utc() {
    let alice = Selected { name: Some(String::from("Alice")), profile_id: Some(1001) };
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("global_report.aoe2record");
    std::fs::write(&path, recording(&Game { timestamp: AFTERNOON, ..Game::default() }, &[sync(1000)])).unwrap();
    let held = [Held { ticked: true, ..load_held(&path).unwrap() }];
    let report = make_report(&held, &alice, &SteamId::Missing, Violation::Custom, None).unwrap();
    assert!(report.body.contains("Date: 2026-12-12, Time: 15:07:09 UTC"));
}

#[test]
fn test_197_a_time_zone_without_a_name_is_shown_by_its_offset() {
    assert!(at(in_zone(Zone::Offset(11)), NOON).ends_with(" UTC +11"));
}

#[test]
fn test_198_the_time_zones_have_their_commonly_known_names() {
    let standard = |hours: &i8| at(Time { daylight: false, ..in_zone(Zone::Offset(*hours)) }, NOON);
    let names: Vec<String> = NAMED.iter().map(standard).collect();
    let names: Vec<&str> = names.iter().map(|shown| shown.rsplit(' ').next().unwrap()).collect();
    assert_eq!(names.join(" "), NAMES);
}

#[test]
fn test_199_time_has_the_checkbox_of_daylight_savings() {
    assert!(tab().shows("Account for daylight savings"));
}

#[test]
fn test_200_verbose_writes_n_a_as_not_available() {
    assert_eq!(Labels::Verbose.text("N/A"), "Not available");
}

#[test]
fn test_201_the_summer_time_of_europe_runs_between_its_last_sundays() {
    assert_eq!(around(2, EU_START, EU_END), ["EET", "EEST", "EEST", "EET"]);
}

#[test]
fn test_202_the_summer_time_of_north_america_runs_between_its_sundays() {
    assert_eq!(around(-5, US_START, US_END), ["EST", "EDT", "EDT", "EST"]);
}

#[test]
fn test_203_the_summer_time_of_aest_runs_over_the_new_year() {
    assert_eq!(around(10, AU_END, AU_START), ["AEDT", "AEST", "AEST", "AEDT"]);
}

#[test]
fn test_204_the_summer_time_of_nzst_runs_over_the_new_year() {
    assert_eq!(around(12, NZ_END, NZ_START), ["NZDT", "NZST", "NZST", "NZDT"]);
}

#[test]
fn test_205_a_date_in_summer_time_is_followed_by_the_summer_name() {
    let summer = |hours: &i8| zone_name(*hours, if *hours > 9 { JANUARY } else { SUMMER_NOON });
    assert_eq!(WITH_SUMMER.iter().map(summer).collect::<Vec<_>>(), SUMMER_NAMES);
}

#[test]
fn test_206_local_follows_the_computers_summer_time_while_ticked() {
    assert!(at(in_zone(Zone::Local), SUMMER_NOON).contains(&local_clock(SUMMER_NOON, local_offset(SUMMER_NOON))));
}

#[test]
fn test_207_daylight_savings_is_disabled_for_a_time_zone_without_summer_time() {
    assert!(!Zone::Utc.has_summer());
}

#[test]
fn test_208_time_has_the_checkbox_show_seconds() {
    assert!(tab().shows("Show seconds"));
}

#[test]
fn test_209_a_time_of_day_is_shown_without_seconds_while_unticked() {
    assert!(at(Time { seconds: false, ..Time::default() }, HALF_PAST).ends_with(" 12:28 UTC"));
}
