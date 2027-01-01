use super::lexer::{Compare, Lexer, Token};

pub struct Digit {
    pub kind: char, // '#' | '?' | '0'
    pub index: i32,
    pub number: NumberState, // 'i' | 'd' | 'e' (integer, decimal or exponent)
}

pub enum TextToken {
    Literal(char),
    Text(String),
    Ghost(char),
    Spacer(char),
    // Text
    Raw,
    Digit(Digit),
    Period,
    // IronXL: a digit from 1 to 9 of a fixed denominator, as `8` of `?/8`.
    Denominator(char),
    // Dates
    Day,
    DayPadded,
    DayNameShort,
    DayName,
    Month,
    MonthPadded,
    MonthNameShort,
    MonthName,
    MonthLetter,
    YearShort,
    Year,
    Hour,
    HourPadded,
    Minute,
    MinutePadded,
    Second,
    SecondPadded,
    ElapsedHour,
    ElapsedHourPadded,
    ElapsedMinute,
    ElapsedMinutePadded,
    ElapsedSecond,
    ElapsedSecondPadded,
    // IronXL: `.` and 1 to 3 `0` right after a second, as `.000` of `ss.000`: the count of digits.
    SecondDecimals(usize),
    AMPM,
    AP(bool),
}
pub struct NumberPart {
    pub color: Option<i32>,
    pub condition: Option<(Compare, f64)>,
    pub use_thousands: bool,
    pub percent: i32, // multiply number by 100^percent
    pub comma: i32,   // divide number by 1000^comma
    pub tokens: Vec<TextToken>,
    pub digit_count: i32, // number of digit tokens (#, 0 or ?) to the left of the decimal point
    pub precision: i32,   // number of digits to the right of the decimal point
    pub is_scientific: bool,
    pub scientific_minus: bool,
    pub exponent_digit_count: i32,
}

pub struct DatePart {
    pub color: Option<i32>,
    // IronXL: the condition of the section, as `[<1]` of `[<1]h:mm`.
    pub condition: Option<(Compare, f64)>,
    pub use_ampm: bool,
    pub tokens: Vec<TextToken>,
}

/// A section that the parser cannot read. IronXL: `text_placeholder` is true when the section holds
/// `@` in a place that Excel refuses: with a number or a date code, as in `0 @` and `yyyy@`, or in a
/// section that is not the last, as in `@;0`. Excel refuses the whole code then, for each value.
#[derive(Default)]
pub struct ErrorPart {
    pub text_placeholder: bool,
}

/// IronXL: a fraction section, such as `# ?/?` or `?/8`. The section shows the text of `before`,
/// the whole part in the places of `whole`, the text of `between`, the fraction, and the text of
/// `after`. Each place is a digit placeholder (`0`, `#`, or `?`), or a digit from 1 to 9 of a fixed
/// denominator. Without a whole part, `whole` is None and `between` is empty.
pub struct FractionPart {
    pub color: Option<i32>,
    // IronXL: the condition of the section, as `[<0]` of `[<0]# ?/?;0`.
    pub condition: Option<(Compare, f64)>,
    pub before: Vec<TextToken>,
    pub whole: Option<Vec<char>>,
    pub between: Vec<TextToken>,
    pub numerator: Vec<char>,
    pub denominator: Vec<char>,
    pub after: Vec<TextToken>,
}

/// IronXL: a section with `General` and literal parts, such as `"x"General`. The section shows
/// the text of `before`, the General text of the value, and the text of `after`.
pub struct GeneralPart {
    // IronXL: the condition of the section, as `[<0]` of `[<0]"n"General`.
    pub condition: Option<(Compare, f64)>,
    pub before: Vec<TextToken>,
    pub after: Vec<TextToken>,
}

pub enum ParsePart {
    Number(NumberPart),
    Date(DatePart),
    Error(ErrorPart),
    General(GeneralPart),
    Fraction(FractionPart),
}

