//! The space a file really takes on disk, as Explorer shows it under "Size on disk".

use std::path::Path;

use ::windows::Win32::Foundation::{GetLastError, NO_ERROR};
use ::windows::Win32::Storage::FileSystem::{GetCompressedFileSizeW, INVALID_FILE_SIZE};
use ::windows::core::PCWSTR;

use super::path_encoding::to_extended_length_wide_path;

/// Asks the file system how many bytes `file_path` occupies on disk, or `None` when it cannot
/// say. Only reads the file's attributes; never opens it for reading or writing data.
///
/// Unlike the allocation size in a directory listing, this sees through Windows Overlay Filter
/// compression (`compact /exe`, `CompactOS`), whose content lives in a stream the listing does
/// not report.
pub(super) fn query_size_on_disk(file_path: &Path) -> Option<u64> {
    let wide_path = to_extended_length_wide_path(file_path);
    let mut high_part = 0_u32;

    // SAFETY: `wide_path` is null-terminated and outlives the call; `high_part` is a writable
    // u32 the function fills with the upper 32 bits of the size.
    let low_part =
        unsafe { GetCompressedFileSizeW(PCWSTR(wide_path.as_ptr()), Some(&raw mut high_part)) };

    // INVALID_FILE_SIZE is also a valid low part of a large size; only the last error tells
    // the two apart.
    // SAFETY: GetLastError only reads the calling thread's last error value.
    if low_part == INVALID_FILE_SIZE && unsafe { GetLastError() } != NO_ERROR {
        return None;
    }
    Some((u64::from(high_part) << 32) | u64::from(low_part))
}
