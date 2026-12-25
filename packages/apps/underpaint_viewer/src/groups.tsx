import { Arrow, Avatar, Avatars, Icon, Text } from "@underpaint/design";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useMemo } from "react";

import type { Deed } from "./desk.ts";
import { flagsOf } from "./flags.ts";
import { crafts, roles } from "./kinds.ts";
import { lay, type Laid } from "./lanes.ts";
import { Speaking } from "./marks.tsx";
import { faceOf } from "./faces.ts";
import { type Character, isPerson, linesOf, type Role, type Subject } from "./movie.ts";
import { useMoment } from "./player.ts";
import type { Group } from "./machine.ts";
import { useStudio } from "./studio.ts";
import { type Eye, isIn, LANE, shareIn, styles, Track, type TrackProps, wideIn } from "./track.tsx";

/** Seconds across the window from which on single deeds are too thin to read. */
const LONG = 45;
/** Faces beside the name of a group. */
const FACES = 3;

interface GroupProps extends TrackProps {
  role: Role;
  all: readonly Subject[];
  zoom: number;
}

/**
 * Everybody of one kind on one line: each stretch has as many stripes as there are people in the picture, in their own
 * colours, and whoever speaks is bright. Unfolded, everybody has a line of their own under it.
 */
export const GroupTrack = ({ role, all, of, zoom }: GroupProps): ReactElement => {
  const { folded } = useStudio();
  const eye = useEye(role, roles[role].all.toLowerCase());
  const isFolded = folded.has(role);
  const flags = useMemo(() => flagsOf(all, of), [all, of]);
  return (
    <>
      <Track
        height={30}
        eye={eye}
        name={
          <GroupName of={role} name={roles[role].all} count={all.length}>
            <Present of={all} />
          </GroupName>
        }
      >
        {flags.map(({ start, end, there }) => (
          <span
            key={start}
            title={there.map(({ name }) => name).join(", ")}
            {...stylex.props(styles.flag, styles.at(shareIn(of, start)), styles.wide(wideIn(of, end - start)))}
          >
            {there.map((one) => (
              <i key={one.id} {...stylex.props(styles.stripe, isPerson(one) ? styles.hue(one.hue) : styles.plain)} />
            ))}
          </span>
        ))}
        {all.map((one) => (isPerson(one) && one.speaks > 0 ? <Lines key={one.id} person={one} of={of} /> : undefined))}
      </Track>
      {isFolded
        ? undefined
        : all.map((one) =>
            isPerson(one) ? (
              <PersonTrack key={one.id} person={one} of={of} zoom={zoom} />
            ) : (
              <ThingTrack key={one.id} thing={one} of={of} />
            ),
          )}
    </>
  );
};

/** The eye of a person, a thing or a group. Whoever is in a group that is off the stage is off it too. */
const useEye = (id: string, name: string, group?: Role): Eye => {
  const { hidden, show } = useStudio();
  return {
    of: name,
    icon: "eye",
    off: hidden.has(id) || (group !== undefined && hidden.has(group)),
    onChange: () => {
      const next = new Set(hidden);
      if (!next.delete(id) && (group === undefined || !next.delete(group))) next.add(id);
      show({ hidden: next });
    },
  };
};

interface GroupNameProps {
  of: Group;
  name: string;
  count: number;
  children?: ReactNode;
}

/** The name of a group. A press folds it into one line, or shows what is in it. */
export const GroupName = ({ of, name, count, children }: GroupNameProps): ReactElement => {
  const { folded, show } = useStudio();
  const isFolded = folded.has(of);
  return (
    <button
      type="button"
      aria-expanded={!isFolded}
      onClick={() => {
        const next = new Set(folded);
        if (isFolded) next.delete(of);
        else next.add(of);
        show({ folded: next });
      }}
      {...stylex.props(styles.name, styles.group)}
    >
      <span {...stylex.props(styles.arrow)}>
        <Arrow open={!isFolded} />
      </span>
      {name}
      <span {...stylex.props(styles.count)}>{count}</span>
      {children}
    </button>
  );
};

/** Who of a group is in the picture at this second. */
const Present = ({ of }: { of: readonly Subject[] }): ReactElement | undefined => {
  const { player } = useStudio();
  const ids = useMoment(player, (time) =>
    of
      .flatMap(({ id, sights }) => (sights.some(({ start, end }) => time >= start && time < end) ? [id] : []))
      .join(" "),
  );
  if (ids === "") return undefined;
  const there = ids.split(" ").flatMap((id) => of.find((one) => one.id === id) ?? []);
  return (
    <span {...stylex.props(styles.faces)}>
      <Avatars of={there.slice(0, FACES).map(faceOf)} width={16} />
    </span>
  );
};

