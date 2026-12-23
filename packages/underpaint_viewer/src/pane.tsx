import { type PointerEvent, type ReactNode, useEffect, useRef, useState } from "react";

import { css, type Desk, named, shotAt } from "./desk.ts";
import { boxOf, poseAt } from "./pose.ts";
import { Cover } from "./cover.tsx";
import type { Notes } from "./notes.ts";
import { type Player, usePlaying, useTime } from "./player.ts";
import { Set3D } from "./set.ts";

export interface Choice {
  chosen: string | undefined;
  choose: (name: string | undefined) => void;
}

interface Props extends Choice {
  desk: Desk;
  player: Player;
  notes: Notes;
  name: string;
  view: string;
  show: (view: string) => void;
}

type Inside = Omit<Props, "notes" | "name" | "view" | "show"> & { cover: ReactNode };

export const STAGE = "3D stage";
export const CAMERA = "3D camera";

/** One picture of the scene: the stage, the plan or a finished take. */
export const Pane = ({ desk, player, notes, name, view, show, ...choice }: Props): ReactNode => {
  const all = [STAGE, CAMERA, ...desk.films.map((film) => film.name)];
  const film = desk.films.find((one) => one.name === view);
  const cover = <Cover desk={desk} player={player} notes={notes} view={view} />;
  return (
    <section className="pane" aria-label={`${name} picture`}>
      <div className="views" role="group" aria-label="What to show">
        {all.map((one) => (
          <button
            key={one}
            type="button"
            aria-pressed={one === view}
            onClick={() => {
              show(one);
            }}
          >
            {one}
          </button>
        ))}
      </div>
      {film ? (
        <Film key={film.file} desk={desk} player={player} file={film.file} cover={cover} {...choice} />
      ) : (
        <Stage desk={desk} player={player} through={view === CAMERA} cover={cover} {...choice} />
      )}
    </section>
  );
};

const Stage = ({ desk, player, through, cover, chosen, choose }: Inside & { through: boolean }): ReactNode => {
  const canvas = useRef<HTMLCanvasElement>(null);
  const set = useRef<Set3D>(undefined);
  const down = useRef([0, 0]);
  const [fault, fail] = useState(false);
  const time = useTime(player);

  useEffect(() => {
    const place = canvas.current;
    const frame = place?.parentElement;
    if (!place || !frame) return undefined;
    let made: Set3D;
    try {
      made = new Set3D(place, desk);
    } catch {
      fail(true);
      return undefined;
    }
    set.current = made;
    const sizes = new ResizeObserver(() => {
      made.size(frame.clientWidth, frame.clientHeight);
    });
    sizes.observe(frame);
    return () => {
      sizes.disconnect();
      set.current = undefined;
      made.end();
    };
  }, [desk]);
  useEffect(() => set.current?.look(through), [through]);
  useEffect(() => {
    const shot = shotAt(desk, time);
    set.current?.pose(poseAt(shot, time), shot, chosen);
  }, [desk, time, chosen]);
  useEffect(() => {
    if (chosen) set.current?.goTo(chosen);
  }, [chosen]);

  const press = (event: PointerEvent): void => {
    down.current = [event.clientX, event.clientY];
  };
  const release = (event: PointerEvent): void => {
    const [x = 0, y = 0] = down.current;
    // A drag turns the view and chooses nobody.
    if (Math.hypot(event.clientX - x, event.clientY - y) > 5) return;
    const box = event.currentTarget.getBoundingClientRect();
    const across = ((event.clientX - box.left) / box.width) * 2 - 1;
    choose(set.current?.whoAt(across, 1 - ((event.clientY - box.top) / box.height) * 2));
  };

  const [wide, high] = desk.scene.picture;
  if (fault)
    return (
      <div className="screen">
        <p className="wait">This browser cannot draw in 3D. The films still play.</p>
      </div>
    );
  return (
    <div className="screen" style={{ aspectRatio: `${wide} / ${high}` }}>
      <canvas ref={canvas} onPointerDown={press} onPointerUp={release} aria-label="The stage in three dimensions" />
      {through ? undefined : <span className="hint">Drag to look round, scroll to come nearer</span>}
      {cover}
    </div>
  );
};

const share = (part: number): string => `${part * 100}%`;

/** How far a film may run from the clock before it jumps. */
const APART = 0.12;

const Film = ({ desk, player, file, cover, chosen, choose }: Inside & { file: string }): ReactNode => {
  const video = useRef<HTMLVideoElement>(null);
  const time = useTime(player);
  const playing = usePlaying(player);
  useEffect(() => {
    const film = video.current;
    if (!film) return;
    if (Math.abs(film.currentTime - time) > (playing ? APART : 0.02)) film.currentTime = time;
  }, [time, playing]);
  useEffect(() => {
    const film = video.current;
    if (!film) return;
    // A browser may refuse to play before the first click. The clock then moves the picture.
    if (playing) film.play().catch(() => undefined);
    else film.pause();
  }, [playing]);

  const [wide, high] = desk.scene.picture;
  const shot = shotAt(desk, time);
  const pose = poseAt(shot, time);
  // A take has its people elsewhere than the plan, so only the drawn films have outlines.
  const drawn = !file.startsWith("take");
  const boxes = (drawn ? desk.people : []).flatMap((person, index) => {
    const box = boxOf(pose.people[index] ?? [], pose.camera, wide / high);
    return box ? [{ person, box }] : [];
  });
  return (
    <div className="screen" style={{ aspectRatio: `${wide} / ${high}` }}>
      <video ref={video} src={`./${file}`} muted playsInline preload="auto" />
      {boxes.map(({ person, box }) => (
        <button
          key={person.id}
          type="button"
          className="who"
          aria-pressed={person.id === chosen}
          aria-label={`${named(person.id)}, in the picture`}
          style={{
            left: share(box.left),
            top: share(box.top),
            width: share(box.width),
            height: share(box.height),
            color: css(person.guide),
          }}
          onClick={() => {
            choose(person.id === chosen ? undefined : person.id);
          }}
        >
          <span>{named(person.id)}</span>
        </button>
      ))}
      {cover}
    </div>
  );
};
