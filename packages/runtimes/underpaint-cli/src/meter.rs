//! Deterministic measurements on the film clock. Frames are written in order and never all kept in memory.
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

use block_in_draw::{Guide, Measurement};
use block_in_lint::{Rule, guided, lint};
use block_in_motion::Stage;
use block_in_schema::Scene;
use rayon::prelude::*;
use serde_json::{Value, json};

use crate::coverage::{Grid, Risk, Sample, Subject};
use crate::{Fault, Outcome, film, landmarks, print};

#[derive(Default)]
pub(crate) struct Options {
    pub guide: Guide,
    pub shot: Option<String>,
    pub watch: Vec<String>,
    width: Option<u16>,
    maps: bool,
    pub preview: bool,
}

impl Options {
    pub(crate) fn read(scene: &Scene, mut args: &[&str], improve: bool) -> Result<Self, Fault> {
        let mut options = Self::default();
        while let Some((word, rest)) = args.split_first() {
            if *word == "--preview" && improve {
                options.preview = true;
                args = rest;
                continue;
            }
            if *word == "--maps" && !improve {
                options.maps = true;
                args = rest;
                continue;
            }
            let (value, more) = rest.split_first().ok_or_else(|| format!("{word} needs a value"))?;
            match *word {
                "--width" if !improve => options.width = Some(value.parse()?),
                "--guide" => options.guide = crate::guide(value)?,
                "--shot" if scene.shots.iter().any(|s| s.id == *value) => options.shot = Some((*value).to_owned()),
                "--watch"
                    if scene.props.iter().any(|p| p.id == *value) || scene.cast.iter().any(|p| p.id == *value) =>
                {
                    options.watch.push((*value).to_owned());
                }
                _ => return Err(format!("unknown option or name: {word} {value}").into()),
            }
            args = more;
        }
        if improve && options.guide == Guide::Empty {
            return Err("the empty guide has no cast to improve".into());
        }
        if scene.shots.is_empty()
            || scene.fps == 0
            || scene
                .shots
                .iter()
                .any(|s| s.seconds <= 0.0 || s.seconds * f32::from(scene.fps.max(1)) >= 65535.0 || s.lens <= 0.0)
        {
            return Err("need positive fps, lens and shots of fewer than 65535 frames each".into());
        }
        if let Some(issue) = lint(scene).iter().find(|f| {
            matches!(f.rule, Rule::CarriedInCircles | Rule::UnknownName | Rule::DuplicateName | Rule::KeysOutOfOrder)
        }) {
            return Err(format!("{}: {}. {}", issue.who, issue.message, issue.fix).into());
        }
        Ok(options)
    }
    pub(crate) fn grid(&self, scene: &Scene) -> Result<Grid<'_>, Fault> {
        Grid::new(scene, self.guide, self.width.unwrap_or(scene.picture[0]), &self.watch)
    }
    pub(crate) fn includes(&self, id: &str) -> bool {
        self.shot.as_deref().is_none_or(|name| name == id)
    }
}

pub(crate) fn fresh(folder: &Path) -> Result<(), Fault> {
    if let Some(parent) = folder.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir(folder)
        .map_err(|error| format!("use a new folder for the report, {}: {error}", folder.display()))?;
    Ok(())
}

#[derive(Default, Clone)]
struct Area {
    pixels: u32,
    bounds: [usize; 4],
    sum: [u64; 2],
    depths: [f32; 2],
}

fn areas(sample: &Sample, width: usize) -> Vec<Value> {
    let mut all = vec![Area::default(); 2 + sample.moment.people.len() + sample.moment.props.len()];
    for (i, (&id, &depth)) in sample.raster.ids.iter().zip(&sample.raster.depth).enumerate() {
        let a = &mut all[usize::try_from(id).unwrap_or_default()];
        let (x, y) = (i % width, i / width);
        if a.pixels == 0 {
            a.bounds = [x, y, x + 1, y + 1];
            a.depths = [depth, depth];
        }
        a.pixels += 1;
        a.bounds = [a.bounds[0].min(x), a.bounds[1].min(y), a.bounds[2].max(x + 1), a.bounds[3].max(y + 1)];
        a.sum[0] += u64::try_from(x).unwrap_or_default();
        a.sum[1] += u64::try_from(y).unwrap_or_default();
        a.depths = [a.depths[0].min(depth), a.depths[1].max(depth)];
    }
    all.into_iter().enumerate().filter(|(_,a)|a.pixels>0).map(|(id,a)|{
        let centre=a.sum.map(|s|{
            // The raster is bounded to 16 megapixels, well within exact integer range.
            #[expect(clippy::cast_precision_loss,reason="each sum is smaller than 2^40")]
            let sum=s as f64;
            sum/f64::from(a.pixels)+0.5
        });
        json!({"owner":id,"pixels":a.pixels,"bounds":a.bounds,"centre":centre,"depth_m":(id!=0).then_some(a.depths)})
    }).collect()
}

