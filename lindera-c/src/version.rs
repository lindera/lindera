//! The versions of the library, and the features it was built with.

use std::ffi::c_char;

use crate::string::text_arg;

/// The major version of Lindera this header belongs to.
pub const LINDERA_VERSION_MAJOR: u32 = 7;
/// The minor version of Lindera this header belongs to.
pub const LINDERA_VERSION_MINOR: u32 = 6;
/// The patch version of Lindera this header belongs to.
pub const LINDERA_VERSION_PATCH: u32 = 0;
/// The version of the binary interface this header describes. A library
/// agrees with the header when `lindera_abi_version` returns this value. It
/// changes when a function is removed or changes its arguments, or when a
/// struct or a constant of the header changes.
pub const LINDERA_ABI_VERSION: u32 = 2;

/// Reads a decimal number at compile time.
///
/// # Arguments
///
/// * `text` - Digits.
///
/// # Returns
///
/// The number. The build fails on anything but digits.
const fn decimal(text: &str) -> u32 {
    let bytes = text.as_bytes();
    assert!(!bytes.is_empty());
    let mut value = 0;
    let mut i = 0;
    while i < bytes.len() {
        assert!(bytes[i].is_ascii_digit());
        value = value * 10 + (bytes[i] - b'0') as u32;
        i += 1;
    }
    value
}

// cbindgen does not evaluate `env!`, so the constants above are literals.
// The build fails when they are not the version of the package
// (scripts/bump-up-version.sh writes them).
const _: () = assert!(decimal(env!("CARGO_PKG_VERSION_MAJOR")) == LINDERA_VERSION_MAJOR);
const _: () = assert!(decimal(env!("CARGO_PKG_VERSION_MINOR")) == LINDERA_VERSION_MINOR);
const _: () = assert!(decimal(env!("CARGO_PKG_VERSION_PATCH")) == LINDERA_VERSION_PATCH);
// `lindera_version_number` gives the minor and the patch version two decimal
// digits each.
const _: () = assert!(LINDERA_VERSION_MINOR < 100 && LINDERA_VERSION_PATCH < 100);

/// The features a build can have, with whether this one has them.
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

/// The version of Lindera, as text that ends with a NUL (for example
/// `"1.2.3"`). The text is static.
#[unsafe(no_mangle)]
pub extern "C" fn lindera_version() -> *const c_char {
    guard_or!(std::ptr::null(), {
        concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
    })
}

/// The version of Lindera as one number: `major * 10000 + minor * 100 +
/// patch` (10203 for 1.2.3), which is
/// `LINDERA_VERSION_MAJOR * 10000 + LINDERA_VERSION_MINOR * 100 +
/// LINDERA_VERSION_PATCH` of the header the library was built with.
#[unsafe(no_mangle)]
pub extern "C" fn lindera_version_number() -> u32 {
    guard_or!(0, {
        LINDERA_VERSION_MAJOR * 10000 + LINDERA_VERSION_MINOR * 100 + LINDERA_VERSION_PATCH
    })
}

/// The version of the binary interface of the library. A program compares it
/// with `LINDERA_ABI_VERSION` of the header it was compiled with, and does
/// not use a library that returns another value.
#[unsafe(no_mangle)]
pub extern "C" fn lindera_abi_version() -> u32 {
    guard_or!(0, { LINDERA_ABI_VERSION })
}

