//! Prints the messages as TypeScript, from the schema that `serde` keeps to.

use std::collections::BTreeSet;

use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, SchemaGenerator};
use serde_json::{Map, Value};

use crate::{DeskAsk, Hello, HomeAnswer, HomeAsk, OpeningAnswer, OpeningAsk, PageAsk, Tell};

const HEAD: &str = "\
// Printed from the crate `underpaint_bridge`, which says what every message is. Do not change this file.
import { type Check, either, exactly, flag, list, nullable, number, record, text } from \"./shape.ts\";
";

/// The types of every message, and a check for each that a page receives.
#[must_use]
pub fn typescript() -> String {
    let mut all = SchemaSettings::draft2020_12().for_serialize().into_generator();
    let sent =
        [name::<PageAsk>(&mut all), name::<HomeAsk>(&mut all), name::<OpeningAsk>(&mut all), name::<DeskAsk>(&mut all)];
    let received = [
        name::<Hello>(&mut all),
        name::<HomeAnswer>(&mut all),
        name::<OpeningAnswer>(&mut all),
        name::<Tell>(&mut all),
    ];
    let mut page = Page { parts: all.take_definitions(false), done: BTreeSet::new(), text: HEAD.to_owned() };
    for name in received {
        page.message(&name, true);
    }
    for name in sent {
        page.message(&name, false);
    }
    page.text
}

/// Makes a type known, and says what it is called.
fn name<What: JsonSchema>(all: &mut SchemaGenerator) -> String {
    all.subschema_for::<What>();
    What::schema_name().into_owned()
}

struct Page {
    parts: Map<String, Value>,
    done: BTreeSet<String>,
    text: String,
}

impl Page {
    /// Prints a message. A page checks the whole of it, so only that check is for others to use.
    fn message(&mut self, name: &str, received: bool) {
        self.part(name, received);
        self.text = self.text.replace(&format!("\nconst is{name}:"), &format!("\nexport const is{name}:"));
    }

    /// Prints a type after everything that it is made of.
    fn part(&mut self, name: &str, received: bool) {
        if !self.done.insert(name.to_owned()) {
            return;
        }
        let Some(part) = self.parts.get(name).cloned() else { return };
        let mut parts = Vec::new();
        named(&part, &mut parts);
        for one in parts {
            self.part(&one, received);
        }
        let shape = shape(&part);
        let (start, end) = if shape.starts_with('{') { ("interface", "") } else { ("type", ";") };
        let sign = if end.is_empty() { "" } else { " =" };
        let words = comment(&part);
        self.text.extend(["\n", &words, "export ", start, " ", name, sign, " ", &shape, end, "\n"]);
        if received {
            self.text.extend(["\nconst is", name, ": Check<", name, "> = ", &check(&part), ";\n"]);
        }
    }
}

fn reference(part: &Value) -> Option<&str> {
    part.get("$ref")?.as_str()?.rsplit('/').next()
}

/// The types that a type names, in the order in which it does.
fn named(part: &Value, into: &mut Vec<String>) {
    into.extend(reference(part).map(str::to_owned));
    match part {
        Value::Array(parts) => parts.iter().for_each(|part| named(part, into)),
        Value::Object(parts) => parts.values().for_each(|part| named(part, into)),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

fn comment(part: &Value) -> String {
    let words = part.get("description").and_then(Value::as_str);
    words.map_or_else(String::new, |words| format!("/** {} */\n", words.replace('\n', " ")))
}

/// The kind of a value, and whether it may be null.
fn kind(part: &Value) -> (&str, bool) {
    match part.get("type") {
        Some(Value::String(kind)) => (kind, false),
        Some(Value::Array(kinds)) => {
            let kind = kinds.iter().filter_map(Value::as_str).find(|kind| *kind != "null");
            (kind.unwrap_or("null"), true)
        }
        _ => ("unknown", false),
    }
}

fn fields(part: &Value) -> impl Iterator<Item = (&String, &Value)> {
    part.get("properties").and_then(Value::as_object).into_iter().flatten()
}

/// The ways that a value can be, when it can be one of several.
fn ways(part: &Value) -> Option<&Vec<Value>> {
    part.get("oneOf").or_else(|| part.get("anyOf"))?.as_array()
}

/// The words that a value can be, when it is one of a few.
fn words(part: &Value) -> Option<Vec<String>> {
    let words = part.get("const").map(|word| vec![word.to_string()]);
    words.or_else(|| Some(part.get("enum")?.as_array()?.iter().map(Value::to_string).collect()))
}

fn shape(part: &Value) -> String {
    if let Some(name) = reference(part) {
        return name.to_owned();
    }
    if let Some(words) = words(part) {
        return words.join(" | ");
    }
    if let Some(ways) = ways(part) {
        let ways = ways.iter().map(|way| format!("\n{}| {}", comment(way), shape(way)));
        return ways.collect::<Vec<_>>().concat();
    }
    let (kind, empty) = kind(part);
    let shape = match kind {
        "object" => {
            let fields = fields(part).map(|(name, field)| format!("\n{}{name}: {};", comment(field), shape(field)));
            format!("{{{}\n}}", fields.collect::<Vec<_>>().concat())
        }
        "array" => format!("{}[]", part.get("items").map_or_else(|| "unknown".to_owned(), shape)),
        "integer" | "number" => "number".to_owned(),
        other => other.to_owned(),
    };
    if empty { format!("{shape} | null") } else { shape }
}

fn check(part: &Value) -> String {
    if let Some(name) = reference(part) {
        return format!("is{name}");
    }
    if let Some(words) = words(part) {
        return format!("exactly({})", words.join(", "));
    }
    if let Some(ways) = ways(part) {
        return format!("either({})", ways.iter().map(check).collect::<Vec<_>>().join(", "));
    }
    let (kind, empty) = kind(part);
    let check = match kind {
        "object" => {
            let fields = fields(part).map(|(name, field)| format!("{name}: {}", check(field)));
            format!("record({{ {} }})", fields.collect::<Vec<_>>().join(", "))
        }
        "array" => format!("list({})", part.get("items").map_or_else(String::new, check)),
        "integer" | "number" => "number".to_owned(),
        "boolean" => "flag".to_owned(),
        _ => "text".to_owned(),
    };
    if empty { format!("nullable({check})") } else { check }
}
