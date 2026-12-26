//! Questions for somebody who has not read the script. Whoever made a picture sees in it what they asked for.

/// What a stranger is asked about the numbered pictures of `file`.
pub fn cold(file: &str, count: usize) -> String {
    let pictures = if count == 1 { "one picture".to_owned() } else { format!("{count} numbered pictures") };
    let story = if count == 1 {
        "What is happening at this moment, and what happened just before it?"
    } else {
        "In three sentences: what happens, who wants what, and how does it end?"
    };
    format!(
        "# Questions for somebody who has not read the script

You look at {pictures} in `{file}`. Do not open any other file here: the plan, the words and the script would tell you
what to see. Write down what is there and not what seems to be meant. \"I cannot tell\" is a good answer.

For each picture:

1. How many people are there? Name each one by clothes and hair, and say who is on the left and who is on the right.
2. What does each of them do, which way do they look, and what is in their hands?
3. Are the bodies right? Count how many heads tall each one is: an adult is about seven and a half, a child fewer. Look at hands,
   feet and faces, and at the size of people beside each other and beside doors and chairs.
4. What holds each person up? Say what each foot stands on and what each hand holds, and whether that would carry the weight. For
   somebody who hangs, climbs or lies: how many hands hold on, does the body touch what it should lean on, and would they fall?
   Is anybody in the air with nothing under them?
5. Would you believe that a film camera took it? If not, name the thing that gives it away: skin or cloth like paint, light from
   nowhere, a blur over things that do not move, a face that is lit like a portrait.

For all of it:

6. {story}
7. Does anybody or anything change that should not: a face, clothes, a thing in a hand, the room?
8. Which picture is the weakest, and why?
"
    )
}

/// What the stranger is asked about the boxes in `file`, drawn where the plan has its things.
pub fn boxes(file: &str) -> String {
    format!(
        "
Now open `{file}`. It is the same, with numbered boxes. The boxes were drawn by a program that has not seen the picture, and
some of them may be empty.

9. For each box, by its number: what stands there? Name one thing in a few words, and look past anybody who stands before it. When there is only wall, floor or dark, write
   \"nothing\". When you see something there and are not sure what it is, say so.
10. Does the room look lived in or built for a test? Name what a real place like it would have, and this one has not.
"
    )
}

/// What the stranger is asked about a whole take, on `every` sheet with four frames of each second, and on one with both sides
/// of each cut.
pub fn closely(every: &[String], cuts: Option<&str>) -> String {
    let sheets = every.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ");
    let cuts = cuts.map_or_else(String::new, |name| {
        format!(
            "14. Open `{name}`. Each row has the last frame before a cut on the left, and the first one after it on the right. For each row:
    is everybody holding on, standing or lying in the same way, with the same hands, on the same side? Has each thing stayed
    in the same hand and in the same place? Do clothes, hair, light and room go on?
"
        )
    });
    format!(
        "
Now open {sheets}. They hold four frames of each second, in order. A few good frames make a film look better than it is, so
go through all of them. **Look for faults, and list each one with its sheet and its number.** Most takes have some.

11. For each person on each sheet: what carries the weight, from one frame to the next? Name every frame in which somebody hangs,
    floats, slides or stands in a way that no body could.
12. Follow each hand from frame to frame. Does a hand let go, change its grip, melt into something or turn up where it was not?
13. Does anybody move like a doll or a post: stiff, in one piece, with arms that do nothing, or falling over without catching
    themselves?
{cuts}"
    )
}

/// The last lines of every sheet of questions. A program reads the answer.
pub const VERDICT: &str = "
Write the worst fault first. Then end with one line, exactly in one of these two forms:

    VERDICT: usable
    VERDICT: not usable

A picture or a take with somebody who floats, a hand that holds nothing, a body that is stiff like a post, or a thing that
changes for no reason is not usable. \"None of these is good enough\" is a normal answer, and it saves money.
";

#[cfg(test)]
mod tests {
    use super::{boxes, closely, cold};

    #[test]
    fn a_stranger_is_told_no_story() {
        let asked = cold("film.png", 7);
        assert!(asked.contains("7 numbered pictures in `film.png`") && asked.contains("three sentences"));
        assert!(cold("picture.png", 1).contains("one picture"));
        assert!(boxes("things.png").contains("may be empty"));
        let whole = closely(&["every-1.png".to_owned(), "every-2.png".to_owned()], Some("cuts.png"));
        assert!(whole.contains("`every-1.png`, `every-2.png`") && whole.contains("`cuts.png`"));
        assert!(!closely(&["every-1.png".to_owned()], None).contains("14."));
    }
}
