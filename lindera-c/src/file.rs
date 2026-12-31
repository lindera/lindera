//! Files at the boundary: a name and a content the caller passes, in place of
//! the path of a file.

use lindera_binding::CoreResult;

use crate::string::{LinderaStr, slice_arg, text_arg};

/// A file in memory: its name, and its content as `content_len` bytes at
/// `content`. A function that takes files reads them during the call alone
/// and copies what it keeps, so the caller can free the contents when it
/// returns.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LinderaFile {
    /// The name of the file, without a directory (for example `dict.trie`).
    pub name: LinderaStr,
    /// The first byte of the content, or null when `content_len` is 0. The
    /// content is any bytes, not only UTF-8.
    pub content: *const u8,
    /// The number of bytes of the content.
    pub content_len: usize,
}

// The layout is part of the binary interface: a change here goes with a new
// LINDERA_ABI_VERSION. The C tests assert the same size.
#[cfg(target_pointer_width = "64")]
const _: () = assert!(size_of::<LinderaFile>() == 32 && align_of::<LinderaFile>() == 8);

/// Reads the files a caller passed as an array, and copies their contents.
///
/// # Arguments
///
/// * `name` - The name of the argument, for the message of an error.
/// * `files` - The first of `len` files. Null is no file when `len` is 0.
/// * `len` - The number of files.
///
/// # Returns
///
/// The name of each file with a copy of its content, or an invalid-argument
/// error when the array is not valid (see [`slice_arg`]), a name is not (see
/// [`text_arg`]) or a content is not (see [`slice_arg`]), with the index of
/// the file and the field in the message.
///
/// # Safety
///
/// When `files` is not null, it points to `len` readable files. The name and
/// the content of each are null with a length of 0 or point to that many
/// readable bytes. The names are readable for as long as the result is used,
/// and the contents during the call.
pub(crate) unsafe fn files_arg<'a>(
    name: &str,
    files: *const LinderaFile,
    len: usize,
) -> CoreResult<Vec<(&'a str, Vec<u8>)>> {
    // SAFETY: by the contract of this function.
    unsafe { slice_arg(name, files, len) }?
        .iter()
        .enumerate()
        .map(|(index, file)| {
            // SAFETY: by the contract of this function.
            let file_name = unsafe {
                text_arg(
                    format_args!("{name}[{index}].name"),
                    file.name.ptr,
                    file.name.len,
                )
            }?;
            // SAFETY: by the contract of this function.
            let content = unsafe {
                slice_arg(
                    format_args!("{name}[{index}].content"),
                    file.content,
                    file.content_len,
                )
            }?;
            Ok((file_name, content.to_vec()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use lindera_binding::ErrorKind;

    use super::*;

    /// A file a caller passes, whose name and content the test keeps alive.
    fn file(name: &[u8], content: &[u8]) -> LinderaFile {
        LinderaFile {
            name: LinderaStr {
                ptr: name.as_ptr(),
                len: name.len(),
            },
            content: content.as_ptr(),
            content_len: content.len(),
        }
    }

    /// Reads `files`; the message of the error, which has to be of an
    /// invalid argument.
    fn refused(files: &[LinderaFile]) -> String {
        // SAFETY: the pointers of a file that are read are those of live
        // bytes.
        let err = unsafe { files_arg("files", files.as_ptr(), files.len()) }.unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidArgument);
        err.message().to_string()
    }

    #[test]
    fn files_arg_gives_each_name_with_a_copy_of_its_content() {
        // Not UTF-8: the content of a file is any bytes.
        let content = vec![0xff, 0x00, 0xfe];
        let files = [
            file(b"dict.trie", &content),
            LinderaFile {
                name: LinderaStr::borrow("empty"),
                content: std::ptr::null(),
                content_len: 0,
            },
        ];
        // SAFETY: the pointers are those of live bytes, or null with a
        // length of 0.
        let read = unsafe { files_arg("files", files.as_ptr(), files.len()) }.unwrap();
        // Under Miri, a read of the freed content would fail the test.
        drop(content);
        assert_eq!(
            read,
            [("dict.trie", vec![0xff, 0x00, 0xfe]), ("empty", Vec::new())]
        );
    }

    #[test]
    fn files_arg_reads_null_as_no_file() {
        // SAFETY: a null pointer is not read.
        let read = unsafe { files_arg("files", std::ptr::null(), 0) }.unwrap();
        assert!(read.is_empty());

        // SAFETY: a null pointer is not read.
        let err = unsafe { files_arg("files", std::ptr::null(), 2) }.unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidArgument);
        assert_eq!(err.message(), "files is null with a length of 2");
    }

    #[test]
    fn files_arg_names_the_file_and_the_field_that_are_not_valid() {
        let good = file(b"metadata.json", b"{}");

        let message = refused(&[good, file(&[0xe6, 0x9d], b"")]);
        assert!(
            message.starts_with("files[1].name is not valid UTF-8"),
            "{message}"
        );

        let mut bad = good;
        bad.name.ptr = std::ptr::null();
        assert_eq!(
            refused(&[good, bad]),
            "files[1].name is null with a length of 13"
        );

        let mut bad = good;
        bad.content = std::ptr::null();
        assert_eq!(
            refused(&[good, good, bad]),
            "files[2].content is null with a length of 2"
        );
    }
}
