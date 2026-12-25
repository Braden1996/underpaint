---
name: fill-the-library
description: Describe and picture every character, extra, prop and set of a movie once, and reuse them in every scene and every take. Use when faces, clothes or places change between shots, when a movie starts, or when somebody asks which pictures are missing.
---

# Fill the library

The result is a `library` in `movie.ts` that every scene takes its people, things and places from, with approved pictures of whatever the camera really sees.

## 1. Put everybody in it

```ts
export const ada = character("ada", {
  look: "A clockmaker of about sixty, cropped grey hair, round shoulders",
  keep: ["A burn scar runs over the back of her left hand"],
  versions: { shop: { look: "Leather apron over a blue work shirt" }, travelling: { look: "Long grey wool coat" } },
});
```

- `character` is somebody whom the viewer has to know again. `extras` is a group that nobody has to know, with a few different people as its `versions`. `thing` is a prop, `set` a place.
- `look` is what is true in every version. A version adds only what it changes: clothes, age, a wound, a broken seal, night.
- `keep` is what goes wrong when nobody says it: which hand, which side, how many. `avoid` is what went wrong before.
- A scene takes them with `as`: `actor("ada", { ...ada.as("shop"), height: 1.7, … })` and `place: shop.as()`. Take the `look` out of the scene then.
- One person is one entry, whatever the scenes call them.
- The library can lie outside the movie and be shared by several: import it. A picture's path starts from the folder of the movie.

`underpaint check <folder>` finds what does not fit together.

## 2. See what is missing

`underpaint library <folder>` looks through every camera and lists what it sees, the most useful first, with the pictures that are missing. **Make those, from the top, and no others.** A back that no
shot shows needs no picture. What stands in a set and plays no part belongs in the picture of the set.

## 3. Make them

Tell the person how many pictures there are and what they cost, and **wait for a yes**. Make the first two or three, show them, and only then the rest.

Every picture is a photograph from the making of this movie, in its own medium. **It is never concept art**, not a sheet of poses, not a painting of an idea.

| For        | It is                                                                                   | `shows`                 |
| ---------- | --------------------------------------------------------------------------------------- | ----------------------- |
| A person   | A costume fitting: standing at ease, not posing, plain mid grey behind, flat even light | `face`, `whole`, `back` |
| Extras     | The same, one ordinary person for each version. None may look like a lead               | `whole`                 |
| A prop     | A photograph from the prop store: used, in its real size, plain grey behind             | `whole`, `detail`       |
| A creature | The same, with the plain outline of a person beside it for its size                     | `whole`                 |
| A set      | A location photograph from where a camera would stand, **with nobody in it**            | `place`                 |
| A sky      | What the camera sees when it looks up there, at that hour                               | `sky` in the `setting`  |

- **One picture, one file, one job.** Never a grid or a strip: models copy the grid, and two faces on a sheet become two people.
- Paste `style.medium` and `style.texture` unchanged. Leave the light of the scenes out of pictures of people and props, or it follows them everywhere.
- **Start with the face.** Get it approved, then make `whole` and `back` from it.
- **Every new version is made from the first approved picture**, never from the last version. A copy of a copy is somebody else.
- For a set, start from an empty `still` of your own scene, so that doors and windows stand where the scene has them. When the picture and the scene disagree, a video model picks one, and
  you do not choose which.
- Make another hour or other weather by editing the approved picture of the place.
- A prop needs a picture of its own when it comes back or is held close. Without that, words are enough.

## 4. Write down what you made

```ts
pictures: [
  chosen("pictures/ada-face.jpg", "face", { made: { with: "…", prompt: "…", cost: "2 credits" } }),
  tried("pictures/ada-face-1.jpg", "face", { note: "Too young" }),
];
```

- Everything starts as `tried`. **Only the person makes it `chosen`.** Only chosen pictures go to a video model.
- Keep the tries, with a `note` of what was wrong, so that nobody pays for the same fault twice.
- `made` holds the model, the words and the pictures it came from. Somebody will need another one like it.

## 5. Look at all of them together

`underpaint open <folder>`, then **Library**. Ask three things: could these people stand in one movie, can you tell the leads apart from behind, and does anything look drawn while the rest is
photographed? Then put the lead into a real shot with `paint-key-frames`, before you make thirty more.
