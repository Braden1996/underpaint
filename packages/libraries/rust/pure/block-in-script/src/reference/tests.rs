use super::{LIBRARY, reference};

#[test]
fn the_checked_in_pages_match_the_installed_reference() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../docs");
    for (path, page) in reference() {
        let file = std::fs::read_to_string(folder.join(&path)).expect("missing SDK reference");
        assert_eq!(file.replace("\r\n", "\n"), page, "refresh {path} with the types example and --docs");
    }
}

#[test]
fn topics_cover_every_installed_module_and_export() {
    let docs = reference();
    assert_eq!(docs.len(), LIBRARY.len() + 1);
    for (file, source) in LIBRARY {
        let topic = file.trim_end_matches(".ts");
        let path = format!("sdk/{topic}.md");
        let (_, page) = docs.iter().find(|(name, _)| name == &path).expect("missing SDK page");
        assert!(page.lines().count() <= 400, "{path}");
        assert!(!page.contains("## {"), "re-export in {path}");
        for line in source.lines().filter_map(|line| line.strip_prefix("export ")) {
            let mut fields = line.split_whitespace();
            if !matches!(fields.next(), Some("function" | "type" | "interface" | "class" | "const")) {
                continue;
            }
            let name = fields.next().unwrap().split(['(', '<']).next().unwrap();
            if name == "{" || name == "*" {
                continue;
            }
            assert!(docs[0].1.contains(name), "index omits {name}");
            if topic != "schema" || !line.starts_with("type ") {
                assert!(page.contains(name), "{path} omits {name}");
            }
        }
    }
    for method in [
        "Actor.id",
        "Actor.place",
        "Actor.now",
        "Actor.reacts",
        "Actor.say",
        "Actor.script",
        "camera.span",
        "camera.pendulum",
    ] {
        assert!(docs[0].1.contains(method), "missing {method}");
    }
    assert!(docs[0].1.contains("Local types · `Base`"));
    assert!(docs[0].1.contains("From `./stage.ts` only · `TALKING`"));
}
