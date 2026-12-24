// Port of FileSystemPathSuffix.cpp.

pub fn ArchiveEntrySuffix(path: &str) -> &str {
    match path.find('/') {
        Some(slash) => &path[slash + 1..],
        None => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_entry_suffix_after_first_slash() {
        assert_eq!(ArchiveEntrySuffix("dir/file.bin"), "file.bin");
        assert_eq!(ArchiveEntrySuffix("dir/sub/file.bin"), "sub/file.bin");
        assert_eq!(ArchiveEntrySuffix("file.bin"), "file.bin");
        assert_eq!(ArchiveEntrySuffix("/file.bin"), "file.bin");
        assert_eq!(ArchiveEntrySuffix(""), "");
    }
}
