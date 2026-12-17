//! Bounded, non-executing Composer target detection.
use std::io::Read;

use serde_json::Value;

use crate::core::workspace::WorkspaceTarget;

const MAX_BYTES: usize = 256 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Detection {
    Defined {
        target: WorkspaceTarget,
        source: &'static str,
    },
    Pending {
        reason: &'static str,
        suggestion: Option<String>,
    },
}

pub fn detect_reader(reader: &mut impl Read, targets: &[WorkspaceTarget]) -> Detection {
    let mut bytes = Vec::new();
    if reader
        .take((MAX_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .is_err()
    {
        return pending("unavailable");
    }
    if bytes.len() > MAX_BYTES {
        return pending("limit");
    }
    let Ok(manifest) = serde_json::from_slice::<Value>(&bytes) else {
        return pending("invalid");
    };
    if !manifest.is_object()
        || ["/require", "/config", "/config/platform"]
            .iter()
            .any(|p| manifest.pointer(p).is_some_and(|v| !v.is_object()))
    {
        return pending("invalid");
    }
    let constraint = match manifest.pointer("/require/php") {
        None => None,
        Some(Value::String(s)) => match Constraint::parse(s) {
            Some(c) => Some(c),
            None => return pending("ambiguous"),
        },
        Some(_) => return pending("invalid"),
    };
    let (version, source) = match manifest.pointer("/config/platform/php") {
        Some(Value::String(s)) => {
            let Some(v) = Version::parse(s) else {
                return pending("invalid");
            };
            if constraint.is_some_and(|c| !c.accepts(v)) {
                return pending("incompatible");
            }
            (v, "platform")
        }
        Some(_) => return pending("invalid"),
        None => match constraint {
            Some(c) => (c.floor, c.source()),
            None => return pending("missing"),
        },
    };
    let php = format!("{}.{}", version.major, version.minor);
    if !targets.iter().any(|t| t.php_target == php) {
        return pending("incompatible");
    }
    let needs_laravel = |reason| Detection::Pending {
        reason,
        suggestion: Some(php.clone()),
    };
    let laravel = match manifest.pointer("/require/laravel~1framework") {
        None => None,
        Some(Value::String(s)) => match laravel_major(s) {
            Some(m) => Some(m),
            None => return needs_laravel("ambiguous"),
        },
        Some(_) => return needs_laravel("invalid"),
    };
    match targets
        .iter()
        .find(|t| t.php_target == php && t.laravel_major == laravel)
    {
        Some(target) => Detection::Defined {
            target: target.clone(),
            source,
        },
        None => needs_laravel("incompatible"),
    }
}

pub(crate) fn pending(reason: &'static str) -> Detection {
    Detection::Pending {
        reason,
        suggestion: None,
    }
}

fn number(s: &str) -> Option<u32> {
    if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) {
        s.parse().ok()
    } else {
        None
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

impl Version {
    fn parse(s: &str) -> Option<Self> {
        let mut parts = s.split('.');
        let major = number(parts.next()?)?;
        let minor = number(parts.next()?)?;
        let patch = match parts.next() {
            Some(p) => number(p)?,
            None => 0,
        };
        parts.next().is_none().then_some(Self {
            major,
            minor,
            patch,
        })
    }
}

#[derive(Clone, Copy)]
struct Constraint<'a> {
    floor: Version,
    op: &'a str,
    has_patch: bool,
}
impl<'a> Constraint<'a> {
    fn parse(s: &'a str) -> Option<Self> {
        let (op, raw) = if let Some(v) = s.strip_prefix(">=") {
            (">=", v)
        } else if let Some(v) = s.strip_prefix('^') {
            ("^", v)
        } else if let Some(v) = s.strip_prefix('~') {
            ("~", v)
        } else if let Some(v) = s.strip_suffix(".*") {
            if v.matches('.').count() != 1 {
                return None;
            }
            ("*", v)
        } else {
            ("=", s)
        };
        Some(Self {
            op,
            floor: Version::parse(raw)?,
            has_patch: raw.matches('.').count() == 2,
        })
    }
    fn source(self) -> &'static str {
        if matches!(self.op, "=" | "*") {
            "exact"
        } else {
            "minimum"
        }
    }
    fn accepts(self, v: Version) -> bool {
        let f = self.floor;
        if v < f {
            return false;
        }
        match self.op {
            "=" => v == f,
            "*" => v.major == f.major && v.minor == f.minor,
            "^" => {
                v.major == f.major
                    && (f.major != 0 || v.minor == f.minor && (f.minor != 0 || v.patch == f.patch))
            }
            "~" => v.major == f.major && (!self.has_patch || v.minor == f.minor),
            ">=" => true,
            _ => false,
        }
    }
}
fn laravel_major(s: &str) -> Option<u32> {
    if let Some(major) = s.strip_suffix(".*") {
        return number(major);
    }
    let raw = s.strip_prefix('^').unwrap_or(s);
    number(raw).or_else(|| Version::parse(raw).map(|v| v.major))
}
