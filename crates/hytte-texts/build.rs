use std::error::Error;
use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

use serde_json::{Map, Value};

const LOCALES: &str = "../../locales";
const LANGUAGES: [&str; 2] = ["en", "de"];

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed={LOCALES}");
    let mut code = String::new();
    for language in LANGUAGES {
        let json = fs::read_to_string(format!("{LOCALES}/{language}.json"))?;
        let texts: Map<String, Value> = serde_json::from_str(&json)?;
        if code.is_empty() {
            define("", &texts, &mut code)?;
        }
        let name = language.to_uppercase();
        writeln!(code, "pub static {name}: Texts = {};", value("", &texts))?;
    }
    fs::write(Path::new(&env::var("OUT_DIR")?).join("texts.rs"), code)?;
    Ok(())
}

fn define(section: &str, texts: &Map<String, Value>, code: &mut String) -> std::fmt::Result {
    writeln!(code, "pub struct {section}Texts {{")?;
    for (key, text) in texts {
        let kind = if text.is_object() {
            format!("{}Texts", inside(section, key))
        } else {
            "&'static str".to_owned()
        };
        writeln!(code, "pub {}: {kind},", field(key))?;
    }
    writeln!(code, "}}")?;
    for (key, text) in texts {
        if let Value::Object(texts) = text {
            define(&inside(section, key), texts, code)?;
        }
    }
    Ok(())
}

fn value(section: &str, texts: &Map<String, Value>) -> String {
    let fields: Vec<_> = texts
        .iter()
        .map(|(key, text)| {
            let content = text.as_object().map_or_else(
                || text.to_string(),
                |texts| value(&inside(section, key), texts),
            );
            format!("{}: {content}", field(key))
        })
        .collect();
    format!("{section}Texts {{ {} }}", fields.join(", "))
}

fn inside(section: &str, key: &str) -> String {
    let (first, rest) = key.split_at(1);
    format!("{section}{}{rest}", first.to_uppercase())
}

fn field(key: &str) -> String {
    let mut name = String::from("r#");
    for letter in key.chars() {
        if letter.is_uppercase() {
            name.push('_');
        }
        name.extend(letter.to_lowercase());
    }
    name
}
