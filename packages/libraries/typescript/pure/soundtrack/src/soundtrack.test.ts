import { expect, test } from "bun:test";

import { echoOf } from "./echo.ts";
import {
  type Chase,
  checkSoundtrack,
  type Contact,
  contactsOf,
  count,
  judge,
  mix,
  type Place,
  type Recording,
  soundtrack,
  spokenIn,
  type SoundtrackPlan,
  type SoundtrackRule,
  type Sounds,
  type Stereo,
} from "./index.ts";
import { bent, towards } from "./bend.ts";
import { laid, played } from "./score.ts";
import { struck } from "./strike.ts";
import { tensed } from "./tension.ts";
import { loudest, part, passed, RATE, strength } from "./tone.ts";

const HALL: Place = { name: "hall", from: 0, size: [3, 3, 12], walls: "wood", floor: "carpet" };
const CRYPT: Place = { name: "crypt", from: 4, size: [8, 7, 20], walls: "stone" };
const PLAN: SoundtrackPlan = { idea: "a door that wants to stay shut", seconds: 6, places: [HALL] };

/** A blow that rings at one tone. */
function ringing(hertz: number, seconds = 1, at = 0): Stereo {
  const one = Float32Array.from({ length: count(seconds) }, (_, index) => {
    const time = index / RATE - at;
    return time < 0 ? 0 : 0.8 * Math.sin(2 * Math.PI * hertz * time) * Math.exp(-6 * time);
  });
  return [one, one.slice()];
}

const tone = (hertz: number, seconds: number): Stereo => {
  const one = Float32Array.from(
    { length: count(seconds) },
    (_, index) => 0.5 * Math.sin((2 * Math.PI * hertz * index) / RATE),
  );
  return [one, one.slice()];
};

/** How often a sound crosses the middle in a second, halved: its tone. */
function toneOf([left]: Stereo): number {
  const crossings = left.filter((value, index) => index > 0 && value >= 0 && (left[index - 1] ?? 0) < 0).length;
  return (crossings * RATE) / left.length;
}

/** The tone of a struck thing after the blow. */
const ring = (sound: Stereo): number => toneOf(part(sound, count(0.08), count(0.4)));

/** What is left after a recording of a second has ended: only the room. */
const tail = (sound: Stereo, at: number): number => strength(part(sound, count(at + 1.05), count(at + 1.4)));

const door: Recording = { file: "door", kind: "hit", of: ["wood", "wood"], mass: 20, speed: 3 };
const blow: Contact = { at: 2, kind: "hit", what: "door", of: ["wood", "wood"], mass: 20, speed: 3 };
const FILES: Readonly<Record<string, Stereo>> = {
  body: tone(250, 6),
  rumble: tone(50, 6),
  door: ringing(400),
  voice: tone(700, 1),
  music: tone(220, 20),
};
const sounds: Sounds = (file) => FILES[file] ?? ringing(300);
const lengths = (file: string): number => sounds(file)[0].length / RATE;

const rulesOf = (more: Partial<SoundtrackPlan>): readonly SoundtrackRule[] =>
  checkSoundtrack(soundtrack({ ...PLAN, ...more }), lengths).map(({ rule }) => rule);

test("an impact log becomes contacts, with the mass that its energy tells", () => {
  const log = [
    { time: 7.5, what: "chair", material: "wood", hits: "skirting", energy: 8, speed: 2, breaks: false },
    { time: 3, measured: 3.2, what: "vase", material: "porcelain", hitsMaterial: "stone", breaks: true, side: -0.5 },
  ];
  expect(contactsOf(log, { ground: "carpet" })).toEqual([
    { at: 3.2, kind: "break", what: "vase", of: ["porcelain", "stone"], side: -0.5 },
    { at: 7.5, kind: "hit", what: "chair", of: ["wood", "carpet"], mass: 4, speed: 2 },
  ]);
  expect(() => contactsOf([{ time: 1, what: "ghost", material: "mist" }], { ground: "carpet" })).toThrow("mist");
});

