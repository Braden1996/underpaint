import { Avatar, Button, type Segment, Segments, Options, Tree } from "@underpaint/design";
import type { ReactElement } from "react";

import { lasting } from "./desk.ts";
import { badges, roles } from "./kinds.ts";
import { faceOf } from "./faces.ts";
import type { Order } from "./movie.ts";
import { usePresent, useStretch, useStudio } from "./studio.ts";

const ORDERS: readonly Segment<Order>[] = [
  { value: "time", name: "Longest", icon: "eye", tip: "Whoever is seen longest comes first" },
  { value: "first", name: "First", icon: "clock", tip: "In the order in which they come into the film" },
  { value: "name", name: "Name", icon: "words", tip: "By their names, from A to Z" },
];

/** Which tracks are in sight, and in what order people stand. They can go one by one, or a whole group at once. */
export const TrackOptions = (): ReactElement => {
  const { movie, hidden, show, scope, order } = useStudio();
  const groups = usePresent(useStretch());
  const isLong = scope === "movie" && movie.scenes.length > 1;
  const all = [...(isLong ? ["scenes"] : []), "shots", "keys", "sounds", ...groups.map(({ role }) => role)];
  const seen = all.filter((id) => !hidden.has(id)).length;
  const one = (id: string): { on: boolean; onChange: (on: boolean) => void } => ({
    on: !hidden.has(id),
    onChange: (on) => {
      const next = new Set(hidden);
      if (on) next.delete(id);
      else next.add(id);
      show({ hidden: next });
    },
  });
  return (
    <Options.Root>
      <Options.Trigger
        render={
          <Button icon="tune" detail={seen === all.length ? "All" : String(seen)} opens>
            Tracks
          </Button>
        }
      />
      <Options.Content>
        {isLong ? (
          <Options.Switch icon="scene" {...one("scenes")}>
            Scenes
          </Options.Switch>
        ) : undefined}
        <Options.Switch icon="camera" {...one("shots")}>
          Shots
        </Options.Switch>
        <Options.Switch icon="diamond" {...one("keys")}>
          Key frames
        </Options.Switch>
        <Options.Switch icon="sound" {...one("sounds")}>
          Sounds
        </Options.Switch>
        <Options.Separator />
        <Options.Line name="Order">
          <Segments
            label="Order"
            of={ORDERS}
            value={order}
            onChange={(next) => {
              show({ order: next });
            }}
          />
        </Options.Line>
        <Tree.Root label="People and things">
          {groups.map(({ role, all: own }) => (
            <Tree.Item
              key={role}
              open={role === "cast"}
              row={
                <>
                  <Options.Switch icon={badges[role].icon} {...one(role)} end={<Tree.Toggle of={roles[role].all} />}>
                    {roles[role].all}
                  </Options.Switch>
                </>
              }
            >
              <Tree.Children row={32}>
                {own.map((person) => (
                  <Tree.Item
                    key={person.id}
                    row={
                      <Options.Check
                        lead={<Avatar {...faceOf(person)} />}
                        end={lasting(person.seen)}
                        {...one(person.id)}
                      >
                        {person.name}
                      </Options.Check>
                    }
                  />
                ))}
              </Tree.Children>
            </Tree.Item>
          ))}
        </Tree.Root>
      </Options.Content>
    </Options.Root>
  );
};
