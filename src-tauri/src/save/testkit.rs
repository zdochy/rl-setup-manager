//! Helpers shared by the tests: a temporary TAGame folder and synthetic save files.

use super::crypto;
use super::files::{Group, list_groups};
use super::format::{self, SaveTree, Value, fixtures::*};
use super::guard::{SUPPORTED_HEADER, VERSIONS};
use super::settings::{self, PC};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

/// A fresh folder that stands for `TAGame`, removed on drop.
pub struct TempDir(pub PathBuf);

impl TempDir {
    pub fn new() -> Self {
        static N: AtomicU32 = AtomicU32::new(0);
        let d = std::env::temp_dir().join(format!(
            "rlsm-kit-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&d).unwrap();
        Self(d)
    }

    pub fn saves(&self) -> PathBuf {
        let d = self.0.join("SaveDataEpic").join("DBE_Production");
        fs::create_dir_all(&d).unwrap();
        d
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A tree the guard accepts: the six managed objects with their mapped versions.
pub fn good_tree(tick: i32) -> SaveTree {
    let mut t = sample_tree();
    t.header = SUPPORTED_HEADER;
    t.objects = vec![object(None, vec![prop("SaveTick", Value::Int(tick))])];
    for (class, version) in VERSIONS {
        let mut props = Vec::new();
        if class == &PC {
            props.push(prop("PCBindings", settings::encode_bindings(&[]).unwrap()));
        }
        if let Some(v) = version {
            props.push(prop("Version", Value::Int(*v)));
        }
        t.objects.push(object(Some(class), props));
    }
    t
}

/// `good_tree` with what a real profile also holds: objects we never manage (before, between
/// and after ours) and unknown properties inside the managed ones.
pub fn rich_tree(tick: i32) -> SaveTree {
    let extra = |n: i32| {
        let class = format!("TAGame.Unmanaged{n}_TA");
        object(
            Some(&class),
            vec![
                prop("Count", Value::Int(n)),
                prop("Title", Value::Str("caf\u{e9} \u{4e16}\u{754c}".into())),
                prop("Items", bindings(&[("Owned", "Item")])),
            ],
        )
    };
    let mut t = good_tree(tick);
    // After `Version`, the last property we know: anywhere else our own fields could not be
    // added, because their place would be unclear (see `settings::write`).
    for o in &mut t.objects {
        if o.props.last().is_some_and(|p| p.name == "Version") {
            o.props.push(prop("UnknownToUs", Value::Int(7)));
        }
    }
    t.objects.insert(1, extra(1));
    t.objects.insert(4, extra(2));
    t.objects.push(extra(3));
    t
}

pub fn file_of(t: &SaveTree) -> Vec<u8> {
    crypto::seal(&format::serialize(t).unwrap()).unwrap()
}

/// Writes the named files and returns the first account group found.
pub fn write_group(dir: &TempDir, trees: &[(&str, SaveTree)]) -> Group {
    for (name, t) in trees {
        fs::write(dir.saves().join(name), file_of(t)).unwrap();
    }
    list_groups(&dir.0).unwrap().remove(0)
}
