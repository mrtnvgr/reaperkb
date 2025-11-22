use reaperkb::ReaperKB;
use std::fs;

fn main() {
    let text = fs::read_to_string("/home/user/.config/REAPER/reaper-kb.ini").unwrap();
    let file = ReaperKB::load(&text).unwrap();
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
