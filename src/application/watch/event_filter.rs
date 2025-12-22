use std::path::Path;

pub trait EventFilter {
    fn is_temporary_relative_path(&self, relative_path: &Path) -> bool {
        let Some(name) = relative_path.file_name().and_then(|s| s.to_str()) else {
            return false;
        };

        if name == ".DS_Store" || name == "4913" {
            return true;
        }

        if name.starts_with("~$") || name.starts_with(".~") || name.starts_with(".#") {
            return true;
        }

        if name.starts_with(".goutputstream-") {
            return true;
        }

        if name.ends_with('~') {
            return true;
        }

        if name.starts_with('#') && name.ends_with('#') && name.len() >= 2 {
            return true;
        }

        matches!(
            self.extension(relative_path),
            "swp" | "swo" | "swx" | "tmp" | "temp" | "bak" | "part" | "crdownload"
        )
    }

    fn extension<'a>(&self, path: &'a Path) -> &'a str {
        path.extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
    }
}

#[derive(Debug, Default)]
pub struct DefaultEventFilter;

impl DefaultEventFilter {
    pub fn new() -> Self {
        Self
    }
}

impl EventFilter for DefaultEventFilter {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn detects_temporary_files() {
        let filter = DefaultEventFilter::new();

        for name in [
            ".DS_Store",
            "4913",
            "~$foo.docx",
            ".#foo",
            ".~lock.foo#",
            ".goutputstream-ABC",
            "foo~",
            "#foo#",
            "foo.swp",
            "foo.tmp",
            "foo.temp",
            "foo.bak",
            "foo.part",
            "foo.crdownload",
        ] {
            assert!(
                filter.is_temporary_relative_path(Path::new(name)),
                "name={name}"
            );
        }
    }

    #[test]
    fn allows_normal_files() {
        let filter = DefaultEventFilter::new();

        for name in ["foo.txt", "bar.json", "baz", "dir/file.md"] {
            assert!(
                !filter.is_temporary_relative_path(Path::new(name)),
                "name={name}"
            );
        }
    }
}
