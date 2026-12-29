# What the owner found on their own PC

In the owner's order. Collected first, fixed together after.

## First test, 0.1.0

- [ ] **1. Desktop: an icon grows as soon as it is held to move it.** That hides where it will land.
      Wanted: it keeps its size, and the place it goes to is plain to see.
      Likely cause, not proven: our drag passes no picture (`sh/drop_util.rs`, `drag`), and Windows' `SHDoDragDrop` then
      shows its own large one at the pointer, on top of our preview of the target cell (`desk/drag.rs`).
