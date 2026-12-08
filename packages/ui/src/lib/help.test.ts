import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

import { helpSpans } from "./help.js";

interface Case {
  help: string;
  links: string[];
}

// The cases the backend's own reading is held to, so a link drawn here is the one it opens by that place.
const CASES = JSON.parse(
  readFileSync(fileURLToPath(new URL("../../../../fixtures/help-links.json", import.meta.url)), "utf8"),
) as Case[];

describe("helpSpans", () => {
  it.each(CASES)("finds the addresses the backend finds in $help", ({ help, links }) => {
    const spans = helpSpans(help);
    expect(spans.flatMap((span) => ("link" in span ? [span.link] : []))).toEqual(links);
    expect(spans.flatMap((span) => ("link" in span ? [span.at] : []))).toEqual(links.map((_, at) => at));
    expect(spans.map((span) => ("link" in span ? span.link : span.text)).join(""), "nothing is lost").toBe(help);
  });
});
