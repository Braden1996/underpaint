//! TypeScript types from the JSON Schema.

use block_in_schema::{Movie, Scene};
use serde_json::{Map, Value};

/// Every type of a scene and of a movie, with the comments of the schema.
pub fn types() -> String {
    let scene = schemars::schema_for!(Scene).to_value();
    let movie = schemars::schema_for!(Movie).to_value();
    let mut text =
        "// Printed from the schema. Do not change this file: run `underpaint init` again after an update.\n"
            .to_owned();
    let none = Map::new();
    let parts = |of: &'_ Value| of.get("$defs").and_then(Value::as_object).unwrap_or(&none).clone();
    let (scenes, movies) = (parts(&scene), parts(&movie));
    let whole = [("Scene".to_owned(), scene), ("Movie".to_owned(), movie)];
    // Both can hold the guide.
    let movies = movies.iter().filter(|(name, _)| !scenes.contains_key(*name));
    for (name, part) in scenes.iter().chain(movies).chain(whole.iter().map(|(name, part)| (name, part))) {
        let body = written(part, "");
        let (word, sign, end) = if body.starts_with('{') { ("interface", " ", "\n") } else { ("type", " = ", ";\n") };
        text.extend(["\n", &comment(part, ""), "export ", word, " ", name, sign, &body, end]);
    }
    text
}

fn comment(part: &Value, indent: &str) -> String {
    let words = part.get("description").and_then(Value::as_str).map(|words| words.replace('\n', " "));
    let usual = part.get("default").filter(|usual| !usual.is_null()).map(|usual| match usual.as_f64() {
        // The schema holds 32-bit numbers: 0.9 comes out as 0.8999999.
        Some(number) => format!("{}", (number * 1000.0).round() / 1000.0),
        None => usual.to_string(),
    });
    match (words, usual) {
        (None, None) => String::new(),
        (Some(words), None) => format!("{indent}/** {words} */\n"),
        (None, Some(usual)) => format!("{indent}/** Without it: `{usual}`. */\n"),
        (Some(words), Some(usual)) => format!("{indent}/** {words} Without it: `{usual}`. */\n"),
    }
}

fn written(part: &Value, indent: &str) -> String {
    let list = |name: &str| part.get(name).and_then(Value::as_array);
    if let Some(name) = part.get("$ref").and_then(Value::as_str) {
        return name.rsplit('/').next().unwrap_or(name).to_owned();
    }
    if let Some(one) = part.get("const") {
        return one.to_string();
    }
    if let Some(values) = list("enum") {
        return values.iter().map(Value::to_string).collect::<Vec<_>>().join(" | ");
    }
    if let Some(ways) = list("oneOf").or_else(|| list("anyOf")) {
        let ways = ways.iter().filter(|way| way.get("type").and_then(Value::as_str) != Some("null"));
        let ways: Vec<String> = ways
            .map(|way| match comment(way, "") {
                words if words.is_empty() || indent.len() > 1 => written(way, indent),
                words => format!("\n  {}  {}", words, written(way, "  ")),
            })
            .collect();
        return ways.join(" | ");
    }
    let kinds = part.get("type");
    let kind = kinds.and_then(Value::as_str).or_else(|| {
        // A type or null: the field is then optional.
        kinds?.as_array()?.iter().filter_map(Value::as_str).find(|kind| *kind != "null")
    });
    match kind {
        Some("object") => object(part, indent),
        Some("array") => {
            let item = part.get("items").map_or_else(|| "unknown".to_owned(), |item| written(item, indent));
            let count =
                part.get("minItems").filter(|least| Some(*least) == part.get("maxItems")).and_then(Value::as_u64);
            match count {
                Some(count) => format!("[{}]", (0..count).map(|_| item.as_str()).collect::<Vec<_>>().join(", ")),
                None if item.contains(' ') => format!("({item})[]"),
                None => format!("{item}[]"),
            }
        }
        Some("integer" | "number") => "number".to_owned(),
        Some("boolean") => "boolean".to_owned(),
        _ => "string".to_owned(),
    }
}

fn object(part: &Value, indent: &str) -> String {
    let Some(fields) = part.get("properties").and_then(Value::as_object) else {
        let value = part.get("additionalProperties").filter(|value| value.is_object());
        return format!(
            "Record<string, {}>",
            value.map_or_else(|| "string".to_owned(), |value| written(value, indent))
        );
    };
    let must: Vec<&str> = part
        .get("required")
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |names| names.iter().filter_map(Value::as_str).collect());
    let inner = format!("{indent}  ");
    let mut text = "{\n".to_owned();
    // What every value has comes first, then the rest in the order of the alphabet.
    let mut names: Vec<&String> = fields.keys().collect();
    names.sort_by_key(|name| (!must.contains(&name.as_str()), must.iter().position(|one| one == name)));
    for name in names {
        let Some(field) = fields.get(name) else { continue };
        let mark = if must.contains(&name.as_str()) { "" } else { "?" };
        text.extend([&comment(field, &inner), &inner, name.as_str(), mark, ": ", &written(field, &inner), ";\n"]);
    }
    text + indent + "}"
}

#[cfg(test)]
mod tests {
    use super::types;

    #[test]
    fn the_types_say_what_the_schema_says() {
        let types = types();
        for line in [
            "export type Pace = \"stroll\" | \"walk\" | ",
            "  \"sprint\";",
            "  at: [number, number];",
            "  size: [number, number, number];",
            "  glow?: Glow;",
            "  allow?: Record<string, string>;",
            "  shots?: Shot[];",
            "    kind: \"give\";",
        ] {
            assert!(types.contains(line), "{line}\n{types}");
        }
        assert!(!types.contains("null"), "{types}");
    }
}
