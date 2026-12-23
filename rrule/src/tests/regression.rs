use chrono::Month;

use crate::tests::common;
use crate::{Frequency, RRule, RRuleSet, Unvalidated};

#[test]
fn issue_34() {
    let dates = "DTSTART;TZID=America/New_York:19970929T090000
RRULE:FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-2"
        .parse::<RRuleSet>()
        .unwrap()
        .all(7)
        .dates;
    common::check_occurrences(
        &dates,
        &[
            "1997-09-29T09:00:00-04:00",
            "1997-10-30T09:00:00-05:00",
            "1997-11-27T09:00:00-05:00",
            "1997-12-30T09:00:00-05:00",
            "1998-01-29T09:00:00-05:00",
            "1998-02-26T09:00:00-05:00",
            "1998-03-30T09:00:00-05:00",
        ],
    );
}

#[test]
fn issue_49() {
    let rrule_set = "DTSTART:20211214T091500\nEXDATE:20211228T091500,20220104T091500\nRRULE:FREQ=WEEKLY;UNTIL=20220906T091500;INTERVAL=1;BYDAY=TU;WKST=MO"
        .parse::<RRuleSet>()
        .expect("The RRule is not valid");

    let res = rrule_set.all(1).dates;
    assert!(!res.is_empty());
    let res_str = format!("{}", res[0]);
    // Check that result datetime is not in UTC
    assert!(!res_str.contains("UTC"));
}

#[test]
fn issue_61() {
    let rrule_set = "DTSTART;TZID=Europe/Berlin:18930401T010000\nRRULE:FREQ=DAILY"
        .parse::<RRuleSet>()
        .expect("The RRule is not valid");

    let res = rrule_set.all(10).dates;
    assert_eq!(res.len(), 10);
}

// Frequency should be capitalized
#[test]
fn issue_97() {
    let rrule = RRule::new(Frequency::Yearly)
        .by_month_day((24..=26).collect())
        .by_month(&[Month::December]);

    assert_eq!(
        rrule.to_string(),
        "FREQ=YEARLY;BYMONTH=12;BYMONTHDAY=24,25,26"
    );
}

#[test]
fn issue_111() {
    let rrule = "RRULE:FREQ=WEEKLY;INTERVAL=1;BYDAY=TU;WKST=SU".parse::<RRule<Unvalidated>>();

    // Convert to string...
    let rrule_str = format!("{}", rrule.unwrap());
    assert!(rrule_str.contains("WKST=SU"));
}

// BYDAY nth ordinal must be symmetric in sign (RFC 5545 §3.3.10): a year has
// at most 53 of a weekday and a month at most 5, so `BYDAY=-53MO` (YEARLY) and
// `BYDAY=-5MO` (MONTHLY) are valid and must be accepted just like `+53MO` /
// `+5MO`. Previously `validate_by_weekday` computed the negative bound with
// Rust integer division (`-366 / 7 = -52`, `-31 / 7 = -4`), which truncates
// toward zero and loses one, so the negative edge was rejected while the
// positive edge was accepted (asymmetry). These regression tests guard the fix.

#[test]
fn byday_negative_53rd_weekday_yearly() {
    // 2018 has 53 Mondays (year starts on a Monday), so the 53rd-to-last
    // Monday of 2018 is 2018-01-01 itself. Cross-checked against
    // python dateutil.rrule 2.9.0.
    let dates = "DTSTART:20180101T000000Z\nRRULE:FREQ=YEARLY;BYDAY=-53MO;COUNT=3"
        .parse::<RRuleSet>()
        .expect("BYDAY=-53MO with FREQ=YEARLY is RFC-5545-valid and must parse")
        .all(60)
        .dates;
    common::check_occurrences(
        &dates,
        &[
            "2018-01-01T00:00:00+00:00",
            "2024-01-01T00:00:00+00:00",
            "2029-01-01T00:00:00+00:00",
        ],
    );
}

#[test]
fn byday_negative_5th_weekday_monthly() {
    // 2020-03 has 5 Mondays (2, 9, 16, 23, 30), so the 5th-to-last Monday of
    // 2020-03 is 2020-03-02. Cross-checked against python dateutil.rrule 2.9.0.
    let dates = "DTSTART:20200106T000000Z\nRRULE:FREQ=MONTHLY;BYDAY=-5MO;COUNT=8"
        .parse::<RRuleSet>()
        .expect("BYDAY=-5MO with FREQ=MONTHLY is RFC-5545-valid and must parse")
        .all(60)
        .dates;
    common::check_occurrences(
        &dates,
        &[
            "2020-03-02T00:00:00+00:00",
            "2020-06-01T00:00:00+00:00",
            "2020-08-03T00:00:00+00:00",
            "2020-11-02T00:00:00+00:00",
            "2021-03-01T00:00:00+00:00",
            "2021-05-03T00:00:00+00:00",
            "2021-08-02T00:00:00+00:00",
            "2021-11-01T00:00:00+00:00",
        ],
    );
}

/// The positive bound `+53MO` (YEARLY) must still parse — symmetry with the
/// negative bound. This is the asymmetry oracle: before the fix the crate
/// accepted `+53MO` while rejecting `-53MO`; both must now parse.
#[test]
fn byday_positive_53rd_weekday_yearly_symmetry() {
    let dates = "DTSTART:20180101T000000Z\nRRULE:FREQ=YEARLY;BYDAY=53MO;COUNT=3"
        .parse::<RRuleSet>()
        .expect("BYDAY=53MO with FREQ=YEARLY must parse (positive bound)")
        .all(60)
        .dates;
    common::check_occurrences(
        &dates,
        &[
            "2018-12-31T00:00:00+00:00",
            "2024-12-30T00:00:00+00:00",
            "2029-12-31T00:00:00+00:00",
        ],
    );
}

/// The positive bound `+5MO` (MONTHLY) must still parse — symmetry with the
/// negative bound.
#[test]
fn byday_positive_5th_weekday_monthly_symmetry() {
    let dates = "DTSTART:20200106T000000Z\nRRULE:FREQ=MONTHLY;BYDAY=5MO;COUNT=8"
        .parse::<RRuleSet>()
        .expect("BYDAY=5MO with FREQ=MONTHLY must parse (positive bound)")
        .all(60)
        .dates;
    common::check_occurrences(
        &dates,
        &[
            "2020-03-30T00:00:00+00:00",
            "2020-06-29T00:00:00+00:00",
            "2020-08-31T00:00:00+00:00",
            "2020-11-30T00:00:00+00:00",
            "2021-03-29T00:00:00+00:00",
            "2021-05-31T00:00:00+00:00",
            "2021-08-30T00:00:00+00:00",
            "2021-11-29T00:00:00+00:00",
        ],
    );
}
