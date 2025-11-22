// https://mespotin.uber.space/Ultraschall/Reaper-Filetype-Descriptions.html#Reaper-kb.ini

use configparser::ini::Ini;
use sha1::{Digest, Sha1};
use std::{
    path::{Path, PathBuf},
    string::String,
};
use url_matcher::matcher;

pub type Link = String;

pub struct Script {
    pub description: String,
    pub path: PathBuf,

    hash: String,
}

impl Script {
    pub fn new(description: String, path: PathBuf) -> Self {
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        let hash = hex::encode(Sha1::digest(&name));

        Self {
            description,
            path,
            hash,
        }
    }

    pub fn from_entry(entry: &str) -> Option<Self> {
        const SCHEMA: &str = "SCR 4 0 RS:hash \":description\" :path";

        let data = matcher(SCHEMA, entry).ok()?;

        let description = (*data.get("description")?).to_owned();
        let hash = (*data.get("hash")?).to_owned();
        let path = (*data.get("path")?).to_owned();

        Some(Self {
            description,
            path: path.into(),
            hash,
        })
    }

    pub fn to_entry(self) -> String {
        let hash = self.hash;
        let description = self.description;
        let path = self.path.display();

        format!("SCR 4 0 RS{hash} \"{description}\" {path}")
    }
}

pub struct Action {
    pub description: String,
    pub actions: Vec<Link>,

    hash: String,
}

impl Action {
    pub fn new(description: String, actions: Vec<Link>) -> Self {
        let hash = hex::encode(Sha1::digest(&description));

        Self {
            description,
            actions,
            hash,
        }
    }

    pub fn from_entry(entry: &str) -> Option<Self> {
        const SCHEMA: &str = "ACT 0 0 \":hash\" \":description\" :actions";

        let data = matcher(SCHEMA, entry).ok()?;

        let description = (*data.get("description")?).to_owned();
        let hash = (*data.get("hash")?).to_owned();

        let actions: Vec<Link> = (*data.get("actions")?)
            .split(' ')
            .map(str::to_owned)
            .collect();

        Some(Self {
            description,
            actions,
            hash,
        })
    }

    pub fn to_entry(self) -> String {
        let hash = self.hash;
        let description = self.description;

        let actions: Vec<String> = self
            .actions
            .iter()
            .map(std::string::ToString::to_string)
            .collect();

        let actions = actions.join(" ");

        format!("ACT 0 0 \"{hash}\" \"{description}\" {actions}")
    }
}

pub struct Keybind {
    pub key: String,
    pub action: String,
}

impl Keybind {
    pub fn from_entry(entry: &str) -> Option<Self> {
        let parts: Vec<&str> = entry.split(' ').collect();

        if *(parts.first()?) != "KEY" {
            return None;
        }

        let key = parts.get(1..2)?.join(" ");
        let action = parts.get(2..)?.join(" ");

        Some(Self { key, action })
    }

    pub fn to_entry(self) -> String {
        let key = self.key;
        let action = self.action;

        format!("KEY {key} {action}")
    }
}

pub struct ReaperKB {
    pub actions: Vec<Action>,
    pub scripts: Vec<Script>,
    pub keybinds: Vec<Keybind>,
}

impl ReaperKB {
    pub fn load(path: &Path) -> Option<Self> {
        let mut ini = Ini::new();
        ini.load(path).ok()?;

        let map = ini.get_map()?;
        let content: Vec<String> = map.get("DEFAULT")?.clone().into_keys().collect();

        let mut actions = vec![];
        let mut scripts = vec![];
        let mut keybinds = vec![];

        for line in content {
            if line.is_empty() {
                continue;
            }

            eprintln!("{line}");

            match &line[0..3] {
                "ACT" => actions.push(line),
                "SCR" => scripts.push(line),
                "KEY" => keybinds.push(line),
                _ => return None,
            }
        }

        let actions: Option<Vec<Action>> = actions
            .iter()
            .map(String::as_str)
            .map(Action::from_entry)
            .collect();

        let scripts: Option<Vec<Script>> = scripts
            .iter()
            .map(String::as_str)
            .map(Script::from_entry)
            .collect();

        let keybinds: Option<Vec<Keybind>> = keybinds
            .iter()
            .map(String::as_str)
            .map(Keybind::from_entry)
            .collect();

        Some(Self {
            actions: actions?,
            scripts: scripts?,
            keybinds: keybinds?,
        })
    }

    // TODO: impl Display
}
