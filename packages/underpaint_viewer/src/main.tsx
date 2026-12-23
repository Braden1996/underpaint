import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./app.tsx";
import type { Desk } from "./desk.ts";

import "./style.css";
import "./panel.css";

const root = createRoot(document.querySelector("#root") as HTMLElement);

try {
  const answer = await fetch("./desk.json");
  if (!answer.ok) throw new Error(`desk.json: ${answer.status}`);
  root.render(
    <StrictMode>
      <App desk={(await answer.json()) as Desk} />
    </StrictMode>,
  );
} catch (error) {
  root.render(
    <p className="wait">
      The scene did not open: {String(error)}. Write its files beside this page with underpaint desk.
    </p>,
  );
}
