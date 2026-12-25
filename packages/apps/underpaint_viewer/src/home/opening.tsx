import { Button } from "@underpaint/design";
import { type ReactElement, useCallback, useEffect, useState } from "react";

import { app } from "../native.ts";
import { Waiting, Wrong } from "../waiting.tsx";

/** A window whose movie is on its way. When the command serves it, the native side sends this window there. */
export const Opening = (): ReactElement => {
  const [fault, fail] = useState<string>();
  const ask = useCallback(() => {
    app.begin().catch((error: unknown) => {
      fail(String(error));
    });
  }, []);
  useEffect(ask, [ask]);
  if (fault === undefined) return <Waiting share={0}>Opening the movie</Waiting>;
  return (
    <Wrong words={fault}>
      <Button
        onClick={() => {
          fail(undefined);
          ask();
        }}
      >
        Try again
      </Button>
    </Wrong>
  );
};