pub struct Parser {
    pub parts: Vec<ParsePart>,
    lexer: Lexer,
}

#[derive(PartialEq, Copy, Clone)]
pub enum NumberState {
    Integer,
    Decimal,
    Exponent,
}

impl NumberState {
    pub fn is_integer(&self) -> bool {
        matches!(self, NumberState::Integer)
    }

    pub fn is_decimal(&self) -> bool {
        matches!(self, NumberState::Decimal)
    }

    pub fn is_exponent(&self) -> bool {
        matches!(self, NumberState::Exponent)
    }
}

impl ParsePart {
    pub fn is_error(&self) -> bool {
        match &self {
            ParsePart::Date(..) => false,
            ParsePart::Number(..) => false,
            ParsePart::Error(..) => true,
            ParsePart::General(..) => false,
            ParsePart::Fraction(..) => false,
        }
    }
    /// IronXL: whether the section holds `@` in a place that Excel refuses, as `0 @` and `@;0`.
    pub fn is_misplaced_text_placeholder(&self) -> bool {
        matches!(
            self,
            ParsePart::Error(ErrorPart {
                text_placeholder: true
            })
        )
    }
    /// IronXL: the condition of the section, as `[>=1000]`. An invalid section has none.
    pub fn condition(&self) -> Option<&(Compare, f64)> {
        match self {
            ParsePart::Number(p) => p.condition.as_ref(),
            ParsePart::Date(p) => p.condition.as_ref(),
            ParsePart::General(p) => p.condition.as_ref(),
            ParsePart::Fraction(p) => p.condition.as_ref(),
            ParsePart::Error(..) => None,
        }
    }
    pub fn is_date(&self) -> bool {
        match &self {
            ParsePart::Date(..) => true,
            ParsePart::Number(..) => false,
            ParsePart::Error(..) => false,
            ParsePart::General(..) => false,
            ParsePart::Fraction(..) => false,
        }
    }
}

// IronXL: the largest count of digits after the seconds that Excel reads, as `.000` of `ss.000`.
const MAX_SECOND_DECIMALS: usize = 3;

fn is_second(token: &Token) -> bool {
    matches!(
        token,
        Token::Second | Token::SecondPadded | Token::ElapsedSecond | Token::ElapsedSecondPadded
    )
}

// IronXL: whether `token` can go with `General` in a section: `General`, a literal, a quoted
// text, an escaped character, a space of `_x` or `*x`, a color, a condition, or a currency tag.
fn is_general_literal(token: &Token) -> bool {
    matches!(
        token,
        Token::General
            | Token::Literal(_)
            | Token::Text(_)
            | Token::Ghost(_)
            | Token::Spacer(_)
            | Token::Color(_)
            | Token::Condition(..)
            | Token::Currency(_)
    )
}

// IronXL: whether `token` is a place of a denominator: a digit placeholder, or a digit from 1 to 9
// of a fixed denominator.
fn is_denominator_place(token: &TextToken) -> bool {
    matches!(token, TextToken::Digit(_) | TextToken::Denominator(_))
}

// IronXL: the places of the run of `tokens`: the kind of each digit placeholder, and each digit of
// a fixed denominator.
fn places(tokens: &[TextToken]) -> Vec<char> {
    tokens
        .iter()
        .filter_map(|token| match token {
            TextToken::Digit(digit) => Some(digit.kind),
            TextToken::Denominator(c) => Some(*c),
            _ => None,
        })
        .collect()
}

// IronXL: the start of the run of digit placeholders of `tokens` that ends before `end`.
fn digit_run_start(tokens: &[TextToken], end: usize) -> usize {
    tokens[..end]
        .iter()
        .rposition(|token| !matches!(token, TextToken::Digit(_)))
        .map_or(0, |at| at + 1)
}

