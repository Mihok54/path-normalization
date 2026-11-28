//! Path normalization: resolve `.` and `..` segments in a relative path.
//!
//! The normalizer works on byte strings and never touches the filesystem.
//! It only understands the syntactic form of a path, so it cannot resolve
//! symlinks or check whether a component actually exists.

/// Normalize a relative path by resolving `.` and `..` segments.
///
/// The result is a canonical relative path. Repeated separators are collapsed,
/// `.` segments are removed, and `..` segments cancel the preceding component.
/// A `..` that would escape the root is preserved as a leading `..` because
/// there is no parent directory to resolve it against.
///
/// # Examples
///
/// ```
/// use path_normalization::normalize;
///
/// assert_eq!(normalize("a/./b/../c"), "a/c");
/// assert_eq!(normalize("../a"), "../a");
/// assert_eq!(normalize("a/.."), ".");
/// ```
pub fn normalize(path: &str) -> String {
    // Work on bytes rather than chars: path separators are ASCII, and byte
    // slicing lets us avoid allocating a temporary segment list of Strings.
    let bytes = path.as_bytes();

    // Output is built as a byte vector and converted once at the end. This is
    // cheaper than repeatedly pushing to a String and keeps the logic simple.
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());

    // Number of leading `..` components already written to `out`. Once a real
    // component appears, later `..` segments can pop it instead of accumulating.
    let mut leading_dots = 0usize;

    // Whether any real component has been written. `..` before this point is
    // a leading parent reference; after it, `..` cancels the previous component.
    let mut has_component = false;

    let mut i = 0;
    while i < bytes.len() {
        // Skip separators. A run of `/` collapses to a single boundary.
        if bytes[i] == b'/' {
            i += 1;
            continue;
        }

        // Find the end of this segment.
        let start = i;
        while i < bytes.len() && bytes[i] != b'/' {
            i += 1;
        }
        let segment = &bytes[start..i];

        match segment {
            b"." => {
                // `.` contributes nothing to the canonical path.
            }
            b".." => {
                if has_component {
                    // Cancel the most recent real component. Find the previous
                    // separator by scanning backwards from the end of `out`.
                    // `out` never ends with a separator here, so this pops
                    // exactly one component.
                    while let Some(&last) = out.last() {
                        out.pop();
                        if last == b'/' {
                            break;
                        }
                    }
                    // If popping removed the only component, `has_component`
                    // must be cleared so a subsequent `..` is treated as leading.
                    if out.is_empty() {
                        has_component = false;
                    }
                } else {
                    // No real component to cancel: keep the `..` as a leading
                    // parent reference. We track how many we have written so
                    // that later real components do not confuse the count.
                    if !out.is_empty() {
                        out.push(b'/');
                    }
                    out.extend_from_slice(b"..");
                    leading_dots += 1;
                }
            }
            _ => {
                // A real component. Separate it from whatever precedes it.
                if !out.is_empty() {
                    out.push(b'/');
                }
                out.extend_from_slice(segment);
                has_component = true;
            }
        }
    }

    // `leading_dots` is currently unused for output, but keeping it documents
    // the invariant and makes the intent of the leading branch explicit.
    let _ = leading_dots;

    if out.is_empty() {
        // An empty input, or one consisting only of `.` and `/`, normalizes to
        // the current directory.
        return String::from(".");
    }

    // Safe because every byte we wrote came from a UTF-8 input slice or from
    // the ASCII literals above.
    String::from_utf8(out).expect("normalized path is valid UTF-8")
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn empty_path_is_current_directory() {
        assert_eq!(normalize(""), ".");
    }

    #[test]
    fn single_dot_is_current_directory() {
        assert_eq!(normalize("."), ".");
    }

    #[test]
    fn repeated_separators_collapse() {
        assert_eq!(normalize("a//b///c"), "a/b/c");
    }

    #[test]
    fn leading_separator_is_ignored() {
        assert_eq!(normalize("/a/b"), "a/b");
    }

    #[test]
    fn trailing_separator_is_ignored() {
        assert_eq!(normalize("a/b/"), "a/b");
    }

    #[test]
    fn dot_segments_are_removed() {
        assert_eq!(normalize("a/./b/./c"), "a/b/c");
    }

    #[test]
    fn dotdot_cancels_previous_component() {
        assert_eq!(normalize("a/b/../c"), "a/c");
    }

    #[test]
    fn dotdot_at_root_becomes_current_directory() {
        assert_eq!(normalize("a/.."), ".");
    }

    #[test]
    fn leading_dotdot_is_preserved() {
        assert_eq!(normalize("../a"), "../a");
    }

    #[test]
    fn multiple_leading_dotdot_are_preserved() {
        assert_eq!(normalize("../../a"), "../../a");
    }

    #[test]
    fn dotdot_can_cancel_a_leading_dotdot() {
        assert_eq!(normalize("../a/.."), "..");
    }

    #[test]
    fn only_dotdot_normalizes_to_dotdot() {
        assert_eq!(normalize(".."), "..");
    }

    #[test]
    fn complex_mixed_path() {
        assert_eq!(normalize("./a/../b/./c/../../d"), "d");
    }

    #[test]
    fn dotdot_cannot_escape_above_root() {
        assert_eq!(normalize("a/../../b"), "../b");
    }

    #[test]
    fn unicode_components_are_preserved() {
        assert_eq!(normalize("caf\u{e9}/./th\u{e9}"), "caf\u{e9}/th\u{e9}");
    }
}