test("the log of a scene has impacts and steps, and only those that a shot films are heard", () => {
  const log = {
    scene: "run",
    impacts: [
      {
        time: 12,
        end: 13,
        kind: "slide",
        what: "chair",
        material: "brick",
        hits: "red",
        hitsMaterial: null,
        speed: 36.9,
      },
    ],
    steps: [
      { time: 11, kind: "step", who: "red", foot: "left", speed: 3, hitsMaterial: "wood" },
      { time: 2, kind: "step", who: "red", foot: "right", speed: 3, hitsMaterial: "wood" },
    ],
  };
  expect(contactsOf(log, { ground: "carpet", film: (scene) => (scene < 10 ? undefined : scene - 10) })).toEqual([
    { at: 1, kind: "step", what: "red", of: ["leather", "wood"], speed: 3 },
    { at: 2, until: 3, kind: "slide", what: "chair", of: ["stone", "skin"], speed: 6 },
  ]);
  expect(contactsOf({ impacts: [], steps: [] }, { ground: "carpet" })).toEqual([]);
  expect(() => contactsOf({ scene: "run" }, { ground: "carpet" })).toThrow("impacts");
});

test("a heavier thing rings lower and longer, and a faster one is sharper", () => {
  const take = { recording: door, hit: 0 };
  const like = (more: Partial<Contact>): Stereo => struck(ringing(400), take, { ...blow, ...more }, 0.5);
  expect(ring(like({}))).toBeCloseTo(400, -1.3);
  expect(ring(like({ mass: 20 * 3.375 }))).toBeCloseTo(400 / 1.5, -1.3);
  expect(like({ mass: 60 })[0].length).toBeGreaterThan(like({})[0].length);
  expect(loudest(like({ speed: 6 }))).toBeGreaterThan(loudest(like({ speed: 0.5 })));
  expect(loudest(like({}))).toBeCloseTo(1, 1);
});

test("the crypt's echo lasts more than three times as long as the hall's", () => {
  expect(echoOf(CRYPT)[0].length).toBeGreaterThan(3 * echoOf(HALL)[0].length);
});

test("a hit is heard at its second, from its side, and the crypt answers longer than the hall", () => {
  const contacts = [
    { ...blow, side: 1 },
    { ...blow, at: 4.2 },
  ];
  const { hits } = mix({ ...PLAN, places: [HALL, CRYPT], recordings: [door], contacts }, sounds);
  expect(strength(part(hits, 0, count(1.98)))).toBe(0);
  const now = part(hits, count(2), count(2.2));
  expect(strength([now[1], now[1]])).toBeGreaterThan(2 * strength([now[0], now[0]]));
  expect(tail(hits, 4.2)).toBeGreaterThan(3 * tail(hits, 2));
}, 60_000);

test("the same plan gives the same samples", () => {
  const plan = { ...PLAN, recordings: [door], contacts: [blow] };
  expect(mix(plan, sounds).all).toEqual(mix(plan, sounds).all);
}, 60_000);

test("music goes to the moments of the film and keeps its tone", () => {
  const score = { file: "music", key: "A minor", tempo: 120, first: 0, lands: [2.1, 4.2] };
  const all = laid(score, 6);
  expect(all.map(({ from, until }) => [from, until])).toEqual([
    [0, 2.1],
    [2.1, 4.2],
    [4.2, 6],
  ]);
  expect(all[1]?.speed).toBeCloseTo(4 / 2 / 2.1, 5);
  // After two seconds at normal speed, stretch the last six beats of the recording.
  const music = played(tone(220, 5), { ...score, lands: [2, 2 + 3 / 0.95] }, 6);
  const end = music[0].findLastIndex((value) => value !== 0) + 1;
  const slower = part(music, count(2), end);
  expect(slower[0].length / RATE).toBeCloseTo(3 / 0.95, 2);
  expect(toneOf(slower)).toBeCloseTo(220, -1);
});

