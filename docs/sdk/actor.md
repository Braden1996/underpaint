# Actors and their clocks

[All topics](README.md)

Use `actor()` and chain actions in order. `Actor.id` is the name, `Actor.now` is the current second and `Actor.place` is the latest planned place. Save `now` before the next action. Use `together()` to bring clocks into step. See [Action](schema-cast.md) for each hand, pose and other option.

## spoken

Seconds that somebody needs to say a line, with a breath before it.

```text
spoken(line: string): number
```

## played

Seconds that a sentence of acting takes: more for each thing that it holds.

```text
played(does: string): number
```

## Actor

One person, whose script is written in order, as a director tells it. Each thing starts when the last one ends, and takes as long as it takes: a walk by its length, a line by its words, an act by how much is in it. The grey film shows where somebody is. `act` and `how` say how they play it, and only the video model reads them.

```text
class Actor
```

## Actor.id

```text
readonly id: string;
```

## Actor.now

The second that the script has got to.

```text
now = 0;
```

## Actor.place

```text
place: Place;
```

## Actor.constructor

```text
constructor(id: string, person: Omit<Performer, "id" | "actions">)
```

## Actor.at

Goes on at this second, or when somebody else has got to here: `osric.at(wren)`.

```text
at(time: number | Actor): this
```

## Actor.wait

Advance this actor's clock by the given number of seconds.

```text
wait(seconds: number): this
```

## Actor.act

Acts: what the grey film cannot show, without the name: `osric.act("wipes both palms on the apron")`. Say what the body does and what causes it. Without `seconds`, it takes as long as it needs.

```text
act(does: string, seconds: number = played(does)): this
```

## Actor.meanwhile

Acts while the next thing goes on. It takes no time in the script.

```text
meanwhile(does: string, seconds: number = played(does)): this
```

## Actor.how

How the last thing is played: `osric.walk(wren).how("heavy on tired feet, eyes already on the letter")`.

```text
how(words: string): this
```

## Actor.walk

Walks up to somebody or something, or through places. Stops in front of a person and clear of a prop.

```text
walk(...to: Spot[]): this
```

## Actor.go

Follow a route at the chosen pace. Stroll, walk, run and sprint cover 0.8, 1.35, 3.4 and 7.2 metres per second.

```text
go(pace: Pace, ...to: Spot[]): this
```

## Actor.look

Looks at somebody or something from now on. It takes no time, so the next thing starts at once.

```text
look(at: Named): this
```

## Actor.glance

Looks at somebody or something for a moment and then goes on as before: `red.glance(wolf).how("costs half a step")`. It takes no time, so somebody who runs keeps running.

```text
glance(at: Named, seconds = 0.8): this
```

## Actor.lookBack

Looks right behind for a moment and runs on: `red.lookBack(wolf)`. The whole upper body turns, and it costs half a step. A glance is only the head.

```text
lookBack(at: Named, seconds = 1): this
```

## Actor.reacts

Notices something that happens and does something about it, and never before it. It takes 0.15 to 0.25 seconds to notice: `red.reacts(crash).go("sprint", door)`. Name her in the `answers` of the cause as well.

```text
reacts(cause: { readonly at: number }, after = 0.2): this
```

## Actor.roll

Rolls sideways to a place: under a door that comes down.

```text
roll(to: Spot, seconds?: number): this
```

## Actor.slide

Slides to a place on one hip.

```text
slide(to: Spot, seconds?: number): this
```

## Actor.dive

Dives headlong to a place.

```text
dive(to: Spot, seconds?: number): this
```

## Actor.stumble

Trips and saves it on the way to a place. Two metres are enough.

```text
stumble(to: Spot, seconds?: number): this
```

## Actor.turn

Face a bearing in degrees clockwise from north. Allow 0.6 seconds.

```text
turn(to: number): this
```

## Actor.say

Says a line. Without `seconds`, it takes as long as its words. `to` is who it is said to, and `file` a recording of it, from the scene file: `ben.say("Behind us!", { to: ada, file: "voices/behind.mp3", seconds: 1 })`.

```text
say(line: string, how: number | { to?: Named; file?: string; seconds?: number } = {}): this
```

## Actor.hold

Hold a prop from now until `end` without advancing the clock. If a free prop has position keys after release, its path starts at the hand. Otherwise it drops.

```text
hold(prop: Named, how: Partial<Of<"hold", "prop" | "start">> = {}): this
```

## Actor.change

Does something to a prop in the hand, so that it is different from then on. `look` is how it looks after that, and every later shot says so: `osric.change(letter, "breaks the seal and unfolds it", { look: "open, the seal broken" })`.

```text
change(
    prop: Named,
    does: string,
    how: Partial<Of<"change", "prop" | "does" | "start" | "end">> = {},
    seconds: number = played(does),
  ): this
```

## Actor.wear

Comes to wear other clothes while the camera runs, and goes on with the script meanwhile: `red.at(4.4).wear({ look: "An engineer in a long red gown" }, 1.2, "from the shoulders down, the white cloth turns to silk")`. The look says all of them again, because it takes the place of the first one.

```text
wear(clothes: Omit<Outfit, "start" | "end" | "how">, seconds = 1.2, how?: string): this
```

## Actor.drop

Lets go of a prop, which falls.

```text
drop(prop: Named): this
```

## Actor.give

Hands a prop over. The hands meet 0.7 seconds from now.

```text
give(prop: Named, to: Named, hand: Hand = "right"): this
```

## Actor.reach

Puts a hand on somebody or something for some seconds.

```text
reach(at: Named, seconds = 1, how: Partial<Of<"reach", "at" | "start" | "end">> = {}): this
```

## Actor.grip

Keeps the same wrist from the catch. For a mutual grip each holds the returning arm's wrist. `blue.grip(red, "left", 3); red.grip(blue, "right", 3)`.

```text
grip(who: Named, hand: Hand, seconds: number, how?: string): this
```

## Actor.strike

Hits somebody or something. It lands 0.6 seconds from now, and `now` is then that moment.

```text
strike(at: Named, how: Partial<Of<"strike", "at" | "start">> = {}): this
```

## Actor.open

Reach in 0.6 seconds and swing the door over 1.2 seconds. Defaults to right hand, left hinge and 85 degrees.

```text
open(prop: Named, how: Partial<Of<"open", "prop" | "start" | "end">> = {}): this
```

## Actor.pose

Takes a pose for some seconds. It takes one more to stand up again.

```text
pose(pose: Of<"pose", never>["pose"], seconds: number, on?: Named): this
```

## Actor.hang

Drops, hangs by both hands from the nearest top edge of a prop for some seconds, and comes up over it, on the front, to a place on top. A hand that does something meanwhile lets go. Stand them beside the prop, as high as its top.

```text
hang(from: Named, seconds: number, up: Spot): this
```

## Actor.already

Is in a pose when the scene starts, and stays in it until `end`: `nora.already("sit", 9, bench)`.

```text
already(pose: Of<"pose", never>["pose"], end: number, on?: Named): this
```

## Actor.script

What the scene file holds.

```text
script(): Performer
```

## actor

A person whose script is written in order.

```text
actor(id: string, person: Omit<Performer, "id" | "actions">): Actor
```

## together

Everybody waits for the last one. The second at which they go on together.

```text
together(...actors: Actor[]): number
```

## Of (local type)

Everything about one kind of action that the script does not work out.

```text
type Of<Kind extends Action["kind"], Known extends string> = Omit<Extract<Action, { kind: Kind }>, "kind" | Known>;
```
