import { expect, test } from "bun:test";

import { faultsOf } from "./check-pages.ts";

const faults = (html: string): string[] => faultsOf("index.html", html, (file) => file === "index.html");

test("links to a file, a section or another site are held to what is there", () => {
  expect(
    faults('<a href="#films">a</a><p id="films"></p><a href="https://example.com/x">b</a><a href="/">c</a>'),
  ).toEqual([]);
  expect(faults('<a href="#gone">a</a>')).toHaveLength(1);
  expect(faults('<video poster="/gone.jpg"></video>')).toHaveLength(1);
});

test("nothing that the policy refuses gets out", () => {
  expect(faults("<script>go()</script>")).toHaveLength(1);
  expect(faults('<p style="color: red">a</p>')).toHaveLength(1);
  expect(faults('<script type="module" src="/index.html"></script>')).toEqual([]);
});
