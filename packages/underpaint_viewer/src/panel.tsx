import type { ReactNode } from "react";

import { clock, css, type Desk, keyAt, named, pictureOf, shotAt, type Told } from "./desk.ts";
import type { Choice } from "./pane.tsx";
import { boxOf, poseAt } from "./pose.ts";
import { type Player, useTime } from "./player.ts";

interface Props extends Choice {
  desk: Desk;
  player: Player;
}

/** Everything about the person who is chosen, or about the frame that is showing. */
export const Panel = ({ desk, player, chosen, choose }: Props): ReactNode => (
  <aside className="panel">
    <People desk={desk} player={player} chosen={chosen} choose={choose} />
    {chosen ? <One desk={desk} player={player} name={chosen} /> : <Now desk={desk} player={player} />}
  </aside>
);

const People = ({ desk, player, chosen, choose }: Props): ReactNode => {
  const time = useTime(player);
  const pose = poseAt(shotAt(desk, time), time);
  const [wide, high] = desk.scene.picture;
  return (
    <section aria-label="People">
      <h2>In this frame</h2>
      <ul className="people">
        {desk.people.map((person, index) => {
          const seen = boxOf(pose.people[index] ?? [], pose.camera, wide / high) !== undefined;
          const picture = pictureOf(desk, person.id);
          return (
            <li key={person.id}>
              <button
                type="button"
                aria-pressed={person.id === chosen}
                data-dim={!seen}
                style={{ color: css(person.guide) }}
                onClick={() => {
                  choose(person.id === chosen ? undefined : person.id);
                }}
              >
                {picture ? <img src={`./${picture}`} alt="" /> : <i />}
                <span>
                  <b>{named(person.id)}</b>
                  {seen ? "In the picture" : "Outside the picture"}
                </span>
              </button>
            </li>
          );
        })}
      </ul>
    </section>
  );
};

const Deeds = ({ deeds, player, whole }: { deeds: Told[]; player: Player; whole: boolean }): ReactNode => {
  const time = useTime(player);
  return (
    <ol className="deeds">
      {deeds.map((deed) => (
        <li
          key={`${deed.start} ${deed.who} ${deed.does}`}
          aria-current={time >= deed.start - 0.05 && time <= (deed.end ?? deed.start + 0.5)}
        >
          <button
            type="button"
            onClick={() => {
              player.seek(deed.start);
            }}
          >
            <time>{clock(deed.start)}</time>
            <span>{whole ? `${deed.who} ${deed.does}` : deed.does}</span>
          </button>
        </li>
      ))}
    </ol>
  );
};

const One = ({ desk, player, name }: { desk: Desk; player: Player; name: string }): ReactNode => {
  const person = desk.scene.cast.find((one) => one.id === name);
  const picture = pictureOf(desk, name);
  const deeds = desk.shots.flatMap((shot) => shot.deeds.filter((deed) => deed.who === named(name)));
  const keys = desk.keys.flatMap((key, index) => (key.people.includes(name) ? [{ key, index }] : []));
  return (
    <>
      <section aria-label={named(name)}>
        {picture ? <img className="portrait" src={`./${picture}`} alt={named(name)} /> : undefined}
        <h2>{named(name)}</h2>
        <p>{person?.look}</p>
        <p>{`${person?.height.toFixed(2) ?? "?"} m tall`}</p>
        <div className="in">
          {keys.map(({ key, index }) => (
            <button
              key={key.film}
              type="button"
              onClick={() => {
                player.seek(key.film);
              }}
            >{`Key ${index + 1}`}</button>
          ))}
        </div>
      </section>
      <section aria-label="What they do">
        <h2>What they do</h2>
        <Deeds deeds={deeds} player={player} whole={false} />
      </section>
    </>
  );
};

const Now = ({ desk, player }: { desk: Desk; player: Player }): ReactNode => {
  const time = useTime(player);
  const shot = shotAt(desk, time);
  const key = desk.keys[keyAt(desk, time)];
  const plan = desk.scene.shots.find((one) => one.id === shot.id);
  const room = pictureOf(desk, shot.id) ?? pictureOf(desk, "place");
  return (
    <>
      <section aria-label="This shot">
        <h2>{named(shot.id)}</h2>
        <p>{`${clock(shot.start)} to ${clock(shot.end)}. ${named(plan?.size ?? "")} shot, ${plan?.lens ?? "?"} mm, ${plan?.operator ?? "tripod"}.`}</p>
        {key ? <p>{key.why}</p> : undefined}
        <Deeds deeds={shot.deeds} player={player} whole />
      </section>
      {room ? (
        <section aria-label="The room">
          <h2>The room from this camera</h2>
          <img className="room" src={`./${room}`} alt="The empty room" />
        </section>
      ) : undefined}
      <details>
        <summary>The words for the video model</summary>
        <p className="prompt">{desk.prompt}</p>
      </details>
    </>
  );
};