// IronXL: the fraction section of `tokens`, whose `/` of the fraction is at `slash`, as Excel reads
// `# ?/?`. The numerator is the run of digit placeholders right before the `/`, and the
// denominator the run of places right after it. The run of digit placeholders before the
// numerator is the whole part. The other tokens must be literal parts: quoted text, a literal, an
// escaped character, a currency symbol, or a space of `_x` or `*x`. A section with another digit
// placeholder, with another digit of a denominator, with a denominator that mixes digits from 1 to 9 and digit
// placeholders, or with a second `/` after the fraction, is invalid.
fn fraction_part(
    mut tokens: Vec<TextToken>,
    slash: usize,
    color: Option<i32>,
    condition: Option<(Compare, f64)>,
) -> ParsePart {
    let numerator_start = digit_run_start(&tokens, slash);
    let denominator_end = slash
        + 1
        + tokens[slash + 1..]
            .iter()
            .take_while(|token| is_denominator_place(token))
            .count();
    let whole_end = tokens[..numerator_start]
        .iter()
        .rposition(|token| matches!(token, TextToken::Digit(_)))
        .map(|last| last + 1);
    let after = tokens.split_off(denominator_end);
    let denominator = places(&tokens[slash + 1..]);
    let numerator = places(&tokens[numerator_start..slash]);
    tokens.truncate(numerator_start);
    let (before, whole, between) = match whole_end {
        Some(end) => {
            let between = tokens.split_off(end);
            let start = digit_run_start(&tokens, end);
            let whole = places(&tokens[start..]);
            tokens.truncate(start);
            (tokens, Some(whole), between)
        }
        None => (tokens, None, vec![]),
    };
    let is_literal = |token: &TextToken| {
        matches!(
            token,
            TextToken::Literal(_) | TextToken::Text(_) | TextToken::Ghost(_) | TextToken::Spacer(_)
        )
    };
    if !before.iter().chain(&between).chain(&after).all(is_literal) {
        return ParsePart::Error(ErrorPart::default());
    }
    // IronXL: Excel refuses a fixed denominator with a digit placeholder, as `?/1?`, a digit from 1 to 9 after a digit
    // placeholder of a denominator, and a second `/` after the fraction, as `# ?/?/`.
    let fixed = matches!(denominator.first(), Some('1'..='9'));
    let mixed = denominator.iter().any(|place| match place {
        '?' | '#' => fixed,
        '1'..='9' => !fixed,
        _ => false,
    });
    if mixed
        || after
            .iter()
            .any(|token| matches!(token, TextToken::Literal('/')))
    {
        return ParsePart::Error(ErrorPart::default());
    }
    ParsePart::Fraction(FractionPart {
        color,
        condition,
        before,
        whole,
        between,
        numerator,
        denominator,
        after,
    })
}

// Numbers:
// [integer section][decimal point][fractional section][optional exponent]
// So #,##0.00 is valid but 0.00#,## is not.

impl Parser {
    pub fn new(format: &str) -> Self {
        let lexer = Lexer::new(format);
        let parts = vec![];
        Parser { parts, lexer }
    }
    pub fn parse(&mut self) {
        while self.lexer.peek_token() != Token::EOF {
            let part = self.parse_part();
            self.parts.push(part);
        }
    }

    // IronXL: an m or mm is a minute when the next date or time token is a second, as Excel reads it.
    // `next_token` is the token after the m; the lexer stands after it.
    fn is_before_second(&mut self, next_token: &Token) -> bool {
        if next_token.is_date_or_time() {
            return is_second(next_token);
        }
        if matches!(next_token, Token::EOF | Token::Separator | Token::ILLEGAL) {
            return false;
        }
        is_second(&self.lexer.peek_date_or_time_token())
    }

