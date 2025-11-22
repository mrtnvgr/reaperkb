use reaperkb::ReaperKB;
use std::{fs, path::PathBuf};

fn main() {
    let path = PathBuf::from("/home/user/.config/REAPER/reaper-kb.ini");
    let file = ReaperKB::load(&path).unwrap();

    for action in file.actions {
        println!("{}", action.description);
    }
}

// # scripts:
// # - add new scripts
// # - remove inaccessible scripts by checking if file exists
//
// # custom actions:
// # - add new actions
// # (compare actions by content and name)
//
// # keybinds:
// # - remove old
