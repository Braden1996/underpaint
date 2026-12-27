import { Button, Card, IconButton, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { named } from "../desk.ts";
import { shotAt } from "../find.ts";
import { KeyCard } from "../marks.tsx";
import type { Scene } from "../movie.ts";
import { useMoment } from "../player.ts";
import { Stage } from "../stage.tsx";
import { isAt, useScene, useStudio } from "../studio.ts";
import { Deeds, DirectingNotes, ShotFacts, TakesCard } from "./facts.tsx";
import { SeenCard, ShotsCard } from "./seen.tsx";

const styles = stylex.create({
  area: { display: "flex", flex: "1", padding: space.s8 },
  pane: { flex: "1 1 0", minHeight: 0, borderRadius: corner.row, overflow: "hidden" },
  /** The stage fills its pane. A picture of the film has its own edge. */
  whole: { backgroundColor: color.well, boxShadow: color.lift },
  person: { paddingInline: space.s12, paddingBottom: space.s8 },
  key: { paddingInline: space.s8, paddingBottom: space.s8 },
});

/** The stage, as large as there is room. */
export const Viewport = (): ReactElement => {
  const { look } = useStudio();
  return (
    <div {...stylex.props(styles.area)}>
      <div {...stylex.props(styles.pane, look !== "camera" && styles.whole)}>
        <Stage look={look} double />
      </div>
    </div>
  );
};

/** The person that somebody clicked, the key frame that the clock stands on, and the shot that is showing. */
export const StageRail = (): ReactElement => {
  const { player, chosen } = useStudio();
  const scene = useScene();
  const shot = useMoment(player, (time) => shotAt(scene, time));
  return (
    <>
      {chosen === undefined ? undefined : <Chosen id={chosen} scene={scene} />}
      <MomentCard scene={scene} />
      <Card.Root title={named(shot.id)}>
        <ShotFacts scene={scene} shot={shot} />
      </Card.Root>
      <DirectingNotes scene={scene} shot={shot} />
      <SeenCard title="In this shot" of={[shot]} />
      <ShotsCard scene={scene} />
      <TakesCard scene={scene} />
    </>
  );
};

/** What a key frame is for, as long as the clock stands on it. */
const MomentCard = ({ scene }: { scene: Scene }): ReactElement | undefined => {
  const { player } = useStudio();
  const at = useMoment(player, (time) => (player.playing ? -1 : scene.keys.findIndex(({ film }) => isAt(time, film))));
  if (at < 0) return undefined;
  return (
    <Card.Root title="Key frame">
      <div {...stylex.props(styles.key)}>
        <KeyCard scene={scene} at={at} />
      </div>
    </Card.Root>
  );
};

const Chosen = ({ id, scene }: { id: string; scene: Scene }): ReactElement | undefined => {
  const { movie, send } = useStudio();
  const person = movie.cast.find((one) => one.id === id);
  if (!person) return undefined;
  const deeds = scene.shots.flatMap((shot) => shot.deeds.filter(({ who }) => who === person.name));
  return (
    <Card.Root
      title={person.name}
      end={
        <IconButton
          icon="close"
          label="Let go"
          hotkey="Esc"
          small
          onClick={() => {
            send({ type: "choose", id: undefined });
          }}
        />
      }
    >
      <div {...stylex.props(styles.person)}>
        <Text look="note">{person.looks.at(0)?.look.words}</Text>
      </div>
      <Card.Rows>
        <Deeds of={deeds} />
      </Card.Rows>
      <div {...stylex.props(styles.person)}>
        <Button
          small
          icon="open"
          onClick={() => {
            send({ type: "open", place: { kind: "person", id } });
          }}
        >
          {`More about ${person.name}`}
        </Button>
      </div>
    </Card.Root>
  );
};
