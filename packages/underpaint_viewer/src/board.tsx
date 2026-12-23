import { type ReactNode, useEffect, useRef } from "react";

import { clock, type Desk, keyAt, named } from "./desk.ts";
import { type Player, useTime } from "./player.ts";

/** The storyboard: every key frame as the plan draws it, and why it is one. */
export const Board = ({ desk, player }: { desk: Desk; player: Player }): ReactNode => {
  const now = keyAt(desk, useTime(player));
  const strip = useRef<HTMLOListElement>(null);
  useEffect(() => {
    const card = strip.current?.children[now];
    if (!(card instanceof HTMLElement) || !strip.current) return;
    strip.current.scrollTo({ left: card.offsetLeft - strip.current.offsetLeft - 60, behavior: "smooth" });
  }, [now]);
  return (
    <section className="board" aria-label="Storyboard">
      <h2>Storyboard</h2>
      <ol ref={strip}>
        {desk.keys.map((key, index) => (
          <li key={key.film}>
            <button
              type="button"
              aria-current={index === now}
              onClick={() => {
                player.seek(key.film);
              }}
            >
              <img src={`./${desk.stills[index]}`} alt="" loading="lazy" />
              <b>{`${index + 1}. ${named(key.shot)}, ${clock(key.film)}`}</b>
              <span>{key.why}</span>
            </button>
          </li>
        ))}
      </ol>
    </section>
  );
};
