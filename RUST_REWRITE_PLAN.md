# Rust rewrite plan for `spc`

*Status: done. The C++ described below was removed at the end; its last version is commit `26be240`.*

## Recommendation

Rewrite `spc` as one Cargo package (library plus thin binary). Keep the language, the CLI commands, the project
layout and the `config.json` format. Do not copy the C++ output bug for bug: several core features emit wrong
blocks or crash, so matching the old output exactly would preserve broken behaviour.

The old compiler is still the reference for everything it gets right. Its output for those programs becomes
committed test fixtures before any Rust is written.

## What exists today

About 3,600 lines of C++20, no tests, no CI.

| Stage | Files | What it does |
|---|---|---|
| CLI | `main.cpp` | `new`, `sprite new`, `sprite delete`; every command then also compiles |
| Project | `management/*` | Creates folders, reads and writes `config.json` |
| Lexer | `Lexer.cpp` | Line-based; tokens carry a line number only |
| Parser | `Parser.cpp` | Searches for matching braces, then shunting-yard for expressions |
| Type check | `typeCheck` on each node | `num`, `bool`, `str`, `void`; functions overload by argument types |
| Lowering | `make_*_compat`, `conv_name` | Hoists calls into temp variables, rewrites `!=`, `<=`, `>=`, `while` |
| Codegen | `compile` on each node | Writes Scratch blocks into one JSON object |
| Packaging | `compile.cpp` | Hashes SVG costumes with MD5, writes `project.sb3` |

The language: `num` variables, `fn` with `num`/`str` parameters and an optional `num` return, `if`, `while`,
`return`, arithmetic, comparison and logic operators, `//` comments, and `[stdcall]` functions that bind directly
to a Scratch opcode.

## Defects found

I built an isolated copy and ran 47 small programs plus the CLI commands. Items marked *(from code)* come from
reading the source and were not run.

### Wrong output or crash

| # | Behaviour today | Cause | In Rust |
|---|---|---|---|
| 1 | **Any `while` loop crashes the compiler** | Malformed JSON initialiser, `WhileLoopStatement.cpp:51` | Works |
| 2 | **Calling a void stdcall function twice gives both calls the last call's arguments.** `mv(1); mv(2);` moves 2 and 2. With the README bindings, `move_to_random()` goes to the mouse | Arguments pile up on a shared node and are never cleared, `FunctionExpression.cpp:157` | Bindings are immutable templates |
| 3 | `round(round(x))` drops the outer call's argument | Same shared state, line 150 | Same fix |
| 4 | Stdcall arguments are matched by position; names in the hook are ignored, so swapped names give swapped values. A constant in a hook crashes | `StdcallHook.cpp:73,92` | Bind by name, allow constants |
| 5 | `!(a == 1) && b == 2` silently loses the `!`. `((!x) && y)` is a syntax error | `Parser.cpp:441` | Correct precedence |
| 6 | Calling a normal function in an `if` condition puts a command block in a value slot | Hoisting step missing, `IfStatement.cpp:51` runs `conv_name` twice | Hoisted before the `if` |
| 7 | Function calls overwrite their caller's temporaries, with or without recursion. In Scratch's VM, `h(1) + h(10)` gave 24 instead of 17 and `fib(5)` gave 3 instead of 5 | Temps are numbered from 0 in every function but shared by the whole sprite, `FunctionExpression.cpp:121` | Temps belong to one function, and are saved around recursive calls |
| 8 | `f(num)` and `f(str)` both become the Scratch block `f %s` | `FunctionDeclaration.cpp:109` | Distinct names when they collide |
| 9 | Bare `return;` crashes | Null dereference, `ReturnStatement.cpp:11` | Works in void functions |
| 10 | `return "x"` is accepted in a `-> num` function; a missing return reuses an old value | Type is read but never compared | Compile error |

### Errors, files and build

| # | Behaviour today | In Rust |
|---|---|---|
| 11 | Type errors exit 0 and write a `project.sb3` with no targets | Non-zero exit, no file written |
| 12 | Syntax errors abort the process; assigning an undeclared variable trips an `assert` | Normal error with file, line and column |
| 13 | `project.sb3` is truncated before compiling, so a failed build destroys the last good one | Write a temp file, rename on success |
| 14 | Reserved sprite names print an error but are created anyway | Rejected |
| 15 | `sprite new ..` is accepted, and `sprite delete ..` would then delete the parent folder *(delete from code)* | Names must be a single plain folder name |
| 16 | Every command also compiles. `spc new <dir>` fails if `<dir>` is missing, and a new project cannot compile because it has no costume | Commands do one thing; `new` creates the folder and a blank default costume |
| 17 | `a -3`, `a =-1` and `2*-1` are syntax errors | Minus handled in the parser |
| 18 | Two identical costumes are written to the zip twice; extra costumes are in unspecified order | Deduplicated and sorted |
| 20 | Blocks have no `parent` links, so Scratch's VM throws on every frame while a script is running *(found during the rewrite)* | Links written on every block |
| 19 | A default CMake configure fails to build with Apple Clang (Release drops the asserts, then `-Werror`). `-DCMAKE_BUILD_TYPE=Debug` works | Replaced by `cargo build` |

## Programs that compile today but will be rejected

