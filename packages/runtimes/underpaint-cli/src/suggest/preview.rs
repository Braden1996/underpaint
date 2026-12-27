//! Promote only evidence from the actual frame schedule. A comparison is never an approval.
mod recut;
use std::fs;
use std::path::Path;

use block_in_draw::Guide;
use block_in_language::Report;
use block_in_lint::guided;
use block_in_motion::Stage;
use block_in_schema::{Scene, Shot, from_json, to_json};
use rayon::prelude::*;
use serde_json::{Value, json};

use crate::coverage::Grid;
use crate::{Fault, film, improve, print, snapshot};

/// Pair the same occurrence in the same film frame. Abstain on changed sampling or a retime.
fn schedule(scene: &Scene) -> Vec<(&Shot, f32)> {
    scene.shots.iter().flat_map(|s| film::times(scene, s).map(move |time| (s, s.from + time))).collect()
}

fn verify(original: &Scene, candidate: &Scene) -> Result<usize, Fault> {
    let edit = recut::Edit::check(original, candidate)?;
    let approach = block_in_language::shared_approach(original, candidate);
    if !improve::kept(&super::checked(original), &super::checked(candidate)) {
        return Err("The proposed edit adds a finding. Keep the original and check its neighbours.".into());
    }
    let (before, after) = (guided(original), guided(candidate));
    let (a, b) = (schedule(&before), schedule(&after));
    // Independent rounding at a removed cut can shift its sample by a fraction of a frame.
    let half_frame = 0.5 / f32::from(original.fps.max(1));
    if a.is_empty() || a.len() != b.len() || a.iter().zip(&b).any(|(x, y)| (x.1 - y.1).abs() > half_frame) {
        return Err("The edit changes performance time at a film frame. Keep the original timing.".into());
    }
    let (stage, changed) = (Stage::new(&before), Stage::new(&after));
    let action = super::action::Guard::new(&stage, &changed);
    let width = original.picture[0];
    for raster in [width.min(240), width] {
        let grid = Grid::new(original, Guide::Plain, raster, &[])?;
        // Ordered collection makes the first veto independent of worker count.
        let tests: Vec<Result<(),Fault>> = a.par_iter().zip(&b).enumerate().map(|(index,(&(was,time),&(now,at)))| {
            let old = grid.sample(&stage,was,time)?;
            let new = grid.sample(&changed,now,at)?;
            action.check(grid,index,(time,&old),(at,&new))?;
            let retired = edit.guard(grid, &changed, (was,time,&old), (now,at,&new))?;
            let pair = approach.as_ref().filter(|(id,_)| *id == was.id);
            if let Some((_,partner)) = pair
                && !new.subjects.iter().any(|s| s.name == *partner && s.visible_pixels >= 8 && s.visible_fraction.is_some_and(|v| v >= 0.25)) {
                return Err(format!("{partner} is unclear at {at:.3} s. Keep the original approach.").into());
            }
            for prior in &old.subjects {
                if retired.contains(&prior.name.as_str()) {
                    continue;
                }
                let current = new.subjects.iter().find(|s| s.name == prior.name);
                let shared = pair.is_some_and(|(_,other)| prior.name == was.of || prior.name == *other);
                if !current.is_some_and(|s| if shared { s.keeps_in_pair(prior,&new) } else { s.preserves(prior) }) {
                    return Err(format!("{} at {time:.3} s (frame {index}, width {raster}) loses coverage. Keep the original framing.",prior.name).into());
                }
            }
            if let Some(subject) = new.subjects.iter().find(|s| !s.risks.is_empty() && !old.subjects.iter().any(|p| p.name==s.name)) {
                return Err(format!("{} at {at:.3} s (frame {index}) has a new visibility risk. Check the view.",subject.name).into());
            }
            Ok(())
        }).collect();
        for test in tests {
            test?;
        }
        if raster == width {
            break;
        }
    }
    Ok(a.len())
}

