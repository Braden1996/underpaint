//! Catalogue order and accepted names come from the authoring schema.

use block_in_schema::{Attention, CameraMotion, Genre, Preferences, Profile, Purpose, Rhythm, Variation, Viewpoint};
use serde_json::{Value, json};

/// Preferred proximity, camera activity, cut density and shared space. Each ranges from zero to four.
/// The examples are invitations to compare. Nothing in this table makes an edit mandatory.
const fn profile(name: Profile) -> ([u8; 4], &'static str, &'static str) {
    use Profile::{
        Classical, Claustrophobic, Contemplative, Deadpan, Documentary, Dreamlike, Epic, Expressionistic, Formalistic,
        Frenetic, Heroic, Immersive, Intimate, Kinetic, Melancholic, Naturalistic, Observational, Paranoid, Playful,
        Romantic, Surreal, Suspenseful, Theatrical, Visceral,
    };
    match name {
        Intimate => ([4, 1, 1, 1], "Hold on the breath before the answer.", "Distance may express estrangement."),
        Observational => {
            ([1, 0, 0, 3], "Leave room to notice the bystander.", "A private decision can need a closer view.")
        }
        Contemplative => {
            ([1, 1, 0, 1], "Let the empty space persist after the departure.", "A detail can finish the thought.")
        }
        Melancholic => {
            ([2, 0, 0, 0], "Isolate a figure beside the empty chair.", "Company can make loneliness clearer.")
        }
        Classical => {
            ([2, 1, 2, 3], "Establish the relationship before moving closer.", "Disorientation may be the point.")
        }
        Theatrical => ([1, 0, 1, 4], "Keep the ensemble and entrances legible.", "A glance can need a single."),
        Naturalistic => {
            ([2, 1, 1, 3], "Let the actor motivate a small reframe.", "A fixed tableau can hold a surprise.")
        }
        Documentary => ([2, 2, 1, 2], "Follow the person as events unfold.", "Stay back when others matter equally."),
        Formalistic => ([2, 0, 1, 2], "Hold geometry while someone crosses it.", "Break the pattern for a shock."),
        Expressionistic => {
            ([3, 3, 2, 1], "Move closer as the room seems to press in.", "A rigid frame can feel oppressive too.")
        }
        Dreamlike => ([2, 2, 0, 1], "Float through the change without a cut.", "An abrupt wake-up can end the drift."),
        Surreal => (
            [1, 1, 3, 2],
            "Cut between incompatible spaces at the same scale.",
            "Hold the impossible in one view for proof.",
        ),
        Kinetic => {
            ([2, 4, 2, 2], "Travel with the runner through a turn.", "A fixed wide can show speed more clearly.")
        }
        Immersive => {
            ([3, 3, 0, 1], "Stay with the participant through the obstacle.", "Step out to restore geography.")
        }
        Epic => ([0, 2, 1, 4], "Keep figures small enough to show the climb.", "A face can carry the cost of scale."),
        Heroic => (
            [2, 2, 1, 0],
            "Separate the figure from the crowd on approach.",
            "Share the frame for a collective victory.",
        ),
        Suspenseful => (
            [3, 1, 1, 0],
            "Stay with uncertainty before showing the source.",
            "Show the threat early for dramatic irony.",
        ),
        Paranoid => (
            [2, 2, 3, 0],
            "Alternate an isolated figure and a suspicious detail.",
            "An unbroken survey can invite scrutiny.",
        ),
        Claustrophobic => ([4, 1, 2, 0], "Limit space around the face.", "A wide frame can expose the trap."),
        Visceral => ([4, 4, 3, 1], "Stay close to the physical effort.", "Step back to show where force comes from."),
        Deadpan => (
            [1, 0, 0, 4],
            "Let the joke play out between people in one frame.",
            "A late reverse can supply the punchline.",
        ),
        Playful => ([2, 3, 3, 3], "Change the frame with each exchange.", "Hold still for a surprising entrance."),
        Romantic => (
            [3, 1, 1, 4],
            "Keep both reactions in view as the distance closes.",
            "Isolate one face for unreturned feeling.",
        ),
        Frenetic => ([3, 4, 4, 2], "Alternate short views as pressure peaks.", "One long chase can sustain urgency."),
    }
}

