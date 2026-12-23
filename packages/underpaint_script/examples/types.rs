//! Prints the TypeScript types of a scene.

use std::io::Write as _;

fn main() -> std::io::Result<()> {
    std::io::stdout().write_all(underpaint_script::types().as_bytes())
}
