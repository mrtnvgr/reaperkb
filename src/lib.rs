// https://mespotin.uber.space/Ultraschall/Reaper-Filetype-Descriptions.html#Reaper-kb.ini
use configparser::ini::{Ini, IniDefault};
use regex::Regex;
use std::borrow::ToOwned;
use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::LazyLock;

pub struct Actions(pub Vec<String>);

impl FromStr for Actions {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let raw = s.split(' ').map(ToOwned::to_owned).collect();
        Ok(Self(raw))
    }
}

impl fmt::Display for Actions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.join(" "))
    }
}

macro_rules! regex_struct {
    (
        $name:ident { $($vis:vis $field:ident : $type:ty),* $(,)? },
        $regex:expr,
        $entry:expr $(,)?
    ) => {
        pub struct $name {
            $($vis $field: $type),*
        }

        impl $name {
            pub fn from_entry(entry: &str) -> Option<Self> {
                static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new($regex).unwrap());

                let captures = RE.captures(entry)?;

                $(
                    let $field = captures.name(stringify!($field))?.as_str().parse().ok()?;
                )*

                Some(Self { $($field),* })
            }

            pub fn into_entry(self) -> String {
                $(
                    let $field = self.$field;
                )*

                $entry
            }
        }
    };
}

regex_struct!(
    Action {
        pub description: String,
        pub actions: Actions,
        pub section_id: String,

        hash: String,
    },
    r#"ACT 0 (?<section_id>.+) "(?<hash>[A-Za-z0-9]+)" "(?<description>[^"]+)" (?<actions>.+)"#,
    format!(r#"ACT 0 {section_id} "{hash}" "{description}" {actions}"#),
);

regex_struct!(
    Script {
        pub description: String,
        pub path: PathBuf,
        pub section_id: String,

        hash: String,
    },
    r#"SCR 4 (?<section_id>.+) RS(?<hash>.+) "(?<description>[^"]+)" (?<path>.+)"#,
    format!(r#"SCR 4 {section_id} RS{hash} "{description}" {}"#, path.to_string_lossy()),
);

regex_struct!(
    Keybind {
        pub key: String,
        pub action: String,
    },
    "KEY (?<key>.+ .+) (?<action>.+)",
    format!("KEY {key} {action}"),
);

pub struct ReaperKB {
    pub actions: Vec<Action>,
    pub scripts: Vec<Script>,
    pub keybinds: Vec<Keybind>,
}

impl ReaperKB {
    pub fn load(path: &Path) -> Option<Self> {
        let mut parser_options = IniDefault::default();
        parser_options.case_sensitive = true;
        parser_options.delimiters = vec!['='];

        let mut ini = Ini::new_from_defaults(parser_options);

        ini.load(path).ok()?;

        let map = ini.get_map()?;
        let content: Vec<String> = map.get("default")?.clone().into_keys().collect();

        let mut actions = vec![];
        let mut scripts = vec![];
        let mut keybinds = vec![];

        for line in content {
            if line.is_empty() {
                continue;
            }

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

    pub fn into_text(self) -> String {
        let mut lines = vec![];

        macro_rules! add {
            ($field:ident) => {
                let $field: Vec<String> = self.$field.into_iter().map(|x| x.into_entry()).collect();
                lines.extend_from_slice(&$field);
            };
        }

        add!(actions);
        add!(scripts);
        add!(keybinds);

        lines.join("\n")
    }
}