const fn options(genre: Genre) -> [Profile; 2] {
    use Profile::{
        Classical, Claustrophobic, Contemplative, Deadpan, Documentary, Dreamlike, Epic, Expressionistic, Formalistic,
        Frenetic, Heroic, Immersive, Intimate, Kinetic, Melancholic, Naturalistic, Observational, Paranoid, Playful,
        Romantic, Surreal, Suspenseful, Theatrical, Visceral,
    };
    match genre {
        Genre::Drama => [Intimate, Observational],
        Genre::Comedy => [Deadpan, Playful],
        Genre::Thriller => [Suspenseful, Paranoid],
        Genre::Horror => [Claustrophobic, Visceral],
        Genre::Action => [Kinetic, Frenetic],
        Genre::Adventure => [Epic, Heroic],
        Genre::Romance => [Romantic, Melancholic],
        Genre::Fantasy => [Surreal, Dreamlike],
        Genre::Documentary => [Documentary, Naturalistic],
        Genre::Western => [Classical, Contemplative],
        Genre::Mystery => [Formalistic, Theatrical],
        Genre::Scifi => [Expressionistic, Immersive],
    }
}

/// Explicit decisions mask the equivalent catalogue dimensions. Genre is consulted last.
pub(super) fn preferences(p: &Preferences, observed: [u8; 4]) -> (u16, u16) {
    let penalty = |name| {
        let target = profile(name).0;
        [p.attention.is_none(), p.motion.is_none(), p.rhythm.is_none(), p.viewpoint.is_none()]
            .into_iter()
            .enumerate()
            .filter(|(_, active)| *active)
            .map(|(i, _)| u16::from(observed[i].abs_diff(target[i])))
            .sum::<u16>()
    };
    let mut blend = p.styles.iter().flatten().collect::<Vec<_>>();
    blend.sort_by_key(|b| b.name);
    let (sum, weight) = blend.iter().fold((0.0_f64, 0.0_f64), |(sum, weight), item| {
        let w = f64::from(item.weight.unwrap_or(1.0));
        (sum + f64::from(penalty(item.name)) * w, weight + w)
    });
    let distance = if weight > 0.0 { (sum * 100.0 / weight).round() } else { 0.0 };
    let genre = p.genre.map_or(0, |name| options(name).map(penalty).into_iter().min().unwrap_or_default());
    // A four-axis distance has a maximum of 1600 hundredths.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "rounded and bounded by four nonnegative distances"
    )]
    let score = distance as u16;
    (score, genre)
}

pub fn catalogue() -> Value {
    let profiles = Profile::ALL
        .iter()
        .map(|&name| {
            let ([proximity, motion, cuts, shared], example, counterexample) = profile(name);
            json!({"name":name,"targets":{"proximity":proximity,"motion":motion,"cuts":cuts,"shared":shared},
            "example":example,"counterexample":counterexample})
        })
        .collect::<Vec<_>>();
    let genres = Genre::ALL.iter().map(|g| json!({"name":g,"compare":options(*g)})).collect::<Vec<_>>();
    json!({"version":1, "profiles":profiles, "genres":genres, "techniques":techniques(),
        "terms":{"attention":Attention::ALL,"purpose":Purpose::ALL,"rhythm":Rhythm::ALL,"motion":CameraMotion::ALL,
            "variation":Variation::ALL,"viewpoint":Viewpoint::ALL},
        "scale":"0 to 4 on each axis. Higher means closer, more movement, quicker cuts or more time with both people."})
}

