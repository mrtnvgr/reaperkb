// https://mespotin.uber.space/Ultraschall/Reaper-Filetype-Descriptions.html#Reaper-kb.ini
use configparser::ini::{Ini, IniDefault};
use regex::Regex;
use std::borrow::ToOwned;
use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::LazyLock;

#[derive(PartialEq, Eq)]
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
        #[derive(PartialEq, Eq)]
        pub struct $name {
            $($vis $field: $type),*
        }

        impl $name {
            pub fn from_entry<T: AsRef<str>>(entry: T) -> Option<Self> {
                static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new($regex).unwrap());

                let captures = RE.captures(entry.as_ref())?;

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
    pub actions: HashMap<Actions, Action>,
    pub scripts: HashMap<PathBuf, Script>,
    pub keybinds: HashMap<String, Keybind>,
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

        let mut action_list = vec![];
        let mut script_list = vec![];
        let mut keybind_list = vec![];

        for line in content {
            if line.is_empty() {
                continue;
            }

            match &line[0..3] {
                "ACT" => action_list.push(line),
                "SCR" => script_list.push(line),
                "KEY" => keybind_list.push(line),
                _ => return None,
            }
        }

        macro_rules! to_map {
            ($type:ty, $list:ident, $field:ident, $key:ident) => {
                let mut $field = HashMap::new();
                for x in $list {
                    let Some(x) = <$type>::from_entry(&x) else {
                        panic!("Failed to parse: {x}");
                    };

                    $field.insert(x.$key.clone(), x);
                }
            };
        }

        to_map!(Action, action_list, actions, hash);
        to_map!(Script, script_list, scripts, path);
        to_map!(Keybind, keybind_list, keybinds, key);

        Some(Self {
            actions,
            scripts,
            keybinds,
        })
    }

    pub fn into_text(self) -> String {
        let mut lines = vec![];

        macro_rules! add {
            ($field:ident) => {
                let $field: Vec<String> =
                    self.$field.into_values().map(|x| x.into_entry()).collect();

                lines.extend_from_slice(&$field);
            };
        }

        add!(actions);
        add!(scripts);
        add!(keybinds);

        lines.join("\n")
    }
}
