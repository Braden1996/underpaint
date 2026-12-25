import { Page, Row, Status, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { clock } from "../desk.ts";
import { filmed } from "../find.ts";
import { useStudio } from "../studio.ts";

const styles = stylex.create({
  one: { paddingBlock: space.s8 },
  none: { display: "flex", alignItems: "center", gap: space.s8, padding: space.s8 },
  fix: { paddingInline: space.s12, paddingLeft: "36px" },
  fault: {
    marginBlock: space.s8,
    padding: space.s12,
    borderRadius: corner.row,
    backgroundColor: color.card,
    boxShadow: color.lift,
    whiteSpace: "pre-wrap",
    overflowWrap: "anywhere",
    fontVariantNumeric: "tabular-nums",
  },
  mark: { display: "grid", color: color.fault },
  idea: { color: color.quiet },
});

/** What stopped a script, and what the checks found in the scenes. */
export const Problems = (): ReactElement => {
  const { movie, faults, seek, send } = useStudio();
  const wrong = movie.library?.faults ?? [];
  return (
    <Page.Column wide>
      {[...faults].map(([script, fault]) => (
        <div key={script} {...stylex.props(styles.fault)}>
          <Text look="strong">{script}</Text>
          <Text>{fault}</Text>
        </div>
      ))}
      {faults.size === 0 && wrong.length === 0 && movie.scenes.every(({ findings }) => findings.length === 0) ? (
        <div {...stylex.props(styles.none)}>
          <Status of="done" />
          <Text>Every script runs, and every check passes</Text>
        </div>
      ) : undefined}
      {wrong.map(({ rule, who, message, fix }) => (
        <div key={`${rule} ${who} ${message}`} {...stylex.props(styles.one)}>
          <Row.Root look="list">
            <span {...stylex.props(styles.mark)}>
              <Row.Lead icon="fault" />
            </span>
            <Row.Title
              strong
              onClick={() => {
                send({ type: "view", view: "library" });
              }}
            >
              {message}
            </Row.Title>
            <Row.End>{who}</Row.End>
          </Row.Root>
          <div {...stylex.props(styles.fix)}>
            <Text look="note">{fix}</Text>
          </div>
        </div>
      ))}
      {movie.scenes.flatMap((scene) =>
        scene.findings.map((finding) => (
          <div key={`${scene.script} ${finding.rule} ${finding.who} ${finding.at}`} {...stylex.props(styles.one)}>
            <Row.Root look="list">
              <span {...stylex.props(styles.mark, finding.severity === "suggestion" && styles.idea)}>
                <Row.Lead icon={finding.severity === "suggestion" ? "lens" : "fault"} />
              </span>
              <Row.Title
                strong
                onClick={() => {
                  seek(filmed(scene, finding.at));
                  send({ type: "watch" });
                }}
              >
                {finding.message}
              </Row.Title>
              <Row.End>{`${scene.name}, ${clock(filmed(scene, finding.at))}`}</Row.End>
            </Row.Root>
            <div {...stylex.props(styles.fix)}>
              <Text look="note">{finding.fix}</Text>
            </div>
          </div>
        )),
      )}
    </Page.Column>
  );
};
