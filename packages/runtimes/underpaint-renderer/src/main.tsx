import "@underpaint/design/base.css";

import { dress, settle, Tips } from "@underpaint/design";
import { type ReactElement, type ReactNode, useEffect } from "react";
import { createRoot } from "react-dom/client";

import { worn } from "./theme.ts";

/** What `entry.effect.ts` wants to hear of the page. */
interface Net {
  /** Nothing can be seen any more. */
  broke: (fault: unknown) => void;
  stands: () => void;
}

/** What this window shows. The desktop app names it in the address, and a page that is served without a name is a desk. */
const page = async (): Promise<ReactElement> => {
  if (location.hash === "#home") {
    const { Home } = await import("./home/home.tsx");
    return <Home />;
  }
  if (location.hash === "#opening") {
    const { Opening } = await import("./home/opening.tsx");
    return <Opening />;
  }
  const { App } = await import("./app.tsx");
  return <App />;
};

const Standing = ({ stands, children }: Pick<Net, "stands"> & { children: ReactNode }): ReactNode => {
  useEffect(stands, [stands]);
  return children;
};

/** Draws the page. A fault that no `Safe` catches takes everything down, and `entry.effect.ts` shows it. */
export const start = async ({ broke, stands }: Net): Promise<void> => {
  const root = document.querySelector("#root");
  if (!root) throw new Error("the page has no place for the desk");
  dress(document.documentElement, worn());
  settle(document.documentElement);
  const shown = await page();
  createRoot(root, { onUncaughtError: broke }).render(
    <Standing stands={stands}>
      <Tips>{shown}</Tips>
    </Standing>,
  );
};
