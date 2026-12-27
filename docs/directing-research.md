# Research notes for Underpaint

Reviewed 27 December 2026. These are design implications drawn from the linked papers' abstracts and selected passages. I have not reproduced their experiments. Some are preprints. Results on research models do not transfer automatically to any commercial endpoint. For the working recipe and proposed experiments see [Directing a film](directing.md).

## Physics and binding

- [VideoPhy](https://arxiv.org/abs/2406.03520). Separate following the caption from obeying physics. Score whether a hand was acquired and whether it could transmit force independently.

- [T2V-CompBench](https://arxiv.org/abs/2407.14505). Attribute binding, count and action ownership need independent tests. Check that the correct hand releases the correct bird.

- [Physical commonsense in video generation](https://arxiv.org/abs/2410.05363). An event can require a sequence of observations. Sample just before, during and after a break, rather than judging an isolated frame.

- [VBench](https://arxiv.org/abs/2311.17982). Keep subject consistency, motion, flicker and appearance as distinct dimensions. A still shot can have excellent stability and fail the action.

## Control channels

- [CameraCtrl](https://arxiv.org/abs/2404.02101). Preserve camera pose and lens paths as first-class data. A camera-conditioned model could consume a path directly. A prompt is a lossy fallback.

- [Direct-a-Video](https://arxiv.org/abs/2402.03162). Separate world camera movement from independent subject motion. A runner staying centred can be correct if the ground streams past.

- [DragNUWA](https://arxiv.org/abs/2308.08089). Text, imagery and tracks carry different information. Export tracks even when the current adapter can take only a movie.

- [Boximator](https://arxiv.org/abs/2402.01566). Sparse spatial constraints can guide motion. The paper uses trained control mechanisms. It does not establish that visible coloured blocks help a commercial reference-video model.

## Measuring a take

- [RAFT](https://arxiv.org/abs/2003.12039). Dense optical flow can measure direction and magnitude between frames. Fit background movement outside subject masks and subtract it before calling something a slide.

- [Depth Anything V2](https://arxiv.org/abs/2406.09414). Use relative depth to check foreground ordering and occlusion. Reconstructing metres from one uncalibrated frame would overstate the evidence.

- [CoTracker3](https://arxiv.org/abs/2410.11831). Joint point tracks suggest a check on separation between wrist and sleeve through a pull. Stop scoring while either point is unobservable.

- [WHAM](https://arxiv.org/abs/2312.07531). World-grounded human motion motivates a planted-foot test that accounts for camera movement. Start with real human proportions and treat fantasy bodies separately.

## Planning and continuity

- [FilmAgent](https://arxiv.org/abs/2501.12909). Separate writing, staging, cinematography and critique into explicit passes with inspectable outputs. The same agent can perform them sequentially.

- [VideoDirectorGPT](https://arxiv.org/abs/2309.15091). Represent recurring entities and layouts once, then generate shot descriptions from a shared scene. Carry the consequences of the previous shot across each edit.

- [StoryDiffusion](https://arxiv.org/abs/2405.01434). Long-range visual consistency benefits from shared representations. With a black-box service, start by reusing an approved reference set. This does not reproduce the paper's internal attention mechanism.

- [VideoAuteur](https://arxiv.org/abs/2501.06173). Long-form planning and detailed clip synthesis operate at different scales. Keep the story objective above the individual shot requests.

## Feedback and evaluation

- [VideoScore](https://arxiv.org/abs/2406.15252). Train or calibrate future learned critics against separate human judgments. Preserve the original words and an unjudged state.

- [VBench-2.0](https://arxiv.org/abs/2503.21755). Photographic plausibility can coexist with failures of physical or logical reasoning. Give a missed catch priority over surface polish.

- [Improving Video Generation with Human Feedback](https://arxiv.org/abs/2501.13918). Relative judgments can provide useful training signals. Blind the model name and randomise which side of a comparison contains the new workflow.

- [Evaluation of Text-to-Video Generation Models from a Dynamics Perspective](https://arxiv.org/abs/2407.01094). Measure the amount and range of motion as well as smoothness. Include a perfectly static negative control for a sprint.

## Tracking and finishing

- [SAM 2](https://arxiv.org/abs/2408.00714). Track prompted masks through a shot. Reset at cuts and report gaps behind occluders instead of inferring disappearance.

- [TransNet V2](https://arxiv.org/abs/2008.04838). Compare a learned transition detector with the existing signal-based cuts on flashes, dissolves and whip pans before changing thresholds.

- [MotionCtrl](https://arxiv.org/abs/2312.03641). Camera and object trajectories can be controlled independently. Export both in world coordinates and project once per output aspect ratio.

- [VideoGigaGAN](https://arxiv.org/abs/2404.12388). Super-resolution is a separate reconstruction problem. Verify texture flicker after finishing and keep the original evidence for timing and contact.

## Recent work on dialogue and executable scenes

- [One Take, Many Cameras](https://arxiv.org/abs/2611.33147). Audio can help recover who is speaking across alternate dialogue angles. Keep each recording attached to the correct speaker at every cut.

- [CineRecon](https://arxiv.org/abs/2610.16577). Evaluate editable scene reconstruction separately from detailed appearance. Try matching an unseen reference shot with neutral geometry before commissioning its look.

- [MTAVG-Bench 2.0](https://arxiv.org/abs/2605.28035). Lip synchronisation alone misses the listener and emotional exchange. Score responses, gaze and the edit during dialogue.

- [4DCodeBench](https://arxiv.org/abs/2610.03715). Executable descriptions let us modify dynamics and replay tests. Change just one factor such as gravity and predict which events and images should change.

## What changes with the provider

Treat these as dated capability observations and supplier guidance. Recheck the actual endpoint before a job. A shared product name does not imply identical controls, budget or output across providers.

- [Higgsfield's Seedance 2.6 introduction](https://higgsfield.ai/blog/seedance-2-6-on-higgsfield) and [production walkthrough](https://higgsfield.ai/blog/how-to-make-videos-with-seedance-2-6), 18 December 2026. The provider describes common input modes across Flash and standard versions with different reference limits, quality settings and costs. This is a promising paired experiment. Their pricing examples have a specific shape and reference count. Quote the real request afresh. Our adapter has its own conservative media limits.
- [Google's Veo ingredients update](https://blog.google/innovation-and-ai/technology/ai/veo-3-1-ingredients-to-video/) and [Veo 3.1 prompting guide](https://cloud.google.com/blog/products/ai-machine-learning/ultimate-prompting-guide-for-veo-3-1). Keep reference identity, framing, camera instructions and audio intent separate so that a first-frame or ingredient workflow can use them. [Google's endpoint matrix](https://docs.cloud.google.com/gemini/platform/models/veo/3-1-generate) distinguishes asset references from arbitrary video input. Refuse an unsupported motion guide or explicitly compile a weaker alternative and report the loss.
- [Runway's image-to-video guide](https://help.runwayml.com/hc/en-us/articles/48324313115155-Image-to-Video-Prompting-Guide) focuses on motion when a starting image supplies appearance. [Its Gen-4 workflow](https://help.runwayml.com/hc/en-us/articles/37327109429011-Creating-with-Gen-4-Video) recommends exploring with Turbo. [Gen-4.5](https://help.runwayml.com/hc/en-us/articles/46974685288467-Creating-with-Gen-4-5/) has its own controls. Never carry over a duration or guidance assumption just because a model is newer.
- [ByteDance's Seedance 2.0 overview](https://seed.bytedance.com/en/seedance2_0) illustrates multimodal reference conditioning. Bind each reference to a task and an entity before indexing the actual media array. A preceding image can change all subsequent image numbers.

## Practical limits

Research techniques often require weights, training, or access to latent features. The portable deliverable is a time-indexed plan, its projections, correspondence tests and evidence. Check code and weight licences before shipping any detector. Store model revision, preprocessing, decoding version and thresholds with results. Replaying the same stored detections is deterministic. Running an estimator twice on different hardware need not be.
