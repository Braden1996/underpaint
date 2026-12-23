import { type ReactNode, useEffect, useState } from "react";

import { Board } from "./board.tsx";
import { type Desk, named, seconds } from "./desk.ts";
import { Pane } from "./pane.tsx";
import { Panel } from "./panel.tsx";
import { Player } from "./player.ts";
import { Timeline } from "./timeline.tsx";

export const App = ({ desk }: { desk: Desk }): ReactNode => {
  const [player] = useState(() => new Player(seconds(desk)));
  const [chosen, choose] = useState<string>();
  useEffect(() => {
    const press = (event: KeyboardEvent): void => {
      if (event.target instanceof HTMLButtonElement && event.key === " ") return;
      if (event.key === " ") player.toggle();
      else if (event.key === "ArrowRight") player.seek(player.time + 1 / 24);
      else if (event.key === "ArrowLeft") player.seek(player.time - 1 / 24);
      else if (event.key === "Escape") choose(undefined);
      else return;
      event.preventDefault();
    };
    addEventListener("keydown", press);
    return () => {
      removeEventListener("keydown", press);
    };
  }, [player]);
  const last = desk.films.find((film) => film.name.startsWith("Take")) ?? desk.films[0];
  const shared = { desk, player, chosen, choose };
  return (
    <>
      <header>
        <svg viewBox="0 0 512 512" aria-hidden="true">
          <path d="M58 84C84 66 122 58 158 64C168 66 172 74 171 86C167 150 159 214 159 266C159 292 163 312 173 326C185 304 208 292 232 288C241 286 244 279 240 271C223 257 212 234 212 208C212 177 231 156 257 156C283 156 302 177 302 208C302 234 291 257 274 271C270 279 273 286 282 288C306 292 329 304 341 326C351 312 355 292 355 266C355 196 348 120 344 62C343 48 350 41 364 39C396 35 428 37 456 44C452 110 452 176 452 248C452 376 374 456 256 456C138 456 60 376 60 248C60 190 62 138 58 84Z" />
        </svg>
        <h1>{named(desk.scene.id)}</h1>
      </header>
      <main>
        <div className="panes">
          <Pane name="Left" first="3D stage" {...shared} />
          <Pane name="Right" first={last?.name ?? "3D camera"} {...shared} />
        </div>
        <Timeline {...shared} />
        <Board desk={desk} player={player} />
        <Panel {...shared} />
      </main>
    </>
  );
};
