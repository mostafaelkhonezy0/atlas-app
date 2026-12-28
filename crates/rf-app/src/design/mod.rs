//! Atlas's own interface elements: the one place an element is built. A screen calls these; it never draws its own.
//! See DESIGN.md at the repository root for the rules, and `docs/design-inventory.md` for what still has to move here.

pub mod button;
pub mod choice;
pub mod pill;
pub mod switch;
pub mod controls;
pub mod fields;
pub mod seg;
pub mod surface;
pub mod range;
