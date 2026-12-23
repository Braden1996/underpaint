import "@underpaint/design/base.css";

import { dress, Tips } from "@underpaint/design";
import { createRoot } from "react-dom/client";

import { App } from "./app.tsx";
import { worn } from "./theme.ts";

const root = document.querySelector("#root");
if (!root) throw new Error("the page has no place for the desk");
dress(document.documentElement, worn());
createRoot(root).render(
  <Tips>
    <App />
  </Tips>,
);
