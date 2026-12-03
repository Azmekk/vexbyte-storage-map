//! Maps the file attribute bits NTFS stores in `$STANDARD_INFORMATION` (the same values Win32
//! reports as `FILE_ATTRIBUTE_*`) and the reparse tag to node flags.

use std::time::{Duration, SystemTime};

use crate::file_tree::NodeFlags;

const HIDDEN: u32 = 0x0000_0002;
const SYSTEM: u32 = 0x0000_0004;
const SPARSE_FILE: u32 = 0x0000_0200;
const COMPRESSED: u32 = 0x0000_0800;
const OFFLINE: u32 = 0x0000_1000;
const RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;

const REPARSE_TAG_SYMLINK: u32 = 0xA000_000C;
const REPARSE_TAG_LX_SYMLINK: u32 = 0xA000_001D;
/// Windows Overlay Filter compression (`compact /exe`, `CompactOS`). The real content sits in the
/// `WofCompressedData` stream and the unnamed stream is an empty sparse stub, so the file must
/// not count as sparse: that would shrink it to nothing in folder totals.
pub(crate) const REPARSE_TAG_WOF: u32 = 0x8000_0017;
/// Name surrogate tags (junctions, mount points, symlinks) stand for another location.
const REPARSE_TAG_NAME_SURROGATE_BIT: u32 = 0x2000_0000;

/// Seconds between 1601-01-01 (the NTFS epoch) and 1970-01-01.
const SECONDS_FROM_NTFS_EPOCH_TO_UNIX_EPOCH: u64 = 11_644_473_600;
const NTFS_TICKS_PER_SECOND: u64 = 10_000_000;

pub(crate) fn node_flags_from_ntfs_attributes(
    file_attributes: u32,
    reparse_tag: Option<u32>,
    is_directory: bool,
) -> NodeFlags {
    let mut flags = NodeFlags::empty();
    flags.set(NodeFlags::HIDDEN, file_attributes & HIDDEN != 0);
    flags.set(NodeFlags::SYSTEM, file_attributes & SYSTEM != 0);
    flags.set(
        NodeFlags::SPARSE,
        file_attributes & SPARSE_FILE != 0 && reparse_tag != Some(REPARSE_TAG_WOF),
    );
    flags.set(NodeFlags::COMPRESSED, file_attributes & COMPRESSED != 0);

    // 0x40000 is not used here although Win32 reports it as FILE_ATTRIBUTE_RECALL_ON_OPEN: on
    // disk the same bit is FILE_ATTRIBUTE_EA, set on any record with extended attributes (Smart
    // App Control puts `$KERNEL.SMARTLOCKER.ORIGINCLAIM` on user folders), and Win32 hides that
    // meaning. An unpopulated cloud folder has no children in the MFT, so it shows up as an empty
    // folder even without the flag.
    let cloud_attributes = if is_directory {
        OFFLINE
    } else {
        OFFLINE | RECALL_ON_DATA_ACCESS
    };
    flags.set(
        NodeFlags::CLOUD_PLACEHOLDER,
        file_attributes & cloud_attributes != 0,
    );

    if let Some(tag) = reparse_tag {
        if tag == REPARSE_TAG_SYMLINK || tag == REPARSE_TAG_LX_SYMLINK {
            flags |= NodeFlags::SYMLINK;
        } else if tag & REPARSE_TAG_NAME_SURROGATE_BIT != 0 {
            flags |= NodeFlags::JUNCTION;
        }
    }

    flags
}

/// Converts an NTFS timestamp (100 ns ticks since 1601) into a `SystemTime`; times before 1970
/// become the Unix epoch, which the tree treats as unknown.
pub(crate) fn ntfs_time_to_system_time(ntfs_ticks: u64) -> SystemTime {
    let seconds = ntfs_ticks / NTFS_TICKS_PER_SECOND;
    let Some(seconds_since_unix_epoch) = seconds.checked_sub(SECONDS_FROM_NTFS_EPOCH_TO_UNIX_EPOCH)
    else {
        return SystemTime::UNIX_EPOCH;
    };
    let nanoseconds = u32::try_from((ntfs_ticks % NTFS_TICKS_PER_SECOND) * 100).unwrap_or(0);

    SystemTime::UNIX_EPOCH
        .checked_add(Duration::new(seconds_since_unix_epoch, nanoseconds))
        .unwrap_or(SystemTime::UNIX_EPOCH)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `FILE_ATTRIBUTE_EA` as stored in `$STANDARD_INFORMATION`.
    const HAS_EXTENDED_ATTRIBUTES: u32 = 0x0004_0000;

    #[test]
    fn maps_attributes_and_reparse_tags() {
        assert_eq!(
            node_flags_from_ntfs_attributes(HIDDEN | SYSTEM, None, false),
            NodeFlags::HIDDEN | NodeFlags::SYSTEM
        );
        assert_eq!(
            node_flags_from_ntfs_attributes(0, Some(0xA000_0003), true),
            NodeFlags::JUNCTION
        );
        assert_eq!(
            node_flags_from_ntfs_attributes(RECALL_ON_DATA_ACCESS, Some(0x9000_601A), false),
            NodeFlags::CLOUD_PLACEHOLDER
        );
        assert_eq!(
            node_flags_from_ntfs_attributes(RECALL_ON_DATA_ACCESS, Some(0x9000_601A), true),
            NodeFlags::empty(),
            "a synced cloud folder is an ordinary folder"
        );
    }

    #[test]
    fn extended_attributes_do_not_make_a_cloud_placeholder() {
        let directory = 0x0000_0010;
        let archive = 0x0000_0020;

        assert_eq!(
            node_flags_from_ntfs_attributes(directory | HAS_EXTENDED_ATTRIBUTES, None, true),
            NodeFlags::empty(),
            "a user folder with a Smart App Control origin claim is an ordinary folder"
        );
        assert_eq!(
            node_flags_from_ntfs_attributes(archive | HAS_EXTENDED_ATTRIBUTES, None, false),
            NodeFlags::empty(),
            "a file with extended attributes is an ordinary file"
        );
        assert_eq!(
            node_flags_from_ntfs_attributes(
                HAS_EXTENDED_ATTRIBUTES | RECALL_ON_DATA_ACCESS,
                Some(0x9000_601A),
                false
            ),
            NodeFlags::CLOUD_PLACEHOLDER,
            "a cloud file with extended attributes is still a placeholder"
        );
    }

    #[test]
    fn a_wof_compressed_file_is_not_sparse() {
        assert_eq!(
            node_flags_from_ntfs_attributes(SPARSE_FILE, None, false),
            NodeFlags::SPARSE
        );
        assert_eq!(
            node_flags_from_ntfs_attributes(SPARSE_FILE, Some(REPARSE_TAG_WOF), false),
            NodeFlags::empty(),
            "its sparse unnamed stream is only a stub for the compressed data"
        );
    }

    #[test]
    fn converts_ntfs_timestamps() {
        assert_eq!(
            ntfs_time_to_system_time(116_444_736_000_000_000),
            SystemTime::UNIX_EPOCH
        );
        assert_eq!(
            ntfs_time_to_system_time(116_444_736_020_000_000),
            SystemTime::UNIX_EPOCH + Duration::from_secs(2)
        );
        assert_eq!(ntfs_time_to_system_time(5), SystemTime::UNIX_EPOCH);
    }
}
