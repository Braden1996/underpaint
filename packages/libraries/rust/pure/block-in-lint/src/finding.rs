//! What a rule reports.

use serde::Serialize;

/// Every rule, by the name that `allow` and the reports use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rule {
    /// Two things share one name.
    DuplicateName,
    /// Something points at a person or prop that is not in the scene.
    UnknownName,
    /// Two things carry each other, or something hangs on nothing that can carry it.
    CarriedInCircles,
    /// The keys of something that moves are not in order of time.
    KeysOutOfOrder,
    /// A rig has incompatible controls, an invalid base or conflicting cues.
    InvalidRig,
    /// A movement correction refers to the wrong kind of target or a malformed interval.
    InvalidMotion,
    /// A walk is faster or slower than its pace allows.
    WalkPace,
    /// A walk goes through a prop.
    WalkThrough,
    /// Nobody can start, turn or stop as a walk asks.
    ForcedStep,
    /// A body is inside a prop, also in a fall.
    InsideProp,
    /// A hand does not get to what it goes to.
    OutOfReach,
    /// Somebody gives away a thing that they do not hold.
    NotHeld,
    /// A door swings through somebody.
    SwingsInto,
    /// Somebody sits down where there is no seat.
    MissesSeat,
    /// A line has more words than can be said in its time.
    RushedLine,
    /// Two people speak at once, and a video model gives both voices to one mouth.
    TalkOver,
    /// A recorded line is spoken by a mouth that is too small, or that the camera does not see.
    UnseenMouth,
    /// The camera is inside a wall or a person, or too close to see past it.
    CameraBlocked,
    /// Something stands between the camera and the subject.
    HiddenSubject,
    /// The subject is outside the edges of the picture.
    OutOfPicture,
    /// The top of the picture goes through somebody who stands beside the subject.
    HeadCutOff,
    /// Two shots of one conversation film it from opposite sides, so people swap places.
    CrossesLine,
    /// Two shots in a row look almost the same, so the cut looks like a mistake.
    JumpCut,
    /// The story's clock moves between two shots.
    TimeJump,
    /// Somebody is told a feeling, and nothing that a camera can film.
    OnlyAFeeling,
    /// A word that a video model takes at its word.
    LiteralWord,
    /// A shot is about somebody who is not told how to act.
    NoActing,
    /// Somebody does more in a shot than fits in it.
    CrowdedShot,
    /// Somebody who runs ends flat on their back, as a doll does that is let go.
    LimpFall,
    /// Somebody runs on for seconds and nothing happens to them, so the model films a loop.
    EvenRun,
    /// Somebody stands on a wall or a ceiling, which a grey solid shows as a body that floats.
    CopiedPose,
    /// "Down" turns for somebody, and the camera does not turn with it.
    SeemsToFloat,
    /// More happens to somebody or something than a grey solid can show, and no words say what.
    HardMoment,
    /// Somebody is a box where it matters which way they look, and no words say it.
    BoxHidesFace,
    /// A rule that guards the money is allowed for the whole film at once, or without a reason.
    AllowedForAll,
    /// A line or an act goes on after the last shot that could show it.
    NeverFilmed,
    /// A thing is turned over, opened or broken where no shot shows it, and looks different after that.
    ChangesUnseen,
    /// Clothes or a place change in a description, and nothing says when.
    ChangesInWords,
    /// Clothes or a place change so fast that nobody can follow.
    ChangesAtOnce,
    /// Hardly anything is said about a place that a shot shows, so the model films an empty room.
    ThinPlace,
    /// Nothing says where the light of a place comes from.
    NoLight,
    /// A film is about to be made, and no picture shows its place.
    NoPicture,
    /// Nobody says what stands behind the people of a shot, so the model makes up a room of its own.
    UnknownBackground,
    /// A thing with a weight hangs in the air when the scene starts.
    NothingHoldsIt,
    /// Somebody stands or hangs in the air, with nothing under the feet and no edge in the hands.
    NothingHoldsThem,
    /// Something moves by its keys, in a scene where everything has a cause, and nothing says what moves it.
    MovesWithoutCause,
    /// Something falls, stops in the air, and falls on.
    StopsInAir,
    /// Somebody reacts to something that has not happened yet.
    BeforeItsCause,
    /// Something happens that somebody has to notice, and they go on as before.
    DoesNotReact,
    /// Somebody who is hunted jogs, or the hunter never gains on them.
    EvenChase,
    /// A sound has nothing that could be heard, or lies outside every shot.
    NeverHeard,
    /// A caption is too long to be read while the sound lasts.
    LongCaption,
    /// A commitment in the direction is missing or cannot be measured.
    InvalidDirection,
    /// Malformed beat, reference or blend. A stylistic disagreement is never an error.
    InvalidBeat,
    ScaleDrift,
    PositionJump,
    UnsupportedBody,
    EarlyStop,
    MissingGrip,
    MissingLook,
    LostCarry,
    /// Something that the scene says must be true is not.
    Unmet,
}

