use reaperkb::{ReaperKB, Script};
use std::path::PathBuf;

fn main() {
    let upstream_path = PathBuf::from("/home/user/.config/REAPER/reaper-kb.ini");
    let mut upstream = ReaperKB::load(&upstream_path).unwrap();

    let patch_path = PathBuf::from("test-patch.ini");
    let patch = ReaperKB::load(&patch_path).unwrap();

    // Remove inaccessible scripts
    upstream.scripts = upstream
        .scripts
        .into_iter()
        .filter(|(_, x)| script_exists(x))
        .collect();

    // Add new scripts
    for script in patch.scripts.into_values() {
        if upstream.scripts.contains_key(&script.path) {
            continue;
        }

        upstream.scripts.insert(script.path, script);
    }

    // Add new actions
    for action in patch.actions.into_values() {
        if upstream
            .actions
            .values()
            .any(|up| action.actions == up.actions)
        {
            continue;
        }

        upstream.actions.insert(action.actions, action);
    }

    // TODO: remove old keybinds

    // Add new keybinds (force replace upstream)
    upstream
        .keybinds
        .retain(|up| !patch.keybinds.iter().any(|pat| pat.key == up.key));
    upstream.keybinds.extend(patch.keybinds);

    println!("{}", upstream.into_text());
}

fn script_exists(script: &Script) -> bool {
    let path = PathBuf::from("/home/user/.config/REAPER/Scripts").join(&script.path);
    path.exists()
}
