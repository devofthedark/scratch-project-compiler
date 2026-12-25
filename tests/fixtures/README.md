# Fixtures

- `baseline/`: programs the original C++ compiler handled correctly. Each `.blocks` file was generated from its output.
  Their code is now in an `on started` block, which the original did not have.
  Calls have been made cheaper since, so the blocks around them differ from the original's. Functions that only return
  a small calculation are not called at all, and functions that nothing calls are left out, so tests of calls use ones
  that do a little more.
- `fixed/`: programs it got wrong or crashed on. The `.blocks` files were written or checked by hand.
- `types/`: programs that use text, `bool`, inferred types, constants and enums, which it did not have. Checked by hand.
- `control/`: programs that use `else`, `for`, `repeat`, `forever`, `switch`, `break`, `+=` and `[no_refresh]`, calls on
  the right of `&&` and `||`, and functions that call each other. Checked by hand.
- `library/`: programs that use the built-in functions. Checked by hand.
- `events/`: programs with several `on` blocks. Checked by hand.
- `lists/`: programs that use lists, and lists of lists. Checked by hand.
- `structs/`: programs that use structs. Checked by hand.
- `errors/`: programs that must be rejected. Each `.error` file holds `line:column: message`.

A `.blocks` file is the project's block graph written as text, so block IDs do not matter but connections do.
`#5` is a number that the compiler worked out, `$name` is a variable or list, `@name` is a function argument, and brackets are nested reporter blocks.