type Writer = BufWriter<File>;
fn maps(writers: &mut [Writer; 2], image: &Measurement) -> Result<(), Fault> {
    let [ids, depth] = writers;
    for (&id, &far) in image.ids.iter().zip(&image.depth) {
        ids.write_all(&id.to_le_bytes())?;
        depth.write_all(&far.to_le_bytes())?;
    }
    Ok(())
}

/// Half-open runs on the actual frame clock, reset at each cut.
#[derive(Default)]
pub(crate) struct Issues {
    frames: usize,
    runs: BTreeMap<(String, Risk), Vec<[usize; 2]>>,
}

impl Issues {
    pub(crate) fn add(&mut self, subjects: &[Subject]) {
        for subject in subjects {
            for risk in &subject.risks {
                let runs = self.runs.entry((subject.name.clone(), *risk)).or_default();
                if let Some([_, end]) = runs.last_mut()
                    && *end == self.frames
                {
                    *end += 1;
                } else {
                    runs.push([self.frames, self.frames + 1]);
                }
            }
        }
        self.frames += 1;
    }

    pub(crate) fn summary(&self) -> Value {
        let notes: Vec<_> = self
            .runs
            .iter()
            .map(|((name, risk), runs)| {
                let count: usize = runs.iter().map(|[a, b]| b - a).sum();
                json!({"name":name,"risk":risk,"frames":count,"intervals":runs,"suggestion":risk.fix()})
            })
            .collect();
        json!({"frames":self.frames,"risks":notes})
    }
}

fn row(grid: Grid<'_>, sample: &Sample) -> Value {
    let mut row = landmarks::describe(&sample.moment, &sample.view, grid.width, grid.height, &sample.raster);
    row["visible"] = Value::Array(areas(sample, grid.width));
    row["subjects"] = json!(sample.subjects);
    row["blur"] = Value::Array(sample.moment.hazes.iter().map(|h| json!({"of":h.of,"share":h.share})).collect());
    row
}

pub(crate) fn run(scene: &Scene, folder: &Path, args: &[&str], out: &mut impl Write) -> Outcome {
    let options = Options::read(scene, args, false)?;
    let grid = options.grid(scene)?;
    let plan = print::drawn(scene)?;
    let scene = guided(scene);
    let stage = Stage::new(&scene);
    fresh(folder)?;
    let file = |name: &str| File::create_new(folder.join(name)).map(BufWriter::new);
    let mut rows = file("frames.jsonl")?;
    let mut raw = if options.maps { Some([file("owners.u32le")?, file("depth.f32le")?]) } else { None };
    let mut shots = vec![];
    let (mut offset, mut stored) = (0, 0);
    for shot in &scene.shots {
        let times = film::times(&scene, shot).collect::<Vec<_>>();
        let start = offset;
        offset += times.len();
        if !options.includes(&shot.id) {
            continue;
        }
        let mut issues = Issues::default();
        for (batch, chunk) in times.chunks(8).enumerate() {
            let records = chunk
                .par_iter()
                .map(|t| {
                    let sample = grid.sample(&stage, shot, shot.from + t)?;
                    let info = row(grid, &sample);
                    Ok::<_, Fault>((info, sample))
                })
                .collect::<Result<Vec<_>, _>>()?;
            for (local, (mut info, sample)) in records.into_iter().enumerate() {
                let index = batch * 8 + local;
                info["frame"] = json!(start + index);
                info["shot"] = json!(shot.id);
                info["shot_frame"] = json!(index);
                info["scene_s"] = json!(shot.from + times[index]);
                info["film_s"] = json!(f64::from(u32::try_from(start + index)?) / f64::from(scene.fps));
                info["row"] = json!(stored);
                serde_json::to_writer(&mut rows, &info)?;
                rows.write_all(b"\n")?;
                if let Some(writers) = &mut raw {
                    maps(writers, &sample.raster)?;
                }
                issues.add(&sample.subjects);
                stored += 1;
            }
        }
        shots.push(json!({"shot":shot.id,"first_frame":start,"summary":issues.summary()}));
    }
    rows.flush()?;
    if let Some(writers) = &mut raw {
        for writer in writers {
            writer.flush()?;
        }
    }
    let manifest = json!({"version":1,"scene":scene.id,"source":plan,"fps":scene.fps,
        "guide":format!("{:?}",grid.guide).to_lowercase(),"native":scene.picture,"raster":[grid.width,grid.height],
        "stage":"before blur and encoding","frames":stored,"shots":shots,
        "maps":options.maps.then(||json!({"owners":"owners.u32le","depth":"depth.f32le",
        "bytes_per_frame_per_file":grid.width*grid.height*4,"order":"row major from top left","sky":0,"ground":1,"axis":"forward metres, infinity at sky"}))});
    fs::write(folder.join("manifest.json"), serde_json::to_vec_pretty(&manifest)?)?;
    writeln!(out, "{}", serde_json::to_string_pretty(&manifest)?)?;
    Ok(ExitCode::SUCCESS)
}