test("music steps back under a voice and stops in a silence", () => {
  const score = { file: "music", key: "A minor", tempo: 120, first: 0, lands: [2] };
  const lines = [{ who: "him", words: "Behind us!", file: "voice", at: 1 }];
  const { score: music } = mix({ ...PLAN, score, lines, voices: { him: "warm" }, silences: [[4, 5]] }, sounds);
  const loud = (from: number, until: number): number => strength(part(music, count(from), count(until)));
  expect(loud(1.3, 1.9)).toBeLessThan(0.6 * loud(3, 3.8));
  expect(loud(4.1, 4.9)).toBeLessThan(0.001 * loud(3, 3.8));
});

test("a filter takes away what it should", () => {
  const [left] = tone(4000, 0.5);
  const kept = passed(left, "low", 500);
  expect(strength([kept, kept])).toBeLessThan(0.05 * strength([left, left]));
});

test("a good plan is quiet, and each fault is found", () => {
  const steps = [0.5, 1, 1.5, 2, 2.5].map((at): Contact => ({ at, kind: "step", what: "her", of: ["skin", "carpet"] }));
  const bare: Recording = { file: "steps", kind: "step", of: ["skin", "carpet"], hits: [0, 0.2, 0.4, 0.6] };
  const voices = { her: "bright", him: "warm" };
  const line = { who: "her", words: "What was that?", file: "voice", at: 3 };
  const large: Contact = { ...blow, at: 5, mass: 300, speed: 6 };
  const good = {
    contacts: [...steps, large],
    recordings: [bare, door],
    voices,
    lines: [line],
    silences: [[4.4, 4.98]],
  } as const;
  expect(rulesOf(good)).toEqual([]);
  expect(rulesOf({ places: [CRYPT] })).toEqual(["no-place"]);
  expect(rulesOf({ ...good, recordings: [door] })).toEqual(["no-recording"]);
  expect(rulesOf({ ...good, recordings: [{ ...bare, of: ["metal", "metal"] }, door] })).toEqual(["other-material"]);
  expect(rulesOf({ ...good, recordings: [{ ...bare, hits: [0] }, door] })).toEqual(["same-again"]);
  expect(rulesOf({ ...good, silences: [] })).toEqual(["no-quiet"]);
  expect(rulesOf({ ...good, voices: {} })).toEqual(["no-voice"]);
  expect(rulesOf({ ...good, lines: [{ who: "her", words: "Run!", at: 3 }] })).toEqual(["no-line"]);
  expect(rulesOf({ ...good, lines: [line, { ...line, who: "him", at: 3.4 }] })).toEqual(["talk-over"]);
  expect(rulesOf({ lines: [{ ...line, at: 5.5 }], voices })).toEqual(["broken-line"]);
  expect(rulesOf({ cues: [{ file: "steam", at: 1, why: " " }] })).toEqual(["no-cause"]);
  const score = { file: "music", key: "A minor", tempo: 120, first: 0 };
  expect(rulesOf({ score: { ...score, lands: [2, 4] } })).toEqual([]);
  expect(rulesOf({ score: { ...score, lands: [2, 2.7, 4] } })).toContain("bent-music");
  const cues = ["steam", "a creak", "wind", "a bell", "a dog", "rain"].map((why) => ({ file: why, at: 1, why }));
  expect(rulesOf({ cues })).toEqual(["too-many"]);
});

test("the mix is judged by its range, and by whether words come through", () => {
  const lines = [{ who: "him", words: "Run!", file: "voice", at: 2 }];
  const plan = { ...PLAN, seconds: 10, lines, voices: { him: "warm" } };
  const mixed = mix(plan, sounds);
  expect(judge(plan, mixed, { range: 9 })).toEqual([]);
  expect(judge(plan, mixed, { range: 3 }).map(({ rule }) => rule)).toEqual(["flat"]);
  const loud = { ...plan, cues: [{ file: "voice", at: 1, until: 4, why: "a siren", louder: 24 }] };
  expect(judge(loud, mix(loud, sounds), { range: 9 }).map(({ rule }) => rule)).toEqual(["hidden-voice"]);
}, 60_000);