/** When a thing is in the picture. */
const ThingTrack = ({ thing, of }: TrackProps & { thing: Subject }): ReactElement => (
  <Track height={26} name={<SubjectName of={thing} />} eye={useEye(thing.id, thing.name, thing.role)}>
    {thing.sights.flatMap(({ start, end }) =>
      isIn(of, start, end)
        ? [
            <i
              key={start}
              {...stylex.props(
                styles.sight,
                styles.mid,
                styles.at(shareIn(of, start)),
                styles.exactly(wideIn(of, end - start)),
                styles.plain,
              )}
            />,
          ]
        : [],
    )}
  </Track>
);

const SubjectName = ({ of }: { of: Subject }): ReactElement => {
  const { chosen: picked, send } = useStudio();
  const chosen = picked === of.id;
  return (
    <button
      type="button"
      onClick={() => {
        send({ type: "open", place: { kind: isPerson(of) ? "person" : "prop", id: of.id } });
      }}
      {...stylex.props(styles.name, styles.within, chosen && styles.chosen)}
    >
      <Avatar {...faceOf(of)} width={18} />
      <Text as="span" look={chosen ? "strong" : "body"} cut>
        {of.name}
      </Text>
      {isPerson(of) ? <Speaking of={of} /> : undefined}
    </button>
  );
};

interface PersonProps extends TrackProps {
  person: Character;
  zoom: number;
}

/** When somebody is in the picture, and what they do. Over a long stretch only what they say. */
const PersonTrack = ({ person, of, zoom }: PersonProps): ReactElement => {
  const { movie } = useStudio();
  const eye = useEye(person.id, person.name, person.role);
  const [from, to] = of;
  const isLong = (to - from) / zoom > LONG;
  const laid = useMemo(() => {
    if (isLong) return [];
    const shots = movie.scenes.flatMap(({ shots: all }) => all).filter(({ start, end }) => start < to && end > from);
    return lay(
      shots.flatMap((shot) => shot.deeds.filter(({ who }) => who === person.name)),
      to,
    );
  }, [movie, person.name, from, to, isLong]);
  const lanes = Math.max(1, ...laid.map(({ lane }) => lane + 1));
  return (
    <Track height={lanes * LANE + 10} name={<SubjectName of={person} />} eye={eye}>
      {person.sights.flatMap(({ start, end }) =>
        isIn(of, start, end)
          ? [
              <i
                key={start}
                {...stylex.props(
                  styles.sight,
                  isLong && styles.long,
                  styles.at(shareIn(of, start)),
                  styles.exactly(wideIn(of, end - start)),
                  styles.deed(person.hue),
                )}
              />,
            ]
          : [],
      )}
      {isLong ? <Lines person={person} of={of} /> : undefined}
      {laid.map((one) => (
        <Block key={`${one.what.start} ${one.what.does}`} {...one} person={person} of={of} />
      ))}
    </Track>
  );
};

/** What somebody says, over a long stretch. */
const Lines = ({ person, of }: TrackProps & { person: Character }): ReactElement => {
  const { movie, seek } = useStudio();
  const lines = movie.scenes.flatMap(({ shots }) => shots.flatMap((shot) => linesOf(shot, person.name)));
  return (
    <>
      {lines.map(({ start, end, line }) => (
        <button
          key={start}
          type="button"
          title={`${person.name}: “${line}”`}
          onClick={() => {
            seek(start);
          }}
          {...stylex.props(
            styles.said,
            styles.at(shareIn(of, start)),
            styles.exactly(wideIn(of, end - start)),
            styles.voice(person.hue),
          )}
        />
      ))}
    </>
  );
};

const Block = ({
  what: deed,
  lane,
  room,
  person,
  of,
}: Laid<Deed> & TrackProps & { person: Character }): ReactElement => {
  const { player, seek } = useStudio();
  const now = useMoment(player, (time) => time >= deed.start - 0.02 && time < (deed.end ?? deed.start + 0.4));
  const says = deed.line !== undefined;
  return (
    <button
      type="button"
      title={`${crafts[deed.craft].name}. ${person.name} ${deed.does}`}
      onClick={() => {
        seek(deed.start);
      }}
      {...stylex.props(
        styles.block,
        styles.at(shareIn(of, deed.start)),
        styles.wide(wideIn(of, room)),
        styles.down(lane * LANE + 4),
        styles.deed(person.hue),
        deed.end === undefined && styles.moment,
        says && styles.speech(person.hue),
        now && styles.lit(person.hue),
      )}
    >
      <Icon name={crafts[deed.craft].icon} size={12} />
      <span {...stylex.props(styles.does)}>{says ? `“${deed.line}”` : deed.does}</span>
    </button>
  );
};
