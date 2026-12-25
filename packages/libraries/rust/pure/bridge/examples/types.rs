//! Prints the TypeScript types of every message.

use std::io::Write as _;

fn main() -> std::io::Result<()> {
    std::io::stdout().write_all(underpaint_bridge::typescript().as_bytes())
}
