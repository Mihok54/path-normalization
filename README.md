# path-normalization

Resolves `.` and `..` segments in a relative path string to produce a canonical
relative path.

```rust
use path_normalization::normalize;

assert_eq!(normalize("a/./b/../c"), "a/c");
assert_eq!(normalize("../a"), "../a");
assert_eq!(normalize("a/.."), ".");
```

## Why this exists

Paths that come from user input, configuration files, or command-line arguments
routinely contain redundant segments such as `./` and `foo/../`. Before a path
can be compared, stored as a key, or joined with another path, those segments
should be removed so that equivalent paths have a single representation.

The trade-off is that this library is purely syntactic. It does not touch the
filesystem, so it cannot resolve symlinks or determine whether a component
exists. That makes it fast, deterministic, and usable in contexts where the
filesystem is unavailable, but it means the result is a normalized spelling of
the path rather than the real path of a file.

## The awkward edge

A `..` that would move above the root of the path has nothing to cancel. This
library preserves such segments as leading `..` components:

```rust
assert_eq!(normalize("a/../../b"), "../b");
assert_eq!(normalize("a/.."), ".");
```

An empty path, or a path consisting only of `.` and separators, normalizes to
`"."` (the current directory). Repeated separators are collapsed, and a leading
separator is ignored because the result is always relative.