- A function's local variable used outside that function. Today it leaks into the rest of the script.
- A `-> num` function that returns the wrong type, or can finish without returning.
- `return <value>` at the top level or in a void function.
- Stray tokens between `)` and `{` in `if` or `while`, or after a function's return type, which are ignored today.

Found during the rewrite:

- Two parameters with the same name, the same input twice in one hook, and a parameter called `__proto__`.
- `[stdcall]` functions whose body is not a single hook. Removing `[stdcall]` makes them work.
- A `[stdcall]` call that returns a number nobody uses.
- Hook inputs without a value, and expressions in postfix order such as `1 2 +`.
- Control characters in text, such as `\b` or `\u0000`. The Scratch editor cannot load them.
- Expressions with more than 3,000 operators in a row, more than 500 levels of brackets or blocks, and `[stdcall]`
  functions that expand to more than 10,000 blocks. These used to depend on when the compiler ran out of memory.
- `config.json` files that list a sprite twice, or that have a `layer` below 1 or an unknown `rotation_style`. Scratch
  refuses the last two.

## Programs that behave differently

- A variable whose declaration was skipped, for example inside an `if`, is 0. It used to keep its last value.
- Values in a statement are read after all of its calls, and a `[stdcall]` parameter used twice has one value.

## Design

```
src/
  main.rs            exit codes, prints diagnostics
  cli.rs             clap commands
  project/           config.rs, scaffold.rs (new / sprite new / sprite delete)
  syntax/            token.rs, lexer.rs, ast.rs, parser.rs
  sema.rs            scopes, overloads, types; AST -> typed tree
  lower.rs           typed tree -> Scratch-shaped IR
  codegen.rs         IR -> blocks
  sb3.rs             targets, costumes, zip
  diagnostics.rs     error type with source span
tests/
  fixtures/          .spc inputs and expected blocks
  language.rs  cli.rs
```

What changes structurally:

- **Enums replace the class hierarchy.** `Expr` and `Stmt` with exhaustive `match`, so a missed case is a compile
  error. Defect 6 is that kind of omission.
- **Each stage has its own types.** The C++ rewrites one mutable tree in place and moves pieces out of it.
- **Codegen returns a real type**, `Operand { Number, Text, Variable, Reporter, Boolean }`. The C++ passes JSON as
  strings and inspects the first two characters to decide what it holds.
- **Stdcall bindings are parsed once** into an immutable `{ opcode, slots }` template, and each call fills a copy.
- **All failures return `Result`**, with spans on every token.

Dependencies: `clap`, `serde`, `serde_json`, `zip` (deflate only), `md-5`. Tests add `tempfile`. `serde_json` sorts
object keys by default, as nlohmann does.

### Two parts that need care

**Recursion (7).** Scratch custom blocks have their own arguments but no local variables. Functions that can call
themselves, directly or through others, save their live locals and temporaries to a per-sprite Scratch list before
the call and restore them after. Other functions keep today's simple output, so ordinary programs stay readable in
the Scratch editor.

**Calls inside conditions (1, 6).** For `if`, hoisted calls go before the block. For `while`, they go before the
loop and again at the end of the body, otherwise the condition never updates. Calls to normal functions on the
right of `&&` or `||` will always run, since hoisting has no short-circuit; this will be documented.

## Steps

Each step is one commit that builds and passes its tests.

1. **Freeze the baseline.** Move the C++ to `cpp/`, since Cargo also wants `src/`. Commit the 47 probe programs as
   fixtures, with the old compiler's blocks as expected output where they are correct and hand-written
   expectations for the defects above.
2. **Project and CLI.** Config types, `new`, `sprite new`, `sprite delete`, name validation.
   *Done when* existing `config.json` files round-trip unchanged.
3. **Lexer and parser.** Recursive descent with precedence climbing.
   *Done when* the whole README parses and every syntax error has a line and column.
4. **Semantic analysis.** Scopes, overloads, return checks, stdcall templates.
   *Done when* every type-error fixture reports the right location.
5. **Lowering and codegen.** Straight-line code, `if`, `while`, functions and stdcall first; recursion last.
   *Done when* all block fixtures match.
6. **Packaging.** Costumes, multi-sprite projects, stage globals, atomic write.
7. **Check and cut over.** Run the checks below, update the README, then delete `cpp/`, CMake and the clang configs.

`spc` with no command keeps compiling the current project; `spc build` is added as the explicit form.

## How it gets checked

- **Block fixtures.** Compare block graphs with IDs renumbered by traversal order, so a different numbering does not
  fail a test but a wrong connection does.
- **Execution.** Run generated projects in Scratch's own VM under Node and check variable values, for example
  `fib(10) = 55` and loop totals. This catches output that looks plausible but behaves wrongly. It needs the
  `scratch-vm` npm package, for development only.
- **README.** Both snippets compile, and `move_to_random()` targets `_random_`.
- **CLI.** Exit codes, no output file after a failure, unsafe sprite names refused.
- **By hand.** Open one generated `.sb3` in the Scratch editor before deleting the C++. *Status:* a demo with a
  sprite, nested loops and recursion loads and runs correctly in the online editor, opened there with browser tools.
  That also showed every script drawn on top of the others, which is fixed.

## Not included

These are missing today and stay missing unless you add them: `else` (a keyword with no parser support), `str`
variables, boolean literals, sounds, non-SVG costumes, and bundling the README bindings so users need not paste
them. `else` and the bundled bindings would be the best first additions.