fn render(scene: &Scene, dir: &Path) -> Result<(), Fault> {
    fs::create_dir(dir)?;
    film::sheet(scene, dir.join("sheet.png").to_str().ok_or("choose a Unicode preview path")?)?;
    film::film(
        &[guided(scene)],
        dir.join("guide.mp4").to_str().ok_or("choose a Unicode preview path")?,
        film::For::Model(Guide::Plain, 0),
        None,
    )?;
    Ok(())
}

pub(super) fn write(source: &str, scene: &Scene, report: &Report, folder: &Path) -> Result<Value, Fault> {
    fs::create_dir(folder).map_err(|e| format!("Choose a new comparison folder. {}: {e}", folder.display()))?;
    let fingerprint = print::hash(&to_json(scene)?);
    render(scene, &folder.join("original"))?;
    let mut options = vec![json!({"id":"Original","folder":"original","gain":"Authored edit","cost":""})];
    for (index, choice) in report.alternatives.iter().enumerate() {
        if choice.scene == *scene {
            continue;
        }
        let candidate = &choice.scene;
        let frames = match verify(scene, candidate) {
            Ok(n) => n,
            Err(error) => {
                options.push(json!({"id":choice.id, "rejected":error.to_string()}));
                continue;
            }
        };
        let name = format!("option-{}", index + 1);
        let dir = folder.join(&name);
        render(candidate, &dir)?;
        snapshot::write(candidate, source, &dir)?;
        let bytes = fs::read(dir.join("candidate.scene.json"))?;
        let recovered = from_json(&bytes)?;
        if from_json(&to_json(&recovered)?)? != recovered {
            return Err("The proposed scene cannot be round-tripped. Keep the original.".into());
        }
        options.push(json!({"id":choice.id,"gain":choice.gain,"cost":choice.cost,"folder":name,
            "verified":{"frames":frames,"picture":scene.picture,"guide":"plain"},
            "requires":fingerprint,"operation":choice.operation}));
    }
    let data = json!({"version":1,"source":source,"fingerprint":fingerprint,"options":options,
        "skipped":report.skipped,"index":folder.join("index.html")});
    fs::write(folder.join("manifest.json"), serde_json::to_vec_pretty(&data)?)?;
    let escaped = serde_json::to_string(&data)?.replace('<', "\\u003c");
    fs::write(folder.join("index.html"), include_str!("preview.html").replace("__REPORT__", &escaped))?;
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cutaway() -> Scene {
        from_json(
            br#"{
            "version":1,"id":"station","fps":4,"picture":[256,144],
            "cast":[{"id":"nora","height":1.7,"at":[0,0],"facing":0,
                "actions":[{"kind":"act","does":"pauses and breathes out","start":0,"end":5}]}],
            "props":[{"id":"ticket","at":[4,3],"size":[0.1,0.1,0.2]}],
            "shots":[
                {"id":"wait","from":0,"seconds":2,"of":"nora","size":"medium close","lens":55,"operator":"locked"},
                {"id":"insert","from":2,"seconds":1,"of":"ticket","size":"close","lens":55,"operator":"locked"},
                {"id":"reply","from":3,"seconds":2,"of":"nora","size":"medium close","lens":55,"operator":"locked"}],
            "expect":[{"kind":"showsFace","shot":"reply","who":"nora"}],
            "filmLanguage":{"beats":[{"id":"news","from":0,"until":5,"subject":"nora","attention":"face",
                "purpose":"reaction","rhythm":"hold"}]}
        }"#,
        )
        .unwrap()
    }

    fn held(scene: &Scene) -> Scene {
        let report = block_in_language::suggest(scene, Some("news"), true);
        let option = report.alternatives.iter().find(|a| a.id == "hold");
        assert!(option.is_some(), "{:?}", report.skipped);
        option.unwrap().scene.clone()
    }

    #[test]
    fn a_shared_approach_can_trade_scale_for_two_readable_bodies_only_in_the_proposed_setup() {
        let scene = from_json(br#"{
            "version":1,"id":"arrival","fps":12,"picture":[512,216],
            "cast":[{"id":"ada","at":[0,0],"height":1.7,"facing":0,"actions":[
                {"kind":"reach","at":"bea","spot":"wrist","hand":"right","start":2.4,"end":3.9,"how":"catches her wrist"}]},
                {"id":"bea","at":[0,3.5],"height":1.7,"facing":180,"actions":[
                {"kind":"walk","to":[0,0.85],"pace":"walk","start":0,"end":2,"how":"rushes closer"}]}],
            "shots":[{"id":"wait","of":"ada","size":"medium close","side":"right","lens":35,
                "from":0,"seconds":2,"story":"She holds her breath."},
                {"id":"stop","of":"ada","size":"full","side":"right","lens":35,
                "from":2,"seconds":2,"story":"She catches her wrist."}]
        }"#).unwrap();
        let report = block_in_language::suggest(&scene, None, false);
        let mut candidate = report.alternatives[0].scene.clone();
        assert_eq!(verify(&scene, &candidate).unwrap(), 48);
        candidate.shots[0].lens = 30.0;
        assert_eq!(block_in_language::shared_approach(&scene, &candidate), None);
        verify(&scene, &candidate).unwrap_err();
        let mut reverse = scene;
        for shot in &mut reverse.shots {
            shot.side = block_in_schema::Side::Left;
        }
        let report = block_in_language::suggest(&reverse, None, false);
        assert_eq!(verify(&reverse, &report.alternatives[0].scene).unwrap(), 48);
    }

    #[test]
    fn the_picture_can_stay_with_the_listener_while_the_other_person_starts_speaking() {
        let mut scene = from_json(
            br#"{
            "version":1,"id":"answer","fps":8,"picture":[320,180],
            "cast":[{"id":"ada","height":1.7,"at":[0,0],"facing":0,"actions":[
                {"kind":"act","does":"stops folding the letter","start":1.4,"end":2.75}]},
                {"id":"dan","height":1.8,"at":[0,3],"facing":180,"actions":[
                {"kind":"say","to":"ada","line":"There was no reply.","how":"quietly","start":2,"end":4.8}]}],
            "shots":[{"id":"wait","of":"ada","from":0,"seconds":2,"size":"medium close","side":"front left","lens":40},
                {"id":"words","of":"dan","from":2,"seconds":3,"size":"medium close","side":"front right","lens":40}]
        }"#,
        )
        .unwrap();
        let report = block_in_language::suggest(&scene, None, false);
        assert_eq!(report.alternatives.len(), 1, "{:?}", report.skipped);
        let mut candidate = report.alternatives[0].scene.clone();
        assert_eq!(report.advice[0].code, "listener-hold");
        assert_eq!(candidate.shots[1].from.to_bits(), 2.75_f32.to_bits());
        assert_eq!(candidate.cast, scene.cast);
        assert_eq!(verify(&scene, &candidate).unwrap(), 40);
        assert!(block_in_language::suggest(&candidate, None, false).advice.is_empty());
        scene.direction.push(block_in_schema::Direction::OnCamera { who: "dan".to_owned() });
        candidate.direction.clone_from(&scene.direction);
        verify(&scene, &candidate).unwrap_err();
        assert!(block_in_language::suggest(&scene, None, false).advice.is_empty());
    }

    #[test]
    fn a_reaction_can_leave_the_group_only_with_the_original_guide_and_no_shot_promise() {
        let mut scene = from_json(
            br#"{
            "version":1,"id":"station","fps":4,"picture":[256,144],
            "cast":[{"id":"nora","height":1.7,"at":[0,0],"facing":0,"actions":[
                {"kind":"act","does":"checks the departure board","start":0,"end":1.7},
                {"kind":"look","at":"ticket","start":2},
                {"kind":"act","does":"breathes out","start":2.1,"end":3.9}]}],
            "props":[{"id":"ticket","at":[0,2],"size":[0.25,0.25,0.35],"lift":1.1}],
            "shots":[{"id":"notice","from":0,"seconds":4,"of":"nora","size":"full","lens":32,
                "rig":{"base":{"kind":"group","targets":["ticket"]}}}],
            "guide":[{"shot":"notice","shape":"blob","blur":0}]
        }"#,
        )
        .unwrap();
        let report = block_in_language::suggest(&scene, None, false);
        assert_eq!(report.alternatives.len(), 1, "{:?}", report.skipped);
        let mut candidate = report.alternatives[0].scene.clone();
        assert_eq!(verify(&scene, &candidate).unwrap(), 16);
        let guides = candidate.guide.clone();
        candidate.guide.clone_from(&scene.guide);
        verify(&scene, &candidate).unwrap_err();
        candidate.guide = guides;
        scene.expect.push(block_in_schema::Expect::Sees {
            shot: "notice".to_owned(),
            what: "ticket".to_owned(),
            least: 1.0,
        });
        candidate.expect.clone_from(&scene.expect);
        verify(&scene, &candidate).unwrap_err();
    }

    #[test]
    fn a_retired_insert_can_pass_both_rasters_when_the_promised_face_stays_visible() {
        let scene = cutaway();
        let candidate = held(&scene);
        assert_eq!(candidate.shots.len(), 1);
        assert_eq!(candidate.shots[0].id, "reply");
        assert_eq!(verify(&scene, &candidate).unwrap(), 20);
    }

    #[test]
    fn a_hold_cannot_erase_a_commitment_or_change_the_neighbouring_frames() {
        let mut scene = cutaway();
        let mut candidate = held(&scene);
        scene.film_language.as_mut().unwrap().beats[0].from = 1.0;
        candidate.film_language.clone_from(&scene.film_language);
        candidate.shots[0].lens = 50.0;
        assert!(verify(&scene, &candidate).unwrap_err().to_string().contains("outside a marked hold"));
        scene.film_language.as_mut().unwrap().beats[0].from = 0.0;
        candidate.film_language.clone_from(&scene.film_language);
        candidate.shots[0].lens = 55.0;
        scene.direction.push(block_in_schema::Direction::Fixed { what: "ticket".to_owned(), speed: 1.0 });
        candidate.direction.clone_from(&scene.direction);
        verify(&scene, &candidate).unwrap_err();
        scene.direction.clear();
        candidate.direction.clear();
        scene.film_language.as_mut().unwrap().beats[0].from = 2.25;
        candidate.film_language.clone_from(&scene.film_language);
        verify(&scene, &candidate).unwrap_err();
    }

    #[test]
    fn native_frames_cannot_disclose_a_withheld_response() {
        let mut scene = cutaway();
        let mut candidate = held(&scene);
        let language = scene.film_language.as_mut().unwrap();
        let mut secret = language.beats[0].clone();
        secret.id = "secret".to_owned();
        secret.from = 2.0;
        secret.until = 3.0;
        secret.preferences.attention = Some(block_in_schema::Attention::Withhold);
        language.beats.push(secret);
        candidate.film_language.clone_from(&scene.film_language);
        assert!(verify(&scene, &candidate).unwrap_err().to_string().contains("revealed early"));
        let secret = &mut scene.film_language.as_mut().unwrap().beats[1];
        secret.from = 3.0;
        secret.until = 4.0;
        secret.purpose = Some(block_in_schema::Purpose::Reveal);
        secret.preferences.attention = None;
        candidate.film_language.clone_from(&scene.film_language);
        assert!(verify(&scene, &candidate).unwrap_err().to_string().contains("revealed early"));
        scene.expect.push(block_in_schema::Expect::Hides { shot: "insert".to_owned(), what: "nora".to_owned() });
        candidate.expect.clone_from(&scene.expect);
        assert!(verify(&scene, &candidate).unwrap_err().to_string().contains("shot commitment"));
    }

    #[test]
    fn identical_frames_pass_but_a_retime_or_a_changed_performance_fails() {
        let mut scene = crate::read("../../../examples/letter.scene.json").unwrap();
        scene.picture = [64, 36];
        scene.fps = 2;
        assert!(verify(&scene, &scene).unwrap() > 1);
        let mut other = scene.clone();
        other.shots[0].from += 0.6;
        verify(&scene, &other).unwrap_err();
        other.clone_from(&scene);
        other.cast.clear();
        verify(&scene, &other).unwrap_err();
    }
}
