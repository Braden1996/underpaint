//! Precise camera moves. The subject of the shot and the thing carrying a camera need not be the same.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A starting camera and changes over the original shot. Subject and group bases use angle. Only a subject uses side, over and toward.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CameraRig {
    pub base: CameraBase,
    /// A finished cue holds its result. Two cues writing the same channel must not overlap.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cues: Vec<CameraCue>,
    /// Original [from, seconds] in scene time. Set by Underpaint when a take contains only part of a shot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<[f32; 2]>,
}

/// A local point is in metres [right, forward, up]. The camera always starts with the lens of the shot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
pub enum CameraBase {
    /// Frame the subject with the usual size, side, angle, lens and operator.
    #[serde(deserialize_with = "no_options")]
    Subject,
    /// Start at an explicit position, looking at another point. Both are [east, north, up] in metres.
    Fixed { eye: [f32; 3], at: [f32; 3] },
    /// Keep an offset in the moving frame of the subject's route.
    Route {
        /// Local offset from the subject's framing centre. Positive forward puts the camera in front.
        offset: [f32; 3],
        /// Seconds either side over which to average the route.
        #[serde(default)]
        smoothing: f32,
        /// Aim this many seconds farther along the route.
        #[serde(default)]
        look_ahead: f32,
        /// Follow this many seconds late.
        #[serde(default)]
        delay: f32,
    },
    /// Ride on a person or prop. Keep the eye outside the host and clear of other geometry.
    Mount {
        host: String,
        anchor: CameraAnchor,
        /// Local camera position from the anchor.
        offset: [f32; 3],
        /// Local point to look at from the same anchor. Without it, aim at the shot's subject.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        aim: Option<[f32; 3]>,
        #[serde(default)]
        horizon: CameraHorizon,
        /// Seconds either side over which to stabilise the camera.
        #[serde(default)]
        smoothing: f32,
    },
    /// Include the primary subject plus these people or props. Keep a single focal length.
    Group {
        /// Other people or props. Do not list the primary subject again.
        targets: Vec<String>,
        /// Fraction of the width and height to leave at each edge.
        #[serde(default = "margin")]
        margin: f32,
        /// Additional fraction to leave at the top.
        #[serde(default)]
        headroom: f32,
        /// Where to place the group's centre, from left and top as fractions of the frame.
        #[serde(default = "screen")]
        screen: [f32; 2],
    },
}

// Serde's default reader for an internally tagged unit variant discards unknown fields.
fn no_options<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<(), D::Error> {
    struct Empty;
    impl<'de> serde::de::Visitor<'de> for Empty {
        type Value = ();

        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("a subject camera without extra options")
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
            if let Some(key) = map.next_key::<String>()? {
                return Err(serde::de::Error::unknown_field(&key, &[]));
            }
            Ok(())
        }
    }
    reader.deserialize_map(Empty)
}

const fn margin() -> f32 {
    0.08
}
const fn screen() -> [f32; 2] {
    [0.5, 0.5]
}

/// The local origin of a mounted camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum CameraAnchor {
    Eyes,
    Head,
    Chest,
    Prop,
}

/// Stay level relative to the world, or lean with the host.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum CameraHorizon {
    #[default]
    Level,
    Host,
}

/// Start and finish softly or move at constant speed.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum CameraEase {
    #[default]
    Smooth,
    Linear,
}

const fn whole() -> [f32; 2] {
    [0.0, 1.0]
}

/// Spans are fractions of the original shot. Angles are signed, in degrees.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
pub enum CameraCue {
    /// Clockwise around the aim from above. Angles are unwrapped, so 720 makes two turns.
    Orbit {
        degrees: f32,
        #[serde(default = "whole")]
        span: [f32; 2],
        #[serde(default)]
        ease: CameraEase,
    },
    /// Swing the eye above the aim at a constant distance, keeping the horizon continuous over the pole.
    VerticalArc {
        degrees: f32,
        #[serde(default = "whole")]
        span: [f32; 2],
        #[serde(default)]
        ease: CameraEase,
    },
    /// Multiply the distance from the aim. A ratio of 0.75 moves a quarter of the way in.
    Dolly {
        distance_ratio: f32,
        #[serde(default = "whole")]
        span: [f32; 2],
        #[serde(default)]
        ease: CameraEase,
    },
    /// Move across the picture, positive to camera right.
    Truck {
        metres: f32,
        /// Keep looking at the target. Otherwise the orientation stays fixed.
        #[serde(default)]
        hold_aim: bool,
        #[serde(default = "whole")]
        span: [f32; 2],
        #[serde(default)]
        ease: CameraEase,
    },
    /// Move vertically in the picture, positive up.
    Pedestal {
        metres: f32,
        /// Keep looking at the target. Otherwise the orientation stays fixed.
        #[serde(default)]
        hold_aim: bool,
        #[serde(default = "whole")]
        span: [f32; 2],
        #[serde(default)]
        ease: CameraEase,
    },
    /// Turn the aim to camera right without moving the eye.
    Pan {
        degrees: f32,
        #[serde(default = "whole")]
        span: [f32; 2],
        #[serde(default)]
        ease: CameraEase,
    },
    /// Turn the aim up without moving the eye.
    Tilt {
        degrees: f32,
        #[serde(default = "whole")]
        span: [f32; 2],
        #[serde(default)]
        ease: CameraEase,
    },
    /// Lean clockwise around the viewing direction.
    Roll {
        degrees: f32,
        #[serde(default = "whole")]
        span: [f32; 2],
        #[serde(default)]
        ease: CameraEase,
    },
    /// Finish on this lens in millimetres, without moving the camera.
    Zoom {
        lens: f32,
        #[serde(default = "whole")]
        span: [f32; 2],
        #[serde(default)]
        ease: CameraEase,
    },
    /// Multiply both distance and focal length by the same positive ratio.
    DollyZoom {
        distance_ratio: f32,
        #[serde(default = "whole")]
        span: [f32; 2],
        #[serde(default)]
        ease: CameraEase,
    },
}

