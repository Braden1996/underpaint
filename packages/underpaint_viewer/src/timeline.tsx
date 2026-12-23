import { type PointerEvent, type ReactNode, useRef } from "react";

import { clock, css, type Desk, keyAt, named, seconds } from "./desk.ts";
import { type Notes, useNotes } from "./notes.ts";
import type { Choice } from "./pane.tsx";
import { type Player, usePlaying, useTime } from "./player.ts";

interface Props extends Choice {
  desk: Desk;
  player: Player;
  notes: Notes;
}

/** The whole film from left to right: its shots, its key frames, and what everybody does. */
export const Timeline = ({ desk, player, notes, chosen, choose }: Props): ReactNode => {
  const time = useTime(player);
  const playing = usePlaying(player);
  useNotes(notes);
  const rail = useRef<HTMLDivElement>(null);
  const all = seconds(desk);
  const share = (at: number): string => `${(at / all) * 100}%`;
  const now = keyAt(desk, time);

  const drag = (event: PointerEvent): void => {
    const box = rail.current?.getBoundingClientRect();
    if (!box || event.buttons === 0) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    player.seek(((event.clientX - box.left) / box.width) * all);
  };
  const step = (way: number): void => {
    const next =
      way > 0 ? desk.keys.find((key) => key.film > time + 0.06) : desk.keys.findLast((key) => key.film < time - 0.06);
    if (next) player.seek(next.film);
  };

  return (
    <section className="timeline" aria-label="Timeline">
      <div className="transport">
        <button
          type="button"
          onClick={() => {
            step(-1);
          }}
        >
          Previous key
        </button>
        <button
          type="button"
          className="play"
          onClick={() => {
            player.toggle();
          }}
        >
          {playing ? "Pause" : "Play"}
        </button>
        <button
          type="button"
          onClick={() => {
            step(1);
          }}
        >
          Next key
        </button>
        {notes.ready ? (
          <button
            type="button"
            aria-pressed={notes.placing}
            onClick={() => {
              player.pause();
              notes.toggle();
            }}
          >
            {notes.placing ? "Click a picture" : "Add a note"}
          </button>
        ) : undefined}
        <output>{`${clock(time)} of ${clock(all)}`}</output>
      </div>
      <div className="tracks">
        <div className="names" aria-hidden="true">
          <span>Shots</span>
          <span>Keys</span>
          {desk.people.map((person) => (
            <span key={person.id}>{named(person.id)}</span>
          ))}
          {notes.list.length > 0 ? <span>Notes</span> : undefined}
        </div>
        <div className="rail" ref={rail} onPointerDown={drag} onPointerMove={drag}>
          <div className="row shots">
            {desk.shots.map((shot) => (
              <span key={shot.id} style={{ left: share(shot.start), width: share(shot.end - shot.start) }}>
                {named(shot.id)}
              </span>
            ))}
          </div>
          <div className="row ticks">
            {desk.keys.map((key, index) => (
              <button
                key={key.film}
                type="button"
                aria-label={`Key ${index + 1}, ${clock(key.film)}: ${key.why}`}
                aria-current={index === now}
                style={{ left: share(key.film) }}
                onPointerDown={(event) => {
                  event.stopPropagation();
                }}
                onClick={() => {
                  player.seek(key.film);
                }}
              >
                {index + 1}
              </button>
            ))}
          </div>
          {desk.people.map((person) => (
            <div
              key={person.id}
              className="row acts"
              data-dim={chosen !== undefined && chosen !== person.id}
              style={{ color: css(person.guide) }}
            >
              {desk.shots.flatMap((shot) =>
                shot.deeds
                  .filter((deed) => deed.who === named(person.id))
                  .map((deed) => (
                    <button
                      key={`${shot.id} ${deed.start} ${deed.does}`}
                      type="button"
                      title={`${deed.who} ${deed.does}`}
                      aria-label={`${deed.who} ${deed.does}, ${clock(deed.start)}`}
                      style={{
                        left: share(deed.start),
                        width: share(Math.max(0.12, (deed.end ?? deed.start) - deed.start)),
                      }}
                      onPointerDown={(event) => {
                        event.stopPropagation();
                      }}
                      onClick={() => {
                        player.seek(deed.start);
                        choose(person.id);
                      }}
                    />
                  )),
              )}
            </div>
          ))}
          {notes.list.length > 0 ? (
            <div className="row notes">
              {notes.list.map((note) => (
                <button
                  key={note.id}
                  type="button"
                  aria-label={`Note on ${note.spot.view}, ${clock(note.spot.time)}`}
                  style={{ left: share(note.spot.time) }}
                  onPointerDown={(event) => {
                    event.stopPropagation();
                  }}
                  onClick={() => {
                    void notes.open(note);
                  }}
                />
              ))}
            </div>
          ) : undefined}
          <i className="head" style={{ left: share(time) }} />
        </div>
      </div>
    </section>
  );
};
