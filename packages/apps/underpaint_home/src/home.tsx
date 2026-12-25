import { Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useCallback, useEffect, useState } from "react";

import { type About, app } from "./app.ts";
import { Begin } from "./begin.tsx";
import { Movies } from "./movies.tsx";

const styles = stylex.create({
  root: { display: "flex", height: "100dvh", backgroundColor: color.frame, userSelect: "none", cursor: "default" },
  sheet: {
    display: "flex",
    flexDirection: "column",
    flex: "1",
    marginBlock: space.s8,
    marginRight: space.s8,
    borderRadius: corner.sheet,
    overflow: "hidden",
    backgroundColor: color.sheet,
    boxShadow: `0 0 0 0.5px ${color.edge}, 0 1px 2px rgb(0 0 0 / 0.2)`,
  },
  fault: { padding: space.s24, color: color.fault },
});

/** What the app knows, as it is now. */
const useAbout = (): {
  about: About | undefined;
  fault: string | undefined;
  attempt: (what: Promise<void>) => void;
} => {
  const [about, tell] = useState<About>();
  const [fault, fail] = useState<string>();
  const ask = useCallback(() => {
    app
      .about()
      .then(tell)
      .catch((error: unknown) => {
        fail(String(error));
      });
  }, []);
  useEffect(() => {
    ask();
    const watching = app.watch(ask);
    return () => {
      watching
        .then((stop) => {
          stop();
        })
        .catch(() => undefined);
    };
  }, [ask]);
  const attempt = useCallback(
    (what: Promise<void>) => {
      what
        .then(() => {
          fail(undefined);
          ask();
        })
        .catch((error: unknown) => {
          fail(String(error));
          ask();
        });
    },
    [ask],
  );
  return { about, fault, attempt };
};

/** The first window: how to begin at the left, and the movies that were there before. */
export const Home = (): ReactElement => {
  const { about, fault, attempt } = useAbout();
  return (
    <div {...stylex.props(styles.root)}>
      <Begin about={about} attempt={attempt} />
      <main {...stylex.props(styles.sheet)}>
        {fault === undefined ? undefined : (
          <div role="alert" {...stylex.props(styles.fault)}>
            <Text>{fault}</Text>
          </div>
        )}
        {about ? <Movies movies={about.movies} attempt={attempt} /> : undefined}
      </main>
    </div>
  );
};
