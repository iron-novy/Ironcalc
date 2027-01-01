#![allow(clippy::unwrap_used)]

use crate::test::util::new_empty_model;

#[test]
fn datevalue_timevalue_arguments() {
    let mut model = new_empty_model();
    model._set("A1", "=DATEVALUE()");
    model._set("A2", "=TIMEVALUE()");
    model._set("A3", "=DATEVALUE(\"2000-01-01\")");
    model._set("A4", "=TIMEVALUE(\"12:00:00\")");
    model._set("A5", "=DATEVALUE(1,2)");
    model._set("A6", "=TIMEVALUE(1,2)");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#ERROR!");
    assert_eq!(model._get_text("A2"), *"#ERROR!");
    assert_eq!(model._get_text("A3"), *"36526");
    assert_eq!(model._get_text("A4"), *"0.5");
    assert_eq!(model._get_text("A5"), *"#ERROR!");
    assert_eq!(model._get_text("A6"), *"#ERROR!");
}

// IronXL: DATEVALUE reads a long date text with a month name through the shared grammar of the
// text-to-number cast.
#[test]
fn datevalue_long_date_text() {
    let mut model = new_empty_model();
    let texts = [
        "Jan 2, 2020",
        "January 2, 2020",
        "Jan 2 2020",
        "2 Jan 2020",
        "2 January 2020",
        "jan 2, 2020",
        " Jan 2, 2020 ",
    ];
    for (row, text) in texts.iter().enumerate() {
        model._set(&format!("A{}", row + 1), &format!("=DATEVALUE(\"{text}\")"));
    }
    model.evaluate();

    for (row, text) in texts.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", row + 1)),
            *"43832",
            "{text}"
        );
    }
}

// IronXL: a long date text reads in the date system of the workbook.
#[test]
fn datevalue_long_date_text_1904() {
    let mut model = new_empty_model();
    model.set_date_1904(true);
    model._set("A1", "=DATEVALUE(\"Jan 2, 2020\")");
    model._set("A2", "=DATEVALUE(\"2 Jan 2020\")");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"42370");
    assert_eq!(model._get_text("A2"), *"42370");
}

// IronXL: an invalid long date text gives #VALUE!.
#[test]
fn datevalue_invalid_long_date_text() {
    let mut model = new_empty_model();
    let texts = [
        "Jan 32, 2020",
        "Feb 30, 2020",
        "Jan 2,, 2020",
        "Foo 2, 2020",
        "Jan 2, 2020 12:00",
        "2 Foo 2020",
    ];
    for (row, text) in texts.iter().enumerate() {
        model._set(&format!("A{}", row + 1), &format!("=DATEVALUE(\"{text}\")"));
    }
    model.evaluate();

    for (row, text) in texts.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", row + 1)),
            *"#VALUE!",
            "{text}"
        );
    }
}

// IronXL: the texts that DATEVALUE read before the long date keep their results.
#[test]
fn datevalue_earlier_texts_keep_their_results() {
    let mut model = new_empty_model();
    model._set("A1", "=DATEVALUE(\"2-Jan-2020\")");
    model._set("A2", "=DATEVALUE(\" 1/2/2020 \")");
    model._set("A3", "=DATEVALUE(\"1/2/2020 12:00\")");
    model._set("A4", "=DATEVALUE(\"2020-01-02\")");
    model._set("A5", "=DATEVALUE(\"abc\")");
    model._set("A6", "=DATEVALUE(\"2.1.2020\")");
    model._set("A7", "=DATEVALUE(\"29-Feb-1900\")");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"43832");
    assert_eq!(model._get_text("A2"), *"43832");
    assert_eq!(model._get_text("A3"), *"43832");
    assert_eq!(model._get_text("A4"), *"43832");
    assert_eq!(model._get_text("A5"), *"#VALUE!");
    assert_eq!(model._get_text("A6"), *"#VALUE!");
    assert_eq!(model._get_text("A7"), *"60");
}

// IronXL: TIMEVALUE reads a date and time text with 29 February 1900, the fictional day of a 1900
// workbook, through the shared date and time reader of VALUE. It gives the time part only, the
// same number as TIMEVALUE of the time text alone.
#[test]
fn timevalue_date_and_time_text_with_29_february_1900() {
    let mut model = new_empty_model();
    let texts = [
        "2/29/1900 10:00",
        "Feb 29, 1900 10:00",
        "29-Feb-1900 10:00",
        "1900-02-29 10:00",
        "2/29/1900 10:00 AM",
    ];
    model._set("B1", "=TIMEVALUE(\"10:00\")");
    for (row, text) in texts.iter().enumerate() {
        let row = row + 1;
        model._set(&format!("A{row}"), &format!("=TIMEVALUE(\"{text}\")"));
        model._set(&format!("C{row}"), &format!("=A{row}=$B$1"));
        model._set(&format!("D{row}"), &format!("=VALUE(\"{text}\")"));
    }
    model.evaluate();

    assert_eq!(model._get_text("B1"), *"0.416666667");
    for (row, text) in texts.iter().enumerate() {
        let row = row + 1;
        assert_eq!(
            model._get_text(&format!("A{row}")),
            *"0.416666667",
            "{text}"
        );
        assert_eq!(model._get_text(&format!("C{row}")), *"TRUE", "{text}");
        assert_eq!(
            model._get_text(&format!("D{row}")),
            *"60.416666667",
            "{text}"
        );
    }
}

// IronXL: TIMEVALUE ignores the date part of each date and time text that the shared date and
// time reader reads. The result is the time part itself, not VALUE minus its integer part.
#[test]
fn timevalue_date_and_time_text_gives_the_time_part() {
    let mut model = new_empty_model();
    model._set("A1", "=TIMEVALUE(\"Jan 2, 2020 6:30 PM\")");
    model._set("A2", "=TIMEVALUE(\"6:30 PM\")");
    model._set("A3", "=A1=A2");
    model._set("A4", "=TIMEVALUE(\"1/2/2020 12:00\")");
    model._set("A5", "=TIMEVALUE(\"1/1/1900 10:00\")");
    model._set("A6", "=TIMEVALUE(\"10:00\")");
    model._set("A7", "=A5=A6");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"0.770833333");
    assert_eq!(model._get_text("A3"), *"TRUE");
    assert_eq!(model._get_text("A4"), *"0.5");
    assert_eq!(model._get_text("A5"), *"0.416666667");
    assert_eq!(model._get_text("A7"), *"TRUE");
}

// IronXL: a date part that is not a date keeps #VALUE!.
#[test]
fn timevalue_date_and_time_text_with_an_invalid_date() {
    let mut model = new_empty_model();
    let texts = ["2/29/1901 10:00", "2/30/1900 10:00", "abc 10:00"];
    for (row, text) in texts.iter().enumerate() {
        model._set(&format!("A{}", row + 1), &format!("=TIMEVALUE(\"{text}\")"));
    }
    model.evaluate();

    for (row, text) in texts.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", row + 1)),
            *"#VALUE!",
            "{text}"
        );
    }
}

// IronXL: 29 February 1900 is not a date in a 1904 workbook.
#[test]
fn timevalue_date_and_time_text_with_29_february_1900_1904() {
    let mut model = new_empty_model();
    model.set_date_1904(true);
    model._set("A1", "=TIMEVALUE(\"2/29/1900 10:00\")");
    model._set("A2", "=TIMEVALUE(\"1/2/2020 12:00\")");
    model.evaluate();

    assert_eq!(model._get_text("A1"), *"#VALUE!");
    assert_eq!(model._get_text("A2"), *"0.5");
}
