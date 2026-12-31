use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value};

// The panel falls back to English for a missing key, so nothing else would show the gap
#[test]
fn every_language_has_the_keys_of_english() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("web/static/i18n");
    let keys = |file: &str| -> BTreeSet<String> {
        let text = std::fs::read_to_string(dir.join(file)).unwrap();
        let strings: Map<String, Value> = serde_json::from_str(&text).unwrap();
        strings.into_iter().map(|(key, _)| key).collect()
    };
    let english = keys("en.json");

    for entry in std::fs::read_dir(&dir).unwrap() {
        let file = entry.unwrap().file_name().into_string().unwrap();
        if file != "index.json" {
            assert_eq!(keys(&file), english, "{file}");
        }
    }
}
