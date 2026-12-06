//! `dev.lindera.Mode` and `dev.lindera.Penalty`, which are values of Java:
//! a mode crosses JNI as five `int`s, `[decompose, kanji threshold, kanji
//! penalty, other threshold, other penalty]` (the penalty is ignored in the
//! normal mode).

use jni::Env;
use jni::objects::{JByteArray, JClass, JIntArray};
use lindera::mode::{Mode, Penalty};
use lindera_binding::parse_mode;

use crate::error::{NativeError, NativeResult, code};
use crate::text::utf8;

/// The five `int`s of a mode.
fn ints_of(mode: &Mode) -> [i32; 5] {
    match mode {
        Mode::Normal => {
            let penalty = Penalty::default();
            [
                0,
                penalty.kanji_penalty_length_threshold as i32,
                penalty.kanji_penalty_length_penalty,
                penalty.other_penalty_length_threshold as i32,
                penalty.other_penalty_length_penalty,
            ]
        }
        Mode::Decompose(penalty) => [
            1,
            penalty.kanji_penalty_length_threshold as i32,
            penalty.kanji_penalty_length_penalty,
            penalty.other_penalty_length_threshold as i32,
            penalty.other_penalty_length_penalty,
        ],
    }
}

/// The mode of five `int`s.
pub(crate) fn mode_of(ints: &[i32]) -> NativeResult<Mode> {
    let [
        decompose,
        kanji_threshold,
        kanji_penalty,
        other_threshold,
        other_penalty,
    ] = ints
    else {
        return Err(NativeError::new(
            code::INVALID_ARGUMENT,
            format!("a mode is 5 numbers, not {}", ints.len()),
        ));
    };
    if *decompose == 0 {
        return Ok(Mode::Normal);
    }
    let threshold = |value: i32, what: &str| {
        usize::try_from(value).map_err(|_| {
            NativeError::new(
                code::INVALID_ARGUMENT,
                format!("the {what} of the penalty is negative: {value}"),
            )
        })
    };
    Ok(Mode::Decompose(Penalty {
        kanji_penalty_length_threshold: threshold(*kanji_threshold, "kanji threshold")?,
        kanji_penalty_length_penalty: *kanji_penalty,
        other_penalty_length_threshold: threshold(*other_threshold, "other threshold")?,
        other_penalty_length_penalty: *other_penalty,
    }))
}

/// The mode a Java array of five `int`s gives.
pub(crate) fn mode_arg(env: &Env<'_>, ints: &JIntArray<'_>) -> NativeResult<Mode> {
    if ints.is_null() {
        return Err(NativeError::new(code::INVALID_ARGUMENT, "mode is null"));
    }
    let mut buffer = [0i32; 5];
    let length = ints.len(env)?;
    if length != 5 {
        return Err(NativeError::new(
            code::INVALID_ARGUMENT,
            format!("a mode is 5 numbers, not {length}"),
        ));
    }
    ints.get_region(env, 0, &mut buffer)?;
    mode_of(&buffer)
}

/// `Native.modeParse(byte[])`: the mode of a name, `normal` or `decompose`.
pub(crate) fn mode_parse<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    name: JByteArray<'local>,
) -> NativeResult<JIntArray<'local>> {
    let mode = parse_mode(&utf8(env, &name, "name")?)?;
    let ints = env.new_int_array(5)?;
    ints.set_region(env, 0, &ints_of(&mode))?;
    Ok(ints)
}

/// `Native.penaltyDefault()`: the default penalty of the decompose mode, as
/// the four `int`s after the first of a mode.
pub(crate) fn penalty_default<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<JIntArray<'local>> {
    let ints = env.new_int_array(4)?;
    ints.set_region(env, 0, &ints_of(&Mode::Decompose(Penalty::default()))[1..])?;
    Ok(ints)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mode_crosses_as_five_numbers() {
        assert_eq!(mode_of(&ints_of(&Mode::Normal)).unwrap(), Mode::Normal);
        let penalty = Penalty {
            kanji_penalty_length_threshold: 3,
            kanji_penalty_length_penalty: 4000,
            other_penalty_length_threshold: 8,
            other_penalty_length_penalty: 2000,
        };
        assert_eq!(
            ints_of(&Mode::Decompose(penalty.clone())),
            [1, 3, 4000, 8, 2000]
        );
        assert_eq!(
            mode_of(&[1, 3, 4000, 8, 2000]).unwrap(),
            Mode::Decompose(penalty)
        );
    }

    #[test]
    fn a_negative_threshold_is_an_invalid_argument() {
        let error = mode_of(&[1, -1, 0, 0, 0]).unwrap_err();
        assert_eq!(
            error.to_string(),
            "the kanji threshold of the penalty is negative: -1"
        );
        assert!(mode_of(&[1, 0]).is_err());
    }
}
