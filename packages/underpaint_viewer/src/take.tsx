import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useEffect, useRef } from "react";

import { Cover } from "./cover.tsx";
import { Fit } from "./fit.tsx";
import { usePlaying, useTime } from "./player.ts";
import type { Scene } from "./movie.ts";
import { useStudio } from "./studio.ts";

const styles = stylex.create({ film: { width: "100%", height: "100%", objectFit: "contain" } });

/** Seconds that a film may run from the clock before it jumps. */
const APART = 0.12;

/** A finished film that keeps to the clock of the desk. */
export const Take = ({ scene, name, file }: { scene: Scene; name: string; file: string }): ReactElement => {
  const { player } = useStudio();
  const video = useRef<HTMLVideoElement>(null);
  // A take begins with its scene.
  const time = Math.min(scene.end, Math.max(scene.start, useTime(player))) - scene.start;
  const playing = usePlaying(player);
  useEffect(() => {
    const film = video.current;
    if (film && Math.abs(film.currentTime - time) > (playing ? APART : 0.02)) film.currentTime = time;
  }, [time, playing]);
  useEffect(() => {
    // A browser may refuse to play before the first click. The clock then moves the picture.
    if (playing) video.current?.play().catch(() => undefined);
    else video.current?.pause();
  }, [playing]);
  const [wide, high] = scene.scene.picture;
  return (
    <Fit shape={wide / high}>
      <video ref={video} src={file} muted playsInline preload="auto" {...stylex.props(styles.film)} />
      <Cover view={name} />
    </Fit>
  );
};
