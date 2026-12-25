//! One brief for a whole movie, worked out from its scenes.
//!
//! Nobody writes it, so it cannot say anything else than what the scenes do. It is Markdown, for a person and for a
//! model that makes films.

use std::collections::{BTreeMap, BTreeSet};

use underpaint_motion::Stage;
use underpaint_pack::{Craft, clock, named, sentence, shots};
use underpaint_schema::{Action, Prop, Scene};
use underpaint_sound::heard;

use crate::sight::sights;

/// What the scenes show of one person or thing.
#[derive(Default)]
struct Role {
    looks: Vec<(String, Vec<usize>)>,
    scenes: BTreeSet<usize>,
    seen: f32,
    speaks: f32,
}

impl Role {
    fn look(&mut self, look: &str, scene: usize) {
        let look = sentence(look);
        match self.looks.iter_mut().find(|(one, _)| *one == look) {
            Some((_, scenes)) => scenes.push(scene),
            None => self.looks.push((look, vec![scene])),
        }
    }

    /// "**Wren** (scenes 1 and 2, seen for 12 s, speaks for 4 s): A young woman."
    fn line(&self, name: &str) -> String {
        let speaks = if self.speaks > 0.0 { format!(", speaks for {} s", clock(self.speaks)) } else { String::new() };
        let head = format!("**{name}** ({}, seen for {} s{speaks})", numbers(&self.scenes), clock(self.seen));
        match self.looks.as_slice() {
            [] => format!("- {head}\n"),
            [(look, _)] => format!("- {head}: {look}\n"),
            many => many.iter().fold(format!("- {head}\n"), |line, (look, scenes)| {
                line + &format!("  - In {}: {look}\n", numbers(&scenes.iter().copied().collect()))
            }),
        }
    }
}

/// The whole movie in words: its look, who and what is in it, and every shot of every scene.
pub fn brief(title: &str, scenes: &[Scene]) -> String {
    let mut people = BTreeMap::new();
    let mut things = BTreeMap::new();
    let mut body = String::new();
    let mut film = 0.0;
    let common = common(scenes);
    for (index, scene) in scenes.iter().enumerate() {
        let number = index + 1;
        let end = film + scene.shots.iter().map(|shot| shot.seconds).sum::<f32>();
        meet(scene, number, &mut people, &mut things);
        let name = named(name_of(&scene.id));
        body.extend([
            "\n## Scene ",
            &number.to_string(),
            ". ",
            &name,
            ", ",
            &clock(film),
            " to ",
            &clock(end),
            " seconds\n\n",
        ]);
        let own: Vec<&str> = parts(scene).filter(|part| !common.contains(part)).collect();
        if !own.is_empty() {
            body.extend([&sentence(&own.join("; ")), "\n\n"]);
        }
        for shot in shots(scene, film) {
            body.extend([&shot, "\n\n"]);
        }
        body.extend(sounds(scene, film));
        film = end;
    }
    let count: usize = scenes.iter().map(|scene| scene.shots.len()).sum();
    let mut out = format!("# {title}\n\n{} scenes, {count} shots, {} seconds.", scenes.len(), clock(film));
    if let Some([wide, high]) = scenes.first().map(|scene| scene.picture) {
        out.extend([" The picture is ", &wide.to_string(), " by ", &high.to_string(), "."]);
    }
    out.push('\n');
    if !common.is_empty() {
        out.extend(["\n## Look\n\n", &sentence(&common.join("; ")), "\n"]);
    }
    for (head, all) in [("Cast", &people), ("Props", &things)] {
        if !all.is_empty() {
            out.extend(["\n## ", head, "\n\n"]);
            let mut all: Vec<_> = all.iter().collect();
            all.sort_by(|a, b| b.1.seen.total_cmp(&a.1.seen));
            out.extend(all.into_iter().map(|(name, role): (&String, &Role)| role.line(name)));
        }
    }
    out.truncate(out.trim_end().len());
    out + "\n" + body.trim_end() + "\n"
}

/// "Sound: 4 to 5.3 seconds, dial turns." for everything that is heard in a scene, in one paragraph.
fn sounds(scene: &Scene, film: f32) -> Option<String> {
    let told = heard(scene).into_iter().filter_map(|sound| {
        let words = sound.how.or(sound.caption)?;
        let words = words.trim().trim_end_matches('.');
        Some(format!("{} to {} seconds, {words}", clock(sound.start + film), clock(sound.end + film)))
    });
    let told: Vec<String> = told.collect();
    (!told.is_empty()).then(|| format!("Sound: {}.\n\n", told.join("; ")))
}

/// Adds what one scene shows of its people and its props.
fn meet(scene: &Scene, number: usize, people: &mut BTreeMap<String, Role>, things: &mut BTreeMap<String, Role>) {
    let stage = Stage::new(scene);
    let handled = handled(scene);
    for shot in &scene.shots {
        let seen = sights(&stage, shot, 0.0);
        let time = |id: &str| seen.iter().filter(|one| one.of == id).map(|one| one.end - one.start).sum::<f32>();
        let deeds = underpaint_pack::deeds(&stage, shot);
        for person in &scene.cast {
            let name = named(&person.id);
            let lines = deeds.iter().filter(|deed| deed.craft == Craft::Dialogue && deed.who == name);
            let speaks: f32 = lines
                .filter_map(|deed| Some(deed.end?.min(shot.from + shot.seconds) - deed.start.max(shot.from)))
                .sum();
            let seconds = time(&person.id);
            if seconds > 0.0 || speaks > 0.0 {
                let role: &mut Role = people.entry(name).or_default();
                role.seen += seconds;
                role.speaks += speaks;
                role.scenes.insert(number);
            }
        }
        for prop in scene.props.iter().filter(|prop| handled.contains(prop.id.as_str())) {
            let seconds = time(&prop.id);
            if seconds > 0.0 {
                let role = things.entry(named(&prop.id)).or_default();
                role.seen += seconds;
                role.scenes.insert(number);
            }
        }
    }
    for (id, look) in scene.cast.iter().map(|one| (&one.id, &one.look)) {
        if let (Some(look), Some(role)) = (look, people.get_mut(&named(id))) {
            role.look(look, number);
        }
    }
    for (id, look) in scene.props.iter().map(|one| (&one.id, &one.look)) {
        if let (Some(look), Some(role)) = (look, things.get_mut(&named(id))) {
            role.look(look, number);
        }
    }
}