test("a take that plays keeps its own steps and hits, and nothing is laid under them", () => {
  const step: Contact = { at: 1, kind: "step", what: "ada", of: ["leather", "carpet"], mass: 60, speed: 2 };
  const slab: Contact = { at: 2, kind: "hit", what: "slab", of: ["stone", "wood"], mass: 200, speed: 4 };
  const stone: Recording = { file: "door", kind: "hit", of: ["stone", "wood"], mass: 100, speed: 3 };
  const plan = soundtrack({
    ...PLAN,
    contacts: [step, slab, { ...step, at: 5 }],
    recordings: [stone, { file: "boots", kind: "step", of: ["leather", "carpet"] }],
    takes: [{ file: "music", at: 0, from: 3, until: 4 }],
  });
  const mixed = mix(plan, sounds);
  expect(strength(part(mixed.steps, 0, count(4)))).toBe(0);
  expect(strength(part(mixed.steps, count(5), count(5.3)))).toBeGreaterThan(0);
  expect(strength(part(mixed.hits, 0, count(4)))).toBe(0);
  expect(toneOf(part(mixed.takes, count(1), count(3)))).toBeCloseTo(220, -1);
  expect(strength(part(mixed.takes, count(4.1), count(6)))).toBe(0);
  const takes = [{ file: "music", at: 0, until: 6 }];
  expect(rulesOf({ takes, contacts: [step] })).toEqual([]);
  expect(rulesOf({ takes: [{ file: "voice", at: 0, until: 6 }] })).toEqual(["past-end"]);
  expect(rulesOf({ takes: [...takes, { file: "music", at: 3, until: 6 }] })).toEqual(["too-many"]);
});

test("music that a phone cannot play is found, and a mix that is only deep", () => {
  const score = { file: "music", key: "A", tempo: 60, first: 0, lands: [] };
  const heard = (file: string, low?: number): readonly SoundtrackRule[] => {
    const files: Sounds = (name) => (name === "music" ? tone(low ?? 0, 20) : sounds(name));
    const plan = soundtrack({ ...PLAN, score: low === undefined ? undefined : score, takes: [{ file, at: 0 }] });
    return judge(plan, mix(plan, files), { range: 9 }).map(({ rule }) => rule);
  };
  expect(heard("body", 440)).toEqual([]);
  expect(heard("body", 50)).toEqual(["deep-music"]);
  expect(heard("rumble")).toEqual(["thin"]);
});

test("the silence before the words of a recording is no part of the line", () => {
  const recorded = ringing(300, 2, 1);
  expect(spokenIn(recorded)).toBeCloseTo(1, 1);
  const lines = [{ who: "her", words: "Wait for me!", file: "late", at: 4.5 }];
  const plan = soundtrack({ ...PLAN, lines, voices: { her: "bright" } });
  expect(
    checkSoundtrack(
      plan,
      () => 2,
      () => spokenIn(recorded),
    ),
  ).toEqual([]);
  expect(checkSoundtrack(plan, () => 2).map(({ rule }) => rule)).toEqual(["broken-line"]);
});

const heard = (track: Stereo, from: number, until: number): number => strength(part(track, count(from), count(until)));

