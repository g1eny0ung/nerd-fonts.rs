use std::collections::BTreeMap;
use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

use serde_json::Value;

fn main() {
    println!("Start converting ...");

    let json_path_string = format!("{}/resources/glyphnames.json", env!("CARGO_MANIFEST_DIR"));
    let json_path = Path::new(&json_path_string);
    let mut json_file = match File::open(json_path) {
        Ok(file) => file,
        Err(error) => panic!("Couldn't open file {}: {}", json_path.display(), error),
    };
    let mut json_contents = String::new();

    if let Err(error) = json_file.read_to_string(&mut json_contents) {
        panic!("Couldn't read file {}: {}", json_path.display(), error);
    }

    let entries: BTreeMap<String, Value> = match serde_json::from_str(&json_contents) {
        Ok(entries) => entries,
        Err(error) => panic!("Couldn't parse JSON {}: {}", json_path.display(), error),
    };

    let yaml_path_string = format!(
        "{}/resources/nerd-fonts-generated.yaml",
        env!("CARGO_MANIFEST_DIR")
    );
    let yaml_path = Path::new(&yaml_path_string);
    let mut yaml_file = match File::create(yaml_path) {
        Ok(file) => file,
        Err(error) => panic!("Couldn't create file {}: {}", yaml_path.display(), error),
    };

    for (name, value) in entries {
        if name == "METADATA" {
            continue;
        }

        let code = value
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("Missing string field 'code' for glyph '{name}'"));

        if let Err(error) = writeln!(yaml_file, "{name}: \"{code}\"") {
            panic!("Couldn't write file {}: {}", yaml_path.display(), error);
        }
    }

    println!("Over.")
}
