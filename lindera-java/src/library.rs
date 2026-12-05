//! The library itself: its version, its features, and the number of native
//! methods it registers.

use jni::Env;
use jni::objects::{JByteArray, JClass, JString};
use jni::sys::{jboolean, jint};

use crate::NATIVES;
use crate::error::NativeResult;
use crate::text::utf8;

/// The features of the library, by the names of the C API's
/// `lindera_has_feature`.
const FEATURES: [(&str, bool); 17] = [
    ("train", cfg!(feature = "train")),
    ("dependency", cfg!(feature = "dependency")),
    ("embed-ipadic", cfg!(feature = "embed-ipadic")),
    (
        "embed-ipadic-neologd",
        cfg!(feature = "embed-ipadic-neologd"),
    ),
    ("embed-unidic", cfg!(feature = "embed-unidic")),
    ("embed-unidic-cwj", cfg!(feature = "embed-unidic-cwj")),
    ("embed-unidic-csj", cfg!(feature = "embed-unidic-csj")),
    ("embed-sudachidict", cfg!(feature = "embed-sudachidict")),
    ("embed-jumandic", cfg!(feature = "embed-jumandic")),
    ("embed-ko-dic", cfg!(feature = "embed-ko-dic")),
    ("embed-cc-cedict", cfg!(feature = "embed-cc-cedict")),
    ("embed-jieba", cfg!(feature = "embed-jieba")),
    (
        "embed-dependency-ipadic",
        cfg!(feature = "embed-dependency-ipadic"),
    ),
    (
        "embed-dependency-unidic",
        cfg!(feature = "embed-dependency-unidic"),
    ),
    (
        "embed-dependency-unidic-cwj",
        cfg!(feature = "embed-dependency-unidic-cwj"),
    ),
    (
        "embed-dependency-unidic-csj",
        cfg!(feature = "embed-dependency-unidic-csj"),
    ),
    ("test-hooks", cfg!(feature = "test-hooks")),
];

/// Whether the library was built with a feature of that name.
pub(crate) fn has(name: &str) -> bool {
    FEATURES
        .iter()
        .any(|(feature, enabled)| *feature == name && *enabled)
}

/// `Native.version()`: the version of the library, which is that of Lindera.
pub(crate) fn version<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<JString<'local>> {
    Ok(env.new_string(env!("CARGO_PKG_VERSION"))?)
}

/// `Native.hasFeature(byte[])`.
pub(crate) fn has_feature<'local>(
    env: &mut Env<'local>,
    _class: JClass<'local>,
    name: JByteArray<'local>,
) -> NativeResult<jboolean> {
    Ok(has(&utf8(env, &name, "name")?))
}

/// `Native.registeredCount()`: the number of native methods `JNI_OnLoad`
/// registers, which a test compares with the native methods of Java.
pub(crate) fn registered_count<'local>(
    _env: &mut Env<'local>,
    _class: JClass<'local>,
) -> NativeResult<jint> {
    Ok(NATIVES.len() as jint)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_feature_is_known_by_its_name() {
        assert_eq!(has("train"), cfg!(feature = "train"));
        assert_eq!(has("test-hooks"), cfg!(feature = "test-hooks"));
        assert!(!has("no-such-feature"));
        assert!(!has(""));
    }
}
