//! Command reference.
pub(crate) const HELP: &str = "\
underpaint init <folder> [--refresh]          install the SDK and a first scene or refresh unedited helpers
underpaint sdk [topic]                        offline pages and symbols, e.g. sdk camera.orbit, sdk Motion, sdk language
underpaint suggest <scene> [--json] [--watch] [--types auto|required|off]
                   [--beat <id>] [--explore [--preview <new-folder>]]
                                              check types and staging, explain cuts and compare alternate coverage
underpaint next <scene or folder> [--json] [--model <video model>]
                                              everything that can be done now, at once, and what of it costs money
underpaint prepare <scene or folder> [--model <video model>] [--image-model <image model>]
                 [--guide <kind>] [--at <second>,...]
                                              every request for a picture or a take, in the order in which they can be
                                              made, and one list of what to upload. Makes only what has changed
underpaint uploaded <scene or folder> <file>=<its name at the service>...
                                              writes that name into every request that needs the file
underpaint agree <scene> <their words>        write down that a person said yes to the plan as it is now
underpaint record <scene> <file> good | bad <their words>
                 [--model <model>] [--credits <price>] [--cause <what caused it>]
                                              write down a picture or a take that was paid for, and what a person said
underpaint tries <scene or folder> [--json]   everything that was paid for, what was said about it, and the sum
underpaint check <scene or folder> [--all | --json]
                                              find what is wrong, and how to fix it
underpaint library <scene or folder> [--json] who and what the camera sees, and which pictures are missing
underpaint fidelity <scene> [--json]          the shape and the blur of everybody in the guide, shot by shot, and why
underpaint look <scene> [--json]              how far light, materials, place and depth are decided, and what to settle first
underpaint facts <scene> [--json]             what every shot shows, in words and numbers
underpaint impacts <scene> [--json]           what hits, slides, tears and breaks, when, where and how hard, and every step
underpaint sheet <scene> <out.png>            three frames of every shot, on one page
underpaint plan <scene> <out.png>             the stage from above, with walks and cameras
underpaint still <scene> <seconds> <out.png>  one frame, by its time in the film
                 [--guide plain | empty | jointed]
underpaint animatic <scene or folder>... <out>
                                              the film for people, with voices, sounds and captions: an .mp4, or frames
underpaint models                             the video and image models: their limits, and what they are known for
underpaint prompt <scene> [--guide <kind>] [--model <video model>]
                                              the words for the video model, and what they had no room for
underpaint plates <scene> <folder>            the empty place from every camera, to paint pictures from
underpaint pack <scene> <folder>              guide film, prompt and request for a video model.
                 [--guide plain | empty | jointed] [--blur <pixels>] [--model <video model>]
                 [--frames <folder of key frames>] [--accept <second>,...] [--after <take before>]
underpaint keys <scene> [--json]              the frames that are worth a picture for the video model, and why
underpaint brief <scene or folder>            the whole movie in words, worked out from its scenes: people, props, every shot
underpaint open <scene or folder>             the desk: play the movie, look round, compare takes. Follows every change
underpaint desk <scene or folder> <to> [<take>...]
                                              the same as files, for a page that needs no server
underpaint ready <scene> <video> <prompt.txt> --frames <folder> | --no-frames
                                              all that you are about to pay for: is it the right film, and are its key frames good?
underpaint frames <scene> <folder>            for each key frame its plan, its pictures and its words, for an image model
                 [--at <second>,...] [--model <image model>] [--plan soft | sharp]
underpaint match <scene> <seconds> <picture> <folder> [--json]
                                              a painted key frame beside its plan: the size and place of everybody in it
underpaint match <scene> <folder of key frames>
                                              all of them together
underpaint measure <scene> <new-folder> [--guide plain|jointed|empty] [--width pixels] [--shot id] [--watch name] [--maps]
                                              exact guide ownership, depth, tracks and framing before blur
underpaint improve <scene> <new-folder> [--guide plain|jointed] [--shot id] [--watch name] [--preview]
                                              search and verify cameras offline, retaining the original
underpaint motion <scene> <new-folder> [--guide plain|jointed] [--check-only] [--preview]
                                              verify contact and motion, try guarded repairs and keep a separate take
underpaint optimize <scene> <new-folder> [--guide plain|jointed] [--preview]
                                              solve strides, paw plants and camera paths across cuts, then verify the film
underpaint pulse <scene> [--clay] <video>...  quick timing and motion checks as JSON, optionally with guide colour coverage
underpaint review <scene> <video> <folder>    the finished video beside its plan, moment by moment
underpaint words <recording> <script.txt> [--cuts <second>,...] [--json]
                                              when each word is said, and which cuts of the film fall on one
underpaint sounds find <words in quotes> [--music] [--shortest <s>] [--longest <s>] [--movie <folder>]
                                              free sounds and music that the film may use, from every source at once
underpaint sounds hear <id>...                fetches sounds and says what they are like, in numbers and a picture
underpaint sounds take <id>... <movie>        copies them into the movie, and writes down licence and credit
underpaint sounds add <file> <movie> --licence <mine | cc0 | how you got it> [--author <name>]
                                              writes down a sound that you have already
underpaint sounds shelf <folder> --licence <sonniss | ...>
                                              a folder of recordings on this computer, for every search
underpaint sounds credits <movie>             who has to be named, and which sounds the film may not use
underpaint sounds sources                     where sounds come from, and the limits of each
underpaint mcp                                the sounds as tools for an agent. Its program starts this by itself
underpaint convert <from> <to>                turn .json into .msgpack, or back
underpaint schema                             print the JSON Schema of a scene

<scene>@5-10 is the stretch from 5 to 10 seconds of its film, in every command that takes a scene.
";