impl Rule {
    /// Whether pictures and films made in spite of it are money lost. Each of these was paid for once.
    pub fn before_paying(self) -> bool {
        Self::GUARDS.contains(&self)
    }

    pub(crate) const GUARDS: [Self; 15] = [
        Self::ChangesInWords,
        Self::ChangesAtOnce,
        Self::ThinPlace,
        Self::NoLight,
        Self::NoPicture,
        Self::SeemsToFloat,
        Self::CopiedPose,
        Self::HardMoment,
        Self::BoxHidesFace,
        Self::AllowedForAll,
        Self::NothingHoldsIt,
        Self::NothingHoldsThem,
        Self::MovesWithoutCause,
        Self::StopsInAir,
        Self::BeforeItsCause,
    ];

    /// The name in `allow` and in a report.
    pub const fn name(self) -> &'static str {
        match self {
            Self::DuplicateName => "duplicate-name",
            Self::UnknownName => "unknown-name",
            Self::CarriedInCircles => "carried-in-circles",
            Self::KeysOutOfOrder => "keys-out-of-order",
            Self::InvalidRig => "invalid-rig",
            Self::InvalidMotion => "invalid-motion",
            Self::WalkPace => "walk-pace",
            Self::WalkThrough => "walk-through",
            Self::ForcedStep => "forced-step",
            Self::InsideProp => "inside-prop",
            Self::OutOfReach => "out-of-reach",
            Self::NotHeld => "not-held",
            Self::SwingsInto => "swings-into",
            Self::MissesSeat => "misses-seat",
            Self::RushedLine => "rushed-line",
            Self::TalkOver => "talk-over",
            Self::UnseenMouth => "unseen-mouth",
            Self::CameraBlocked => "camera-blocked",
            Self::HiddenSubject => "hidden-subject",
            Self::OutOfPicture => "out-of-picture",
            Self::HeadCutOff => "head-cut-off",
            Self::CrossesLine => "crosses-line",
            Self::JumpCut => "jump-cut",
            Self::TimeJump => "time-jump",
            Self::OnlyAFeeling => "only-a-feeling",
            Self::LiteralWord => "literal-word",
            Self::NoActing => "no-acting",
            Self::CrowdedShot => "crowded-shot",
            Self::LimpFall => "limp-fall",
            Self::EvenRun => "even-run",
            Self::CopiedPose => "copied-pose",
            Self::SeemsToFloat => "seems-to-float",
            Self::HardMoment => "hard-moment",
            Self::BoxHidesFace => "box-hides-face",
            Self::AllowedForAll => "allowed-for-all",
            Self::NeverFilmed => "never-filmed",
            Self::ChangesUnseen => "changes-unseen",
            Self::ChangesInWords => "changes-in-words",
            Self::ChangesAtOnce => "changes-at-once",
            Self::ThinPlace => "thin-place",
            Self::NoLight => "no-light",
            Self::NoPicture => "no-picture",
            Self::UnknownBackground => "unknown-background",
            Self::NothingHoldsIt => "nothing-holds-it",
            Self::NothingHoldsThem => "nothing-holds-them",
            Self::MovesWithoutCause => "moves-without-cause",
            Self::StopsInAir => "stops-in-air",
            Self::BeforeItsCause => "before-its-cause",
            Self::DoesNotReact => "does-not-react",
            Self::EvenChase => "even-chase",
            Self::NeverHeard => "never-heard",
            Self::LongCaption => "long-caption",
            Self::InvalidDirection => "invalid-direction",
            Self::InvalidBeat => "invalid-beat",
            Self::ScaleDrift => "scale-drift",
            Self::PositionJump => "position-jump",
            Self::UnsupportedBody => "unsupported-body",
            Self::EarlyStop => "early-stop",
            Self::MissingGrip => "missing-grip",
            Self::MissingLook => "missing-look",
            Self::LostCarry => "lost-carry",
            Self::Unmet => "unmet",
        }
    }
}

/// How much a finding matters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    /// The scene cannot be filmed as written.
    Error,
    /// The scene can be filmed, and a viewer will probably notice.
    Warning,
    /// Nothing is wrong. This may make the finished film better.
    Suggestion,
}

/// One fault, and one way to settle it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    pub rule: Rule,
    pub severity: Severity,
    /// The person, prop or shot that has to change.
    pub who: String,
    /// The scene's clock where it starts.
    pub at: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measured: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<f32>,
    pub message: String,
    pub fix: String,
}
