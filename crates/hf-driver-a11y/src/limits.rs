//! Read limits: requested values are clamped to hard caps and the clamping is reported.

/// Default and hard caps.
pub struct Caps;

impl Caps {
    pub const DEFAULT_DEPTH: usize = 8;
    pub const DEFAULT_NODES: usize = 500;
    pub const MAX_DEPTH: usize = 32;
    pub const MAX_NODES: usize = 5000;
    /// Serialized size of one response, in bytes.
    pub const MAX_BYTES: usize = 256 * 1024;
    /// Nodes visited while searching, matched or not.
    pub const MAX_VISIT: usize = 50_000;
}

/// Requested limits; `None` means the default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Limits {
    pub depth: Option<usize>,
    pub nodes: Option<usize>,
}

/// Limits after clamping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resolved {
    pub depth: usize,
    pub nodes: usize,
    pub clamped: bool,
}

impl Limits {
    pub fn resolve(&self) -> Resolved {
        let (depth, d) = clamp(self.depth, Caps::DEFAULT_DEPTH, Caps::MAX_DEPTH);
        let (nodes, n) = clamp(self.nodes, Caps::DEFAULT_NODES, Caps::MAX_NODES);
        Resolved {
            depth,
            nodes,
            clamped: d || n,
        }
    }
}

fn clamp(requested: Option<usize>, default: usize, max: usize) -> (usize, bool) {
    match requested {
        None => (default, false),
        Some(v) if v > max => (max, true),
        Some(0) => (1, false),
        Some(v) => (v, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let r = Limits::default().resolve();
        assert_eq!((r.depth, r.nodes, r.clamped), (8, 500, false));
    }

    #[test]
    fn below_caps_kept() {
        let r = Limits {
            depth: Some(3),
            nodes: Some(10),
        }
        .resolve();
        assert_eq!((r.depth, r.nodes, r.clamped), (3, 10, false));
    }

    #[test]
    fn above_caps_clamped_and_flagged() {
        let r = Limits {
            depth: Some(1000),
            nodes: Some(1_000_000),
        }
        .resolve();
        assert_eq!((r.depth, r.nodes, r.clamped), (32, 5000, true));
    }

    #[test]
    fn zero_is_one() {
        let r = Limits {
            depth: Some(0),
            nodes: Some(0),
        }
        .resolve();
        assert_eq!((r.depth, r.nodes), (1, 1));
    }
}
