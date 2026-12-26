import {
  character,
  extras,
  movie,
  sequence,
  set,
  thing,
} from "../../packages/libraries/rust/pure/block-in-script/src/ts/underpaint.ts";

// What belongs to the whole movie. The scenes take their people, things and places from here, so nobody is described twice.

export const ada = character("ada", {
  look: "A clockmaker of about sixty, cropped grey hair, round shoulders",
  keep: ["A burn scar runs over the back of her left hand"],
  versions: {
    shop: { look: "Leather apron over a blue work shirt, sleeves rolled up" },
    travelling: { look: "Long grey wool coat, buttoned to the neck" },
  },
});

export const finn = character("finn", { look: "Her son, about thirty, tall, dark curls, a brown travelling coat" });

export const passers = extras("passers-by", {
  look: "Dressed for a cold morning in a small harbour town, plain and worn",
  versions: {
    baker: { look: "A broad man with flour on his forearms" },
    clerk: { look: "A thin young woman in a black jacket, a file under one arm" },
  },
});

export const key = thing("key", { look: "A small brass key, worn smooth, a red thread through its ring" });

export const shop = set("shop", { look: "A narrow clockmaker's shop, a bench under the window, clocks on every wall" });

export const street = set("street", { look: "A steep cobbled street of tall narrow houses, the harbour at its foot" });

export default movie({
  title: "The key",
  style: {
    medium: "Live action on 16 mm film",
    lens: "Long lenses on a tripod, never wider than 35 mm",
    light: "Windows and lamps that are in the picture",
    colour: "Brass, slate blue and one red",
  },
  library: [ada, finn, passers, key, shop, street],
  sequences: [
    sequence("the-farewell", {
      setting: { hour: "Early on a winter morning", weather: "Dry and very cold", sky: "Low even cloud" },
      scenes: ["01-shop.ts", { file: "02-street.ts", setting: { weather: "The first snow, thin and slow" } }],
    }),
  ],
});
