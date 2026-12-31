#![allow(clippy::unwrap_used)]

// IronXL: a result that is not finite (an overflow above the largest double, or a result that is
// not a number) is `#NUM!` at the place where it comes, as in Excel 16.0. This applies to each
// operator (`+`, `-`, `*`, `/`, `^`, unary `-`, `%`) and to each single-number function, for a
// single value, for each element of an array, and for a row-by-column broadcast. So a reader such
// as `ISERROR`, `IFERROR`, or `ERROR.TYPE` sees the error, not a number.

use crate::test::util::new_empty_model;

fn assert_results(cases: &[(&str, &str)]) {
    let mut model = new_empty_model();
    for (index, (formula, _)) in cases.iter().enumerate() {
        model._set(&format!("A{}", index + 1), formula);
    }
    model.evaluate();
    for (index, (formula, expected)) in cases.iter().enumerate() {
        assert_eq!(
            model._get_text(&format!("A{}", index + 1)),
            *expected,
            "{formula}"
        );
    }
}

#[test]
fn an_operator_gives_num_for_a_single_value_that_is_not_finite() {
    assert_results(&[
        // +
        ("=ERROR.TYPE(9E+307+9E+307)", "6"),
        ("=IFERROR(9E+307+9E+307,0)", "0"),
        ("=9E+307+1", "9E+307"),
        // -
        ("=ERROR.TYPE(-9E+307-9E+307)", "6"),
        ("=IFERROR(-9E+307-9E+307,0)", "0"),
        ("=9E+307-1", "9E+307"),
        // *
        ("=ERROR.TYPE(9E+307*10)", "6"),
        ("=ISERROR(9E+307*10)", "TRUE"),
        ("=ISNUMBER(9E+307*10)", "FALSE"),
        ("=IFERROR(-9E+307*10,0)", "0"),
        ("=9E+307*1", "9E+307"),
        // /
        ("=ERROR.TYPE(9E+307/1E-10)", "6"),
        ("=9E+307/10", "9E+306"),
        ("=ERROR.TYPE(1/0)", "2"),
        // ^, an overflow and a result that is not a number
        ("=ERROR.TYPE(10^400)", "6"),
        ("=ERROR.TYPE((-8)^(1/3))", "6"),
        ("=10^2", "100"),
        // unary - and %, on an operand that is not finite
        ("=ERROR.TYPE(-1E+309)", "6"),
        ("=ERROR.TYPE(1E+309%)", "6"),
        ("=-9E+307", "-9E+307"),
        ("=5%", "0.05"),
        // The final cell value keeps #NUM!.
        ("=9E+307*10", "#NUM!"),
    ]);
}

#[test]
fn an_operator_gives_num_for_each_array_element_that_is_not_finite() {
    assert_results(&[
        // +
        ("=ERROR.TYPE(INDEX({9E+307,1}+{9E+307,1},1,1))", "6"),
        ("=INDEX({9E+307,1}+{9E+307,1},1,2)", "2"),
        ("=SUM(IFERROR({9E+307,1}+{9E+307,1},0))", "2"),
        // -
        ("=ERROR.TYPE(INDEX(-9E+307-{9E+307,1},1,1))", "6"),
        ("=SUM(IFERROR(-9E+307-{9E+307,1},0))", "-9E+307"),
        // *
        ("=ERROR.TYPE(INDEX(9E+307*{10,1},1,1))", "6"),
        ("=ISERROR(INDEX(9E+307*{10,1},1,1))", "TRUE"),
        ("=SUM(IFERROR(9E+307*{10,1},0))", "9E+307"),
        ("=ERROR.TYPE(INDEX({9E+307,1}*10*0,1,1))", "6"),
        ("=SUM(IFERROR({9E+307,1}*10*0,0))", "0"),
        // /
        ("=ERROR.TYPE(INDEX({9E+307,1}/{1E-10,1},1,1))", "6"),
        ("=SUM(IFERROR({9E+307,1}/{1E-10,1},0))", "1"),
        ("=ERROR.TYPE(INDEX(1/{0,1},1,1))", "2"),
        // ^
        ("=ERROR.TYPE(INDEX({10,2}^{400,2},1,1))", "6"),
        ("=SUM(IFERROR({10,2}^{400,2},0))", "4"),
        // unary -
        ("=ERROR.TYPE(INDEX(-{9E+307,1}*10,1,1))", "6"),
        ("=SUM(IFERROR(-{9E+307,1}*10,0))", "-10"),
        ("=ERROR.TYPE(INDEX(-{1E+309,1},1,1))", "6"),
        ("=INDEX(-{1E+309,1},1,2)", "-1"),
        // %
        ("=ERROR.TYPE(INDEX({9E+307,1}*1000%,1,1))", "6"),
        ("=SUM(IFERROR({9E+307,1}*1000%,0))", "10"),
        ("=ERROR.TYPE(INDEX({1E+309,1}%,1,1))", "6"),
        ("=INDEX({1E+309,1}%,1,2)", "0.01"),
        // A zero factor before the overflow keeps the element finite.
        ("=ISERROR(INDEX(0*{9E+307,1}*10,1,1))", "FALSE"),
        ("=SUM(IFERROR(0*{9E+307,1}*10,0))", "0"),
    ]);
}

