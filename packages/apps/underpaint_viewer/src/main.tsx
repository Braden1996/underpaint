import "@underpaint/design/base.css";

import { dress, settle, Tips } from "@underpaint/design";
import type { ReactElement } from "react";
import { createRoot } from "react-dom/client";

import { worn } from "./theme.ts";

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

const root = document.querySelector("#root");
if (!root) throw new Error("the page has no place for the desk");
dress(document.documentElement, worn());
settle(document.documentElement);
createRoot(root).render(<Tips>{await page()}</Tips>);
