import "@underpaint/design/base.css";

import { dress, native, Tips } from "@underpaint/design";
import { createRoot } from "react-dom/client";

import { Home } from "./home.tsx";

const root = document.querySelector("#root");
if (!root) throw new Error("the page has no place for the movies");
dress(document.documentElement, native()?.theme ?? "dark");
createRoot(root).render(
  <Tips>
    <Home />
  </Tips>,
);