#[test]
fn an_operator_gives_num_for_each_element_of_a_row_by_column_broadcast() {
    assert_results(&[
        ("=ERROR.TYPE(INDEX({9E+307,1}*{10;1},1,1))", "6"),
        ("=INDEX({9E+307,1}*{10;1},1,2)", "10"),
        ("=INDEX({9E+307,1}*{10;1},2,1)", "9E+307"),
        ("=SUM(IFERROR({9E+307,1}*{10;1},0))", "9E+307"),
        ("=ERROR.TYPE(INDEX({9E+307,1}+{9E+307;1},1,1))", "6"),
        ("=INDEX({9E+307,1}+{9E+307;1},2,2)", "2"),
        ("=ERROR.TYPE(INDEX({-9E+307,1}-{9E+307;1},1,1))", "6"),
        ("=INDEX({-9E+307,1}-{9E+307;1},2,2)", "0"),
        ("=ERROR.TYPE(INDEX({9E+307,1}/{1E-10;1},1,1))", "6"),
        ("=INDEX({9E+307,1}/{1E-10;1},2,2)", "1"),
        ("=ERROR.TYPE(INDEX({10,2}^{400;2},1,1))", "6"),
        ("=INDEX({10,2}^{400;2},2,2)", "4"),
        ("=ERROR.TYPE(INDEX(-({9E+307,1}*{10;1}),1,1))", "6"),
        ("=INDEX(-({9E+307,1}*{10;1}),2,2)", "-1"),
        ("=ERROR.TYPE(INDEX(({9E+307,1}*{10;1})%,1,1))", "6"),
        ("=INDEX(({9E+307,1}*{10;1})%,2,2)", "0.01"),
    ]);
}

#[test]
fn a_single_number_function_gives_num_for_a_result_that_is_not_finite() {
    assert_results(&[
        // A single value
        ("=ERROR.TYPE(EXP(1000))", "6"),
        ("=ISERROR(EXP(1000))", "TRUE"),
        ("=ERROR.TYPE(ASIN(2))", "6"),
        ("=EXP(0)", "1"),
        // An array
        ("=ERROR.TYPE(INDEX(EXP({1000,1}),1,1))", "6"),
        ("=SUM(IFERROR(EXP({1000,0}),0))", "1"),
        ("=ERROR.TYPE(INDEX(ABS({-9E+307,1})*10,1,1))", "6"),
        ("=SUM(IFERROR(ABS({-9E+307,1})*10,0))", "10"),
        ("=ERROR.TYPE(INDEX(EXP({TRUE,1000}),1,2))", "6"),
        ("=INDEX(EXP({TRUE,1000}),1,1)", "2.718281828"),
        // A row-by-column broadcast
        ("=ERROR.TYPE(INDEX(EXP({1000,0}*{1;0}),1,1))", "6"),
        ("=INDEX(EXP({1000,0}*{1;0}),2,1)", "1"),
        // A text element and an empty element
        ("=ERROR.TYPE(INDEX(EXP({\"1000\",\"0\"}),1,1))", "6"),
        ("=INDEX(EXP({\"1000\",\"0\"}),1,2)", "1"),
        ("=SQRT(-1)", "#NUM!"),
        ("=ERROR.TYPE(INDEX(SQRT({-1,4}),1,1))", "6"),
        ("=SUM(IFERROR(SQRT({-1,4}),0))", "2"),
    ]);
}
