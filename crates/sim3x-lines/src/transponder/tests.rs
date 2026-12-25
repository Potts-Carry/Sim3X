use super::*;

#[test]
fn a_code_goes_from_four_zeros_to_four_sevens() {
    assert_eq!(Code::new(0).map(Code::get), Ok(0));
    assert_eq!(Code::new(0o7777).map(Code::get), Ok(0o7777));
    for number in [0o10000, u16::MAX] {
        assert_eq!(Code::new(number), Err(Refused::CodeOutOfRange), "{number}");
    }
}

#[test]
fn a_code_has_the_digits_it_is_dialled_with_first_digit_first() {
    let code = Code::from_digits([1, 2, 0, 3]);
    assert_eq!(code, Code::new(0o1203));
    assert_eq!(code.map(Code::digits), Ok([1, 2, 0, 3]));
    assert_eq!(Code::VISUAL.digits(), [1, 2, 0, 0]);
}

#[test]
fn every_code_leads_back_to_itself_by_its_digits() {
    for number in 0..=0o7777 {
        let code = Code::new(number).unwrap();
        assert_eq!(Code::from_digits(code.digits()), Ok(code));
    }
}

#[test]
fn no_digit_of_a_code_is_above_seven() {
    for place in 0..4 {
        for digit in [8, 9, u8::MAX] {
            let mut digits = [0; 4];
            digits[place] = digit;
            let code = Code::from_digits(digits);
            assert_eq!(code, Err(Refused::CodeOutOfRange), "{digits:?}");
        }
    }
}

#[test]
fn an_altitude_of_zero_is_not_a_missing_one() {
    let told = |feet: Option<f64>| ToTransponder {
        pressure_altitude: feet.map(|feet| PressureAltitude::new(feet).unwrap()),
    };
    assert_ne!(told(None), told(Some(0.0)));
}