    fn parse_part(&mut self) -> ParsePart {
        let mut token = self.lexer.next_token();
        let mut digit_count = 0;
        let mut precision = 0;
        let mut is_date = false;
        let mut use_ampm = false;
        let mut is_number = false;
        let mut found_decimal_dot = false;
        let mut use_thousands = false;
        let mut comma = 0;
        let mut percent = 0;
        let mut last_token_is_digit = false;
        let mut last_token_is_second = false;
        let mut color = None;
        let mut condition = None;
        let mut tokens = vec![];
        let mut is_scientific = false;
        let mut scientific_minus = false;
        let mut exponent_digit_count = 0;
        let mut number = NumberState::Integer;
        let mut index = 0;
        let mut is_time = false;
        // IronXL: the count of tokens before `General`, and whether each other token of the section
        // is a literal part that can go with `General`.
        let mut general_at = None;
        let mut only_literals = true;
        // IronXL: the index in `tokens` of the `/` of a fraction, and whether the section has a
        // part that a fraction refuses: a point, a comma, a percent sign, or an exponent.
        let mut fraction_at = None;
        let mut has_number_part = false;

        while token != Token::EOF && token != Token::Separator {
            let mut next_token = self.lexer.next_token();
            let token_is_digit = token.is_digit();
            let token_is_second = is_second(&token);
            is_number = is_number || token_is_digit;
            let next_token_is_digit = next_token.is_digit();
            if token_is_digit {
                if is_scientific {
                    exponent_digit_count += 1;
                } else if found_decimal_dot {
                    precision += 1;
                } else {
                    digit_count += 1;
                }
            }
            if !is_general_literal(&token) {
                only_literals = false;
            }
            match token {
                Token::General => {
                    // IronXL: a second `General` in the section makes the section invalid.
                    if general_at.is_some() {
                        only_literals = false;
                    }
                    general_at = Some(tokens.len());
                }
                Token::Comma => {
                    has_number_part = true;
                    // If it is in between digit tokens then we use the thousand separator
                    if last_token_is_digit && next_token_is_digit {
                        use_thousands = true;
                    } else if digit_count > 0 || precision > 0 {
                        // IronXL: a comma after a digit placeholder after the point also divides
                        // the value by 1000, as Excel shows 123456789 with `.0,` as `123456.8`.
                        comma += 1;
                    } else {
                        // Before the number is just a literal.
                        tokens.push(TextToken::Literal(','));
                    }
                }
                Token::Percent => {
                    has_number_part = true;
                    tokens.push(TextToken::Literal('%'));
                    percent += 1;
                }
                Token::Period => {
                    has_number_part = true;
                    // IronXL: `.` and 1 to 3 `0` right after a second are the digits after the
                    // seconds, as Excel reads them. These `0` are not digits of a number. A `0`
                    // after them makes the date section invalid, as before.
                    let decimals = if last_token_is_second && next_token == Token::Zero {
                        1 + self.lexer.peek_zero_count()
                    } else {
                        0
                    };
                    if (1..=MAX_SECOND_DECIMALS).contains(&decimals) {
                        for _ in 1..decimals {
                            self.lexer.next_token();
                        }
                        tokens.push(TextToken::SecondDecimals(decimals));
                        next_token = self.lexer.next_token();
                    } else if (is_number || next_token.is_digit()) && !found_decimal_dot {
                        // IronXL: a point before the first digit placeholder is the decimal point
                        // too, as Excel reads `.0`.
                        tokens.push(TextToken::Period);
                        found_decimal_dot = true;
                        if number.is_integer() {
                            number = NumberState::Decimal;
                            index = 0;
                        }
                    } else {
                        tokens.push(TextToken::Literal('.'));
                    }
                }
                Token::Color(index) => {
                    color = Some(index);
                }
                Token::Condition(cmp, value) => {
                    condition = Some((cmp, value));
                }
                Token::Currency(symbol) => {
                    // IronXL: the symbol of a currency tag shows in its place, as text. Excel shows
                    // 5 with `[$€]General` as `€5` and 1234.5 with `#,##0.00 [$€-1]` as `1,234.50 €`.
                    tokens.push(TextToken::Text(symbol));
                }
                Token::QuestionMark => {
                    tokens.push(TextToken::Digit(Digit {
                        kind: '?',
                        index,
                        number,
                    }));
                    index += 1;
                }
                Token::Sharp => {
                    tokens.push(TextToken::Digit(Digit {
                        kind: '#',
                        index,
                        number,
                    }));
                    index += 1;
                }
                Token::Zero => {
                    tokens.push(TextToken::Digit(Digit {
                        kind: '0',
                        index,
                        number,
                    }));
                    index += 1;
                }
                Token::Literal(value) => {
                    if value == ':' {
                        is_time = true;
                    }
                    // IronXL: the first `/` right after a digit placeholder and right before a
                    // digit placeholder or a digit from 1 to 9 is the `/` of a fraction, as Excel
                    // reads `# ?/?` and `?/8`.
                    if value == '/'
                        && fraction_at.is_none()
                        && last_token_is_digit
                        && (next_token_is_digit || matches!(next_token, Token::Denominator(_)))
                    {
                        fraction_at = Some(tokens.len());
                    }
                    tokens.push(TextToken::Literal(value));
                }
                Token::Denominator(value) => {
                    tokens.push(TextToken::Denominator(value));
                }
                Token::Text(value) => {
                    tokens.push(TextToken::Text(value));
                }
                Token::Ghost(value) => {
                    tokens.push(TextToken::Ghost(value));
                }
                Token::Spacer(value) => {
                    tokens.push(TextToken::Spacer(value));
                }
                Token::Day => {
                    is_date = true;
                    tokens.push(TextToken::Day);
                }
                Token::DayPadded => {
                    is_date = true;
                    tokens.push(TextToken::DayPadded);
                }
                Token::DayNameShort => {
                    is_date = true;
                    tokens.push(TextToken::DayNameShort);
                }
                Token::DayName => {
                    is_date = true;
                    tokens.push(TextToken::DayName);
                }
                Token::MonthNameShort => {
                    is_date = true;
                    tokens.push(TextToken::MonthNameShort);
                }
                Token::MonthName => {
                    is_date = true;
                    tokens.push(TextToken::MonthName);
                }
                Token::Month => {
                    if is_time || self.is_before_second(&next_token) {
                        // minute
                        tokens.push(TextToken::Minute);
                    } else {
                        is_date = true;
                        tokens.push(TextToken::Month);
                    }
                }
                Token::MonthPadded => {
                    if is_time || self.is_before_second(&next_token) {
                        // minute padded
                        tokens.push(TextToken::MinutePadded);
                    } else {
                        is_date = true;
                        tokens.push(TextToken::MonthPadded);
                    }
                }
                Token::MonthLetter => {
                    is_date = true;
                    tokens.push(TextToken::MonthLetter);
                }
                Token::YearShort => {
                    is_date = true;
                    tokens.push(TextToken::YearShort);
                }
                Token::Year => {
                    is_date = true;
                    tokens.push(TextToken::Year);
                }
                Token::Hour => {
                    is_date = true;
                    is_time = true;
                    tokens.push(TextToken::Hour);
                }
                Token::HourPadded => {
                    is_date = true;
                    is_time = true;
                    tokens.push(TextToken::HourPadded);
                }
                Token::Second => {
                    is_date = true;
                    is_time = true;
                    tokens.push(TextToken::Second);
                }
                Token::SecondPadded => {
                    is_date = true;
                    is_time = true;
                    tokens.push(TextToken::SecondPadded);
                }
                Token::AMPM => {
                    is_date = true;
                    use_ampm = true;
                    tokens.push(TextToken::AMPM);
                }
                Token::AP(lower) => {
                    is_date = true;
                    use_ampm = true;
                    tokens.push(TextToken::AP(lower));
                }
                Token::Scientific => {
                    has_number_part = true;
                    if !is_scientific {
                        index = 0;
                        number = NumberState::Exponent;
                    }
                    is_scientific = true;
                }
                Token::ScientificMinus => {
                    has_number_part = true;
                    if !is_scientific {
                        index = 0;
                        number = NumberState::Exponent;
                    }
                    is_scientific = true;
                    scientific_minus = true;
                }
                Token::Separator => {}
                Token::Raw => {
                    tokens.push(TextToken::Raw);
                }
                Token::ILLEGAL => {
                    return ParsePart::Error(ErrorPart::default());
                }
                Token::EOF => {}
                Token::ElapsedHour => {
                    is_date = true;
                    is_time = true;
                    tokens.push(TextToken::ElapsedHour);
                }
                Token::ElapsedMinute => {
                    is_date = true;
                    is_time = true;
                    tokens.push(TextToken::ElapsedMinute);
                }
                Token::ElapsedSecond => {
                    is_date = true;
                    is_time = true;
                    tokens.push(TextToken::ElapsedSecond);
                }
                Token::ElapsedHourPadded => {
                    is_date = true;
                    is_time = true;
                    tokens.push(TextToken::ElapsedHourPadded);
                }
                Token::ElapsedMinutePadded => {
                    is_date = true;
                    is_time = true;
                    tokens.push(TextToken::ElapsedMinutePadded);
                }
                Token::ElapsedSecondPadded => {
                    is_date = true;
                    is_time = true;
                    tokens.push(TextToken::ElapsedSecondPadded);
                }
            }
            last_token_is_digit = token_is_digit;
            last_token_is_second = token_is_second;
            token = next_token;
        }
        // IronXL: Excel reads `@` only in the last section, with literal parts only, as in `0;@`
        // and `"x"@`. With a number or a date code in the section, as in `0 @`, `General @`, and
        // `yyyy@`, or in a section that a `;` ends, as in `@;0` and `@;`, Excel refuses the code.
        // A quoted `"@"` and an escaped `\@` are literal text, as in `0"@"` and `\@0`.
        let has_code = percent > 0
            || comma > 0
            || use_thousands
            || is_scientific
            || general_at.is_some()
            || tokens.iter().any(|token| {
                !matches!(
                    token,
                    TextToken::Literal(_)
                        | TextToken::Text(_)
                        | TextToken::Ghost(_)
                        | TextToken::Spacer(_)
                        | TextToken::Raw
                )
            });
        if tokens.iter().any(|token| matches!(token, TextToken::Raw))
            && (has_code || token == Token::Separator)
        {
            return ParsePart::Error(ErrorPart {
                text_placeholder: true,
            });
        }
        if let Some(at) = general_at {
            // IronXL: `General` goes with literal parts only, as Excel reads `"x"General`. With a
            // digit placeholder, a date part, or another code part, the section is invalid.
            if !only_literals {
                return ParsePart::Error(ErrorPart::default());
            }
            let after = tokens.split_off(at);
            return ParsePart::General(GeneralPart {
                condition,
                before: tokens,
                after,
            });
        }
        if is_date {
            if is_number {
                return ParsePart::Error(ErrorPart::default());
            }
            ParsePart::Date(DatePart {
                color,
                condition,
                use_ampm,
                tokens,
            })
        } else if let Some(slash) = fraction_at {
            // IronXL: a fraction goes with literal parts only. A point, a comma, a percent sign,
            // or an exponent makes the section invalid.
            if has_number_part {
                return ParsePart::Error(ErrorPart::default());
            }
            fraction_part(tokens, slash, color, condition)
        } else if tokens
            .iter()
            .any(|token| matches!(token, TextToken::Denominator(_)))
        {
            // IronXL: a digit from 1 to 9 outside a fixed denominator is not valid.
            ParsePart::Error(ErrorPart::default())
        } else {
            ParsePart::Number(NumberPart {
                color,
                condition,
                use_thousands,
                percent,
                comma,
                tokens,
                digit_count,
                precision,
                is_scientific,
                scientific_minus,
                exponent_digit_count,
            })
        }
    }
}