type Lesson = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);
const LESSONS: &[Lesson] = &[
    (
        "hold",
        "reaction",
        "candidate",
        "A named reaction",
        "One view through the reply",
        "No interior cuts",
        "Keeps hesitation visible",
        "Less emphasis on objects",
        "Cut to a clue if it matters more",
    ),
    (
        "shared",
        "reaction",
        "candidate",
        "Two named people",
        "Widen toward the listener",
        "Both people projected together",
        "See cause and response",
        "Smaller faces",
        "A single can conceal the listener",
    ),
    (
        "single",
        "reaction",
        "candidate",
        "A named person",
        "Move to a medium close view",
        "Larger face",
        "Concentrates attention",
        "Less context",
        "Keep a shared frame for disagreement",
    ),
    (
        "detail",
        "information",
        "candidate",
        "A named prop",
        "Frame the object close",
        "More frame height",
        "Makes a clue legible",
        "Can reveal it early",
        "Withhold the reverse to preserve uncertainty",
    ),
    (
        "spatial",
        "continuity",
        "candidate",
        "A named subject",
        "Open to a wide view",
        "Smaller projected figure",
        "Re-establishes position",
        "Loses fine detail",
        "Stay close when disorientation is wanted",
    ),
    (
        "follow",
        "motion",
        "candidate",
        "A moving subject",
        "Move with a dolly",
        "Camera translates with subject",
        "Preserves relative position",
        "Can hide speed",
        "Let a runner cross a fixed frame",
    ),
    (
        "push",
        "motion",
        "executable",
        "A view with room in front",
        "move: [\"push in\"]",
        "Travel toward a growing subject",
        "Narrows attention",
        "Can announce a reveal",
        "Hold for a quieter discovery",
    ),
    (
        "orbit",
        "motion",
        "executable",
        "An open arc around the subject",
        "move: [\"orbit left\"]",
        "A 35 degree arc",
        "Reveals space behind a subject",
        "Can distract from a line",
        "Stay still for a confidential answer",
    ),
    (
        "cut-late",
        "reaction",
        "advice",
        "A withheld answer",
        "Cut after the reaction",
        "Later reverse",
        "Keeps the speaker exposed",
        "Less listener time",
        "Show the listener first for anticipation",
    ),
    (
        "cut-on-action",
        "continuity",
        "advice",
        "Visible motion at a cut",
        "Match the phase across views",
        "Same gesture either side",
        "Can soften a join",
        "May shorten a reaction",
        "Hold through contact to prove a catch",
    ),
    (
        "accelerate",
        "rhythm",
        "advice",
        "Several escalating events",
        "Shorten successive views",
        "Rising cut density",
        "Builds urgency",
        "Can lose geography",
        "Move within one view for continuous action",
    ),
    (
        "decelerate",
        "rhythm",
        "advice",
        "A settling beat",
        "Let the next view last longer",
        "Falling cut density",
        "Makes room for aftermath",
        "Delays the next event",
        "Keep cutting for lingering panic",
    ),
    (
        "cross-cut",
        "parallel",
        "advice",
        "Two established locations",
        "Alternate the two lines of action",
        "Repeated location changes",
        "Shows convergence",
        "Splits attention",
        "Follow one thread to conceal the other",
    ),
    (
        "montage",
        "parallel",
        "advice",
        "Distinct stages",
        "Cut between landmarks",
        "Elapsed time changes",
        "Compresses a process",
        "May confuse cause and effect",
        "Hold one action from start to finish",
    ),
    (
        "J-cut",
        "sound",
        "advice",
        "A separate incoming recording",
        "Bring the incoming sound in early in finishing",
        "Audio leads image",
        "Anticipates a location",
        "May expose a surprise",
        "Keep a reveal simultaneous",
    ),
    (
        "L-cut",
        "sound",
        "advice",
        "A separate outgoing recording",
        "Let sound outlast the picture in finishing",
        "Audio trails image",
        "Lets the listener carry a line",
        "Can obscure the speaker",
        "Hold picture and sound together for attribution",
    ),
];
fn techniques() -> Vec<Value> {
    LESSONS.iter().map(|(name,family,capability,requires,controls,measure,effect,cost,alternative)| {
        json!({"name":name,"family":family,"capability":capability,"requires":requires,"controls":controls,"measure":measure,"effect":effect,"cost":cost,"alternative":alternative})
    }).collect()
}