/// Tells whether the library was built with a feature: `"train"`,
/// `"dependency"`, `"embed-<dictionary>"` (for example `"embed-ipadic"`) or
/// `"embed-dependency-<dictionary>"`.
/// The library has the same functions in every build; one that needs a
/// feature the build lacks returns `LINDERA_STATUS_RUNTIME`.
///
/// `name` is `name_len` bytes of UTF-8. `false` for a name that is no
/// feature.
///
/// # Safety
///
/// `name` is null with a `name_len` of 0, or points to `name_len` readable
/// bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lindera_has_feature(name: *const u8, name_len: usize) -> bool {
    guard_or!(false, {
        // SAFETY: by the contract of this function.
        match unsafe { text_arg("name", name, name_len) } {
            Ok(name) => FEATURES
                .iter()
                .any(|(feature, enabled)| *feature == name && *enabled),
            Err(_) => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::CStr;

    use super::*;

    /// Asks the library for a feature by its name.
    fn has(name: &str) -> bool {
        // SAFETY: the pointer and the length are those of `name`.
        unsafe { lindera_has_feature(name.as_ptr(), name.len()) }
    }

    #[test]
    fn the_version_is_the_version_of_the_package() {
        // SAFETY: the function returns static text that ends with a NUL.
        let version = unsafe { CStr::from_ptr(lindera_version()) }
            .to_str()
            .unwrap();
        assert_eq!(version, env!("CARGO_PKG_VERSION"));
        assert_eq!(
            version,
            format!("{LINDERA_VERSION_MAJOR}.{LINDERA_VERSION_MINOR}.{LINDERA_VERSION_PATCH}")
        );
        let number = lindera_version_number();
        assert_eq!(number / 10000, LINDERA_VERSION_MAJOR);
        assert_eq!(number / 100 % 100, LINDERA_VERSION_MINOR);
        assert_eq!(number % 100, LINDERA_VERSION_PATCH);
        assert_eq!(lindera_abi_version(), LINDERA_ABI_VERSION);
    }

    #[test]
    fn decimal_reads_digits() {
        assert_eq!(decimal("0"), 0);
        assert_eq!(decimal("7"), 7);
        assert_eq!(decimal("120"), 120);
    }

    #[test]
    fn has_feature_follows_the_build() {
        assert_eq!(has("train"), cfg!(feature = "train"));
        assert_eq!(has("dependency"), cfg!(feature = "dependency"));
        assert_eq!(has("embed-ipadic"), cfg!(feature = "embed-ipadic"));
        assert_eq!(has("test-hooks"), cfg!(feature = "test-hooks"));
        assert!(!has(""));
        assert!(!has("Train"));
        assert!(!has("no-such-feature"));
        // SAFETY: a null pointer with a length of 0 is allowed, and the
        // bytes of the second call are those of the array.
        unsafe {
            assert!(!lindera_has_feature(std::ptr::null(), 0));
            let not_utf8 = [0xff, 0xfe];
            assert!(!lindera_has_feature(not_utf8.as_ptr(), not_utf8.len()));
        }
    }

    #[test]
    fn every_feature_of_the_manifest_can_be_asked_for() {
        // The names of `[features]` in Cargo.toml, without `default`, the
        // marker `capi` of cargo-c, and the group `embed-cjk`, which only
        // turns other features on.
        // A checkout on Windows can have CRLF line endings.
        let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
            .unwrap()
            .replace("\r\n", "\n");
        let features = manifest
            .split("\n[features]\n")
            .nth(1)
            .expect("Cargo.toml has no [features]")
            .split("\n[")
            .next()
            .unwrap();
        let mut names: Vec<&str> = features
            .lines()
            .filter(|line| !line.starts_with([' ', '#', ']']) && line.contains(" = "))
            .map(|line| line.split(" = ").next().unwrap())
            .filter(|name| !matches!(*name, "default" | "capi" | "embed-cjk"))
            .collect();
        names.sort_unstable();
        let mut known: Vec<&str> = FEATURES.iter().map(|(name, _)| *name).collect();
        known.sort_unstable();
        assert_eq!(names, known);
    }

    #[test]
    fn the_group_embed_cjk_turns_on_the_features_that_can_be_asked_for() {
        // `lindera_has_feature` looks at the features of this crate. A group
        // that turned on those of the crate `lindera` alone would embed the
        // dictionaries, and the function would say that they are not there
        // (#1775). The same table is in lindera-java.
        for manifest in ["Cargo.toml", "../lindera-java/Cargo.toml"] {
            let text = std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(manifest),
            )
            .unwrap();
            let members: Vec<&str> = text
                .split("\nembed-cjk = [")
                .nth(1)
                .expect("the manifest has no embed-cjk")
                .split(']')
                .next()
                .unwrap()
                .split(',')
                .map(|member| member.trim().trim_matches('"'))
                .filter(|member| !member.is_empty())
                .collect();
            assert_eq!(
                members,
                ["embed-ipadic", "embed-ko-dic", "embed-jieba"],
                "{manifest}"
            );
        }
    }
}