test("the drone and the drum follow the danger, and a rise ends on its second", () => {
  const danger = [
    [0, 0],
    [1, 0.2],
    [4, 1],
    [4.01, 0],
  ] as const;
  // A one-sample drum makes each pair of taps visible in the rendered track.
  const tap = Float32Array.of(1);
  const starts = (chase: Chase): number[] => {
    const tension = { danger, drum: ["tap"], chases: [chase] };
    const [track] = tensed({ ...PLAN, tension }, () => [tap, tap]);
    const taps: number[] = [];
    for (const [index, value] of track.entries()) {
      if (value !== 0) {
        taps.push(index / RATE);
      }
    }
    return taps.filter((_, index) => index % 2 === 0);
  };
  const beats = starts({ from: 1, until: 4 });
  expect(beats[0]).toBe(1);
  const waits = beats.slice(1).map((at, index) => at - (beats[index] ?? 0));
  expect(waits.at(-1)).toBeLessThan(0.7 * (waits[0] ?? 0));
  expect(starts({ from: 0, until: 3, every: [1, 0.5] }).at(1)).toBe(1);

  const low = mix({ ...PLAN, tension: { danger, drone: "rumble" } }, sounds).tension;
  expect(heard(low, 3, 3.9)).toBeGreaterThan(2 * heard(low, 1, 1.5));
  expect(heard(low, 4.1, 6)).toBe(0);
  const tension = { danger, drum: ["door", "low"], chases: [{ from: 1, until: 4 }] };
  const drum = mix({ ...PLAN, tension }, sounds).tension;
  expect(heard(drum, 0, 0.99)).toBe(0);
  expect(heard(drum, 3, 4)).toBeGreaterThan(2 * heard(drum, 1, 2));
  const rise = mix({ ...PLAN, tension: { danger, riser: "late", rises: [[2, 3]] } }, sounds).tension;
  expect(heard(rise, 0, 1.95)).toBe(0);
  expect(heard(rise, 3.01, 6)).toBe(0);
});

test("tension that cannot be played is found", () => {
  const danger = [
    [0, 0.2],
    [5, 0.9],
  ] as const;
  const good = { danger, drone: "rumble", drum: ["door"], chases: [{ from: 1, until: 5 }] };
  expect(rulesOf({ tension: good })).toEqual([]);
  const bad: readonly SoundtrackPlan["tension"][] = [
    { ...good, danger: [] },
    { ...good, danger: [[0, 2]] },
    { danger },
    { ...good, drum: [] },
    { ...good, rises: [[1, 2]] },
    { ...good, chases: [{ from: 1, until: 9 }] },
    { ...good, chases: [{ from: 1, until: 5, every: [1, 0.05] }] },
  ];
  for (const tension of bad) {
    expect(rulesOf({ tension })).toEqual(["wrong-tension"]);
  }
});

test("a cry is taken back for its seconds only", () => {
  const cries = { file: "body", during: [[2, 3]] } as const;
  const { takes } = mix({ ...PLAN, takes: [{ file: "rumble", at: 0, cries }] }, sounds);
  const above = (from: number, until: number): number => {
    const one = passed(passed(takes[0], "high", 200), "high", 200);
    return strength(part([one, one], count(from), count(until)));
  };
  expect(above(2.2, 2.8)).toBeGreaterThan(5 * above(0.5, 1.5));
  expect(above(3.3, 5)).toBeLessThan(0.2 * above(2.2, 2.8));
  expect(rulesOf({ takes: [{ file: "rumble", at: 0, cries }] })).toEqual([]);
  expect(rulesOf({ takes: [{ file: "rumble", at: 0, until: 2, cries }] })).toEqual(["past-end"]);
  // The voices are one second long, and the cry is asked for after that.
  expect(rulesOf({ takes: [{ file: "rumble", at: 0, cries: { ...cries, file: "voice" } }] })).toEqual(["past-end"]);
});

const both = (deep: number, bright: number): Stereo => {
  const [one, two] = [tone(100, 3)[0], tone(3000, 3)[0]];
  const sum = one.map((value, index) => value * deep + (two[index] ?? 0) * bright);
  return [sum, sum.slice()];
};

const share = ([left]: Stereo): number => {
  const top = passed(passed(left, "high", 1000), "high", 1000);
  return strength([top, top]) / strength([left, left]);
};

test("the mix is bent towards the balance of the takes, and stays in time", () => {
  const [dull, bright] = [both(1, 0.1), both(1, 0.5)];
  const out = bent(dull, towards(dull, bright, 5));
  expect(share(out)).toBeGreaterThan(1.2 * share(dull));
  expect(out[0].length).toBe(dull[0].length);
  const click: Stereo = [new Float32Array(count(1)), new Float32Array(count(1))];
  click[0][20_000] = 1;
  const [left] = bent(click, towards(dull, dull, 5));
  expect(left.indexOf(Math.max(...left))).toBe(20_000);
}, 60_000);
