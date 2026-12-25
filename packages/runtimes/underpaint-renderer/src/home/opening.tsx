import { Button } from "@underpaint/design";
import { type ReactElement, useCallback, useEffect, useState } from "react";

import { begin } from "../begin.ts";
import { opening } from "@underpaint/bridge";
import { Notice, Waiting } from "../waiting.tsx";

/** A window whose movie is on its way. When the command serves it, the native side sends this window there. */
export const Opening = (): ReactElement => {
  const [fault, fail] = useState<string>();
  const [asks, wonder] = useState(false);
  const start = useCallback((trusted: boolean) => {
    opening
      .begin(trusted)
      .then((began) => {
        wonder(began === "asks");
      })
      .catch((error: unknown) => {
        fail(String(error));
      });
  }, []);
  useEffect(() => {
    start(false);
  }, [start]);
  const leave = (
    <Button
      onClick={() => {
        begin(opening.leave());
      }}
    >
      {asks ? "Cancel" : "Close"}
    </Button>
  );
  if (fault !== undefined) {
    return (
      <Notice title="This movie did not open" words={fault}>
        {leave}
        <Button
          look="filled"
          onClick={() => {
            fail(undefined);
            // It asks again for whatever was not answered.
            start(false);
          }}
        >
          Try again
        </Button>
      </Notice>
    );
  }
  if (asks) {
    return (
      <Notice
        title="Do you trust this movie?"
        words="Its scenes are written in TypeScript. Underpaint runs them on this computer, and they can do whatever you can do. Open it only if you trust whoever wrote it."
      >
        {leave}
        <Button
          look="filled"
          onClick={() => {
            wonder(false);
            start(true);
          }}
        >
          Open
        </Button>
      </Notice>
    );
  }
  return <Waiting share={0}>Opening the movie</Waiting>;
};