impl CameraCue {
    /// Start and end as fractions of the original shot, and how to get from one to the other.
    pub const fn timing(self) -> ([f32; 2], CameraEase) {
        match self {
            Self::Orbit { span, ease, .. }
            | Self::VerticalArc { span, ease, .. }
            | Self::Dolly { span, ease, .. }
            | Self::Truck { span, ease, .. }
            | Self::Pedestal { span, ease, .. }
            | Self::Pan { span, ease, .. }
            | Self::Tilt { span, ease, .. }
            | Self::Roll { span, ease, .. }
            | Self::Zoom { span, ease, .. }
            | Self::DollyZoom { span, ease, .. } => (span, ease),
        }
    }

    /// What the cue changes, in its own units.
    pub const fn amount(self) -> f32 {
        match self {
            Self::Orbit { degrees, .. }
            | Self::VerticalArc { degrees, .. }
            | Self::Pan { degrees, .. }
            | Self::Tilt { degrees, .. }
            | Self::Roll { degrees, .. } => degrees,
            Self::Truck { metres, .. } | Self::Pedestal { metres, .. } => metres,
            Self::Dolly { distance_ratio, .. } | Self::DollyZoom { distance_ratio, .. } => distance_ratio,
            Self::Zoom { lens, .. } => lens,
        }
    }

    /// Words for a camera report.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Orbit { .. } => "orbit",
            Self::VerticalArc { .. } => "vertical arc",
            Self::Dolly { .. } => "dolly",
            Self::Truck { .. } => "truck",
            Self::Pedestal { .. } => "pedestal",
            Self::Pan { .. } => "pan",
            Self::Tilt { .. } => "tilt",
            Self::Roll { .. } => "roll",
            Self::Zoom { .. } => "zoom",
            Self::DollyZoom { .. } => "dolly zoom",
        }
    }
}

impl CameraRig {
    /// Besides the shot's primary subject, which names must share the frame?
    pub fn partners(&self) -> &[String] {
        if let CameraBase::Group { targets, .. } = &self.base { targets } else { &[] }
    }

    /// A single camera description for the shot inspector and request.
    pub fn summary(&self) -> String {
        let base = match &self.base {
            CameraBase::Subject => "frame the subject".to_owned(),
            CameraBase::Fixed { .. } => "start from a fixed view".to_owned(),
            CameraBase::Route { offset, .. } => {
                let way = if offset[1] > 0.0 {
                    "ahead of"
                } else if offset[1] < 0.0 {
                    "behind"
                } else {
                    "beside"
                };
                format!("track {way} the subject")
            }
            CameraBase::Mount { host, .. } => format!("ride with {host}"),
            CameraBase::Group { targets, .. } => format!("frame the group with {}", targets.join(", ")),
        };
        let moves = self.cues.iter().map(|cue| {
            let unit = match cue {
                CameraCue::Dolly { .. } | CameraCue::DollyZoom { .. } => "×",
                CameraCue::Truck { .. } | CameraCue::Pedestal { .. } => " m",
                CameraCue::Zoom { .. } => " mm",
                CameraCue::Orbit { .. }
                | CameraCue::VerticalArc { .. }
                | CameraCue::Pan { .. }
                | CameraCue::Tilt { .. }
                | CameraCue::Roll { .. } => "°",
            };
            let [first, last] = cue.timing().0;
            let timing = if first > 0.0 || last < 1.0 {
                format!(" ({}–{}%)", first * 100.0, last * 100.0)
            } else {
                String::new()
            };
            format!("{} {}{unit}{timing}", cue.name(), cue.amount())
        });
        std::iter::once(base).chain(moves).collect::<Vec<_>>().join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::CameraBase;

    #[test]
    fn a_subject_base_rejects_fields_from_another_base() {
        serde_json::from_str::<CameraBase>(r#"{"kind":"subject","offset":[0,0,0]}"#).unwrap_err();
    }
}
