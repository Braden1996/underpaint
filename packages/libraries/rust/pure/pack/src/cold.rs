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
4. Would you believe that a film camera took it? If not, name the thing that gives it away: skin or cloth like paint, light from
   nowhere, a blur over things that do not move, a face that is lit like a portrait.

For all of it:

5. {story}
6. Does anybody or anything change that should not: a face, clothes, a thing in a hand, the room?
7. Which picture is the weakest, and why?
"
    )
}

/// What the stranger is asked about the boxes in `file`, drawn where the plan has its things.
pub fn boxes(file: &str) -> String {
    format!(
        "
Now open `{file}`. It is the same, with numbered boxes. The boxes were drawn by a program that has not seen the picture, and
some of them may be empty.

8. For each box, by its number: what stands there? Name one thing in a few words, and look past anybody who stands before it. When there is only wall, floor or dark, write
   \"nothing\". When you see something there and are not sure what it is, say so.
9. Does the room look lived in or built for a test? Name what a real place like it would have, and this one has not.
"
    )
}

#[cfg(test)]
mod tests {
    use super::{boxes, cold};

    #[test]
    fn a_stranger_is_told_no_story() {
        let asked = cold("film.png", 7);
        assert!(asked.contains("7 numbered pictures in `film.png`") && asked.contains("three sentences"));
        assert!(cold("picture.png", 1).contains("one picture"));
        assert!(boxes("things.png").contains("may be empty"));
    }
}
