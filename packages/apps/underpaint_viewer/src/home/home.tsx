import { Frame, Text } from "@underpaint/design";
import { color, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useCallback, useEffect, useState } from "react";

import { type About, app } from "../native.ts";
import { useReady } from "../outline.ts";
import { Begin } from "./begin.tsx";
import { Movies } from "./movies.tsx";

const styles = stylex.create({
  page: { display: "flex", flexDirection: "column", height: "100%" },
  head: { paddingLeft: space.s12 },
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

/** The first window: how to begin at the left, and the movies that were there before. It has the frame of every other window. */
export const Home = (): ReactElement => {
  const { about, fault, attempt } = useAbout();
  useReady(about !== undefined || fault !== undefined);
  return (
    <Frame.Root
      side={<Begin about={about} attempt={attempt} />}
      strip={
        <div {...stylex.props(styles.head)}>
          <Text look="strong" as="h1">
            Movies
          </Text>
        </div>
      }
    >
      <div {...stylex.props(styles.page)}>
        {fault === undefined ? undefined : (
          <div role="alert" {...stylex.props(styles.fault)}>
            <Text>{fault}</Text>
          </div>
        )}
        {about ? <Movies movies={about.movies} attempt={attempt} /> : undefined}
      </div>
    </Frame.Root>
  );
};