/// The things that somebody holds, and those that somebody uses or wears or that move if the scene describes them. All
/// others dress the set.
pub(crate) fn handled(scene: &Scene) -> BTreeSet<&str> {
    let used: BTreeSet<&str> =
        scene.cast.iter().flat_map(|person| &person.actions).filter_map(underpaint_pack::thing).collect();
    let held: BTreeSet<&str> = (scene.cast.iter().flat_map(|person| &person.actions))
        .filter(|action| matches!(action, Action::Hold { .. } | Action::Give { .. } | Action::Change { .. }))
        .filter_map(underpaint_pack::thing)
        .collect();
    let worn = |prop: &Prop| prop.on.as_ref().is_some_and(|on| scene.cast.iter().any(|person| person.id == *on));
    let plays = |prop: &Prop| used.contains(prop.id.as_str()) || !prop.moves.is_empty() || worn(prop);
    // A thing plays when a part of it does: the lid of a case.
    let whole = |prop: &Prop| {
        plays(prop) || scene.props.iter().any(|part| part.on.as_deref() == Some(prop.id.as_str()) && plays(part))
    };
    let counts = |prop: &&Prop| held.contains(prop.id.as_str()) || (prop.look.is_some() && whole(prop));
    scene.props.iter().filter(counts).map(|prop| prop.id.as_str()).collect()
}

/// "scene 1", or "scenes 1, 2 and 5".
fn numbers(scenes: &BTreeSet<usize>) -> String {
    let all: Vec<String> = scenes.iter().map(ToString::to_string).collect();
    match all.as_slice() {
        [] => "no scene".to_owned(),
        [one] => format!("scene {one}"),
        [most @ .., last] => format!("scenes {} and {last}", most.join(", ")),
    }
}

/// "01-inn" without its number.
pub fn name_of(id: &str) -> &str {
    let name = id.trim_start_matches(|letter: char| letter.is_ascii_digit()).trim_start_matches('-');
    if name.is_empty() { id } else { name }
}

fn parts(scene: &Scene) -> impl Iterator<Item = &str> {
    scene.look.iter().flat_map(|look| look.split(';')).map(|part| part.trim().trim_end_matches('.'))
}

/// What every scene says about its look.
fn common(scenes: &[Scene]) -> Vec<&str> {
    let [first, rest @ ..] = scenes else { return Vec::new() };
    if rest.is_empty() {
        return Vec::new();
    }
    parts(first).filter(|part| rest.iter().all(|scene| parts(scene).any(|one| one == *part))).collect()
}

#[cfg(test)]
mod tests {
    use underpaint_schema::{Level, Noise, Scene, Sound, from_json};

    use super::{brief, handled, name_of};

    fn letter() -> Scene {
        from_json(&std::fs::read("../../../../../examples/letter.scene.json").unwrap()).unwrap()
    }

    #[test]
    fn a_brief_holds_every_scene_and_says_a_shared_look_once() {
        let (mut one, mut two) = (letter(), letter());
        one.look = Some("Grainy 35 mm film; a cold inn".to_owned());
        two.look = Some("Grainy 35 mm film; the same inn at dawn".to_owned());
        two.id = "02-the-morning-after".to_owned();
        two.cast[0].look = Some("The same woman, soaked".to_owned());
        two.sounds = vec![Sound {
            caption: Some("a door slams".to_owned()),
            start: two.shots[0].from + 1.0,
            end: Some(two.shots[0].from + 2.0),
            level: Level::Main,
            of: None,
            like: vec![Noise::Knock],
            file: None,
            how: None,
        }];
        let brief = brief("Two letters", &[one, two]);
        assert!(brief.starts_with("# Two letters\n\n2 scenes, "), "{brief}");
        assert_eq!(brief.matches("Grainy 35 mm film").count(), 1, "{brief}");
        assert!(brief.contains("## Scene 2. The morning after, "), "{brief}");
        assert!(brief.contains("  - In scene 2: The same woman, soaked.\n"), "{brief}");
        assert_eq!(brief.matches("Sound: ").count(), 1, "{brief}");
        assert!(brief.contains(" seconds, a door slams.\n"), "{brief}");
        assert!(brief.contains("- **Letter** (scenes 1 and 2, seen for "), "{brief}");
    }

    #[test]
    fn what_somebody_holds_is_a_prop_and_a_wall_is_not() {
        let mut scene = letter();
        for prop in &mut scene.props {
            prop.look = None;
        }
        assert_eq!(handled(&scene).into_iter().collect::<Vec<_>>(), ["letter"]);
    }

    #[test]
    fn a_scene_loses_its_number_and_keeps_its_name() {
        assert_eq!((name_of("01-inn"), name_of("1984"), name_of("the-letter")), ("inn", "1984", "the-letter"));
    }
}
