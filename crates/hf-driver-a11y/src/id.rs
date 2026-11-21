//! Typed ids. An id carries the snapshot generation it was issued in and an opaque backend handle.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

macro_rules! typed_id {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub struct $name {
            pub generation: u64,
            pub handle: String,
        }

        impl $name {
            pub fn new(generation: u64, handle: impl Into<String>) -> Self {
                Self {
                    generation,
                    handle: handle.into(),
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "g{}:{}", self.generation, self.handle)
            }
        }

        impl FromStr for $name {
            type Err = String;
            fn from_str(s: &str) -> Result<Self, String> {
                let rest = s.strip_prefix('g').ok_or_else(|| format!("bad id: {s}"))?;
                let (gen, handle) = rest.split_once(':').ok_or_else(|| format!("bad id: {s}"))?;
                let generation = gen.parse::<u64>().map_err(|_| format!("bad id: {s}"))?;
                if handle.is_empty() {
                    return Err(format!("bad id: {s}"));
                }
                Ok(Self {
                    generation,
                    handle: handle.to_string(),
                })
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.collect_str(self)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let text = String::deserialize(d)?;
                text.parse().map_err(serde::de::Error::custom)
            }
        }
    };
}

typed_id!(
    WindowId,
    "Id of a window, valid in one snapshot generation."
);
typed_id!(NodeId, "Id of a node, valid in one snapshot generation.");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let id = NodeId::new(3, "n7");
        assert_eq!(id.to_string(), "g3:n7");
        assert_eq!("g3:n7".parse::<NodeId>(), Ok(id));
        let json = serde_json::to_string(&WindowId::new(1, "w1")).unwrap();
        assert_eq!(json, "\"g1:w1\"");
        let back: WindowId = serde_json::from_str(&json).unwrap();
        assert_eq!(back, WindowId::new(1, "w1"));
    }

    #[test]
    fn rejects_malformed() {
        for bad in ["x", "g:", "gx:h", "g1:", "1:h", ""] {
            assert!(bad.parse::<NodeId>().is_err(), "{bad}");
        }
    }

    #[test]
    fn handle_may_contain_colons() {
        let id: NodeId = "g2:a:b".parse().unwrap();
        assert_eq!(id.handle, "a:b");
    }
}
