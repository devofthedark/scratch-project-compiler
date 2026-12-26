# Scratch Project Compiler
A text-based programming language to help students transition from block-based programming to text-based in a familiar environment.

WARNING: This is very much a proof-of-concept, if you wish to use this, you are on your own.

Here's a code snippet to help you get started:

```
fn add(num a, num b) -> num {
    return a + b;
}
on started {
    num c = add(100, add(10, 7));
}
```

And a sprite that reacts to things:

```
let score = 0;

on started {
    while (true) { turn_right_by(5); }
}

on clicked {
    score++;
    if (score == 10) { send("game over"); }
}

on key_pressed("space") { change_y_by(50); }

on received("game over") { say("You got " + str(score)); }
```

## Building

You need [Rust](https://rustup.rs) 1.89 or newer. This puts the `spc` command on your path:

```
cargo install --path .
```

## Using it

```
spc new my-game          # create a project (in the current folder if you leave out the name)
cd my-game
spc sprite new cat       # add a sprite
spc                      # compile everything into project.sb3 (same as "spc build")
spc sprite delete cat    # delete a sprite and its folder
spc build --debug        # the same, for a project that shows where it goes wrong
spc check                # look for errors and warnings without writing project.sb3
spc watch                # compile again each time a script, picture, sound or setting changes
spc format               # tidy up the spaces and lines of all scripts
```

Open `project.sb3` in the [Scratch editor](https://scratch.mit.edu/projects/editor/) with File > Load from your
computer. The editor does not notice when the file changes, so load it again after that.

`spc watch` goes on until you press Ctrl+C. If there is an error, it shows that and waits for the next change.

`spc build --debug` and `spc watch --debug` are for [finding mistakes](#finding-mistakes).

`spc format` changes the scripts of the project, and the files in its folder that they import:

- Every `{ }` indents its lines by four spaces. One that is on a single line stays there, and in every other one, each
  statement gets its own line.
- Line breaks inside a statement and single empty lines stay where they are, and so do comments.
- If a script has an error, nothing changes. `spc format --check` never changes anything, and fails if a script is not
  tidy.

The project folder is the stage, and each sprite has a folder of its own. Every one of them holds:

- `script.spc`: the code.
- `costumes/`: SVG, PNG and JPG pictures, which are backdrops in the project folder and costumes in a sprite's.
  `default_costume` in `config.json` names the one to start with, without `.svg`, `.png` or `.jpg`.
- `sounds/`: WAV and MP3 files, which `play_sound` plays by their names without `.wav` or `.mp3`.
- `config.json`: settings such as the starting position, size and layer.

The stage is 480 by 360 steps. A PNG or JPG up to that size has one pixel for each step, and a larger one has two, which
looks sharper. To fill the stage, use a picture of 480 by 360 or 960 by 720 pixels. Anything larger than that is shrunk to
fit.

Backdrops are in the middle of the stage, and sprites turn around the middle of their costume. For another point, set
`pivot_x` and `pivot_y` under `costumes` in `config.json`. They are in pixels from the top left corner of a PNG or JPG, or
in the coordinates of an SVG. If both are 0, the middle is used:

```json
"costumes": { "cat": { "pivot_x": 20, "pivot_y": 45 } }
```

## The language

A script holds variables, [constants and enums](#constants-and-enums), functions, [structs](#structs) and `on` blocks. It
can also [import other files](#code-in-other-files). Code that does something goes into an `on` block, which says when to
run it:

| Event | When it runs |
|---|---|
| `on started { }` | The green flag is clicked |
| `on clicked { }` | The sprite is clicked, or the stage in its own script |
| `on key_pressed("space") { }` | A key is pressed. The names are the ones that `key_pressed` takes, below |
| `on received("game over") { }` | A script anywhere in the project does `send("game over")` |
| `on backdrop("night") { }` | The stage switches to that backdrop |
| `on timer_above(10) { }` | The timer goes above 10 seconds |
| `on loudness_above(50) { }` | The microphone hears something louder than 50, from 0 to 100 |
| `on video_motion_above(20) { }` | The camera sees something move faster than 20, from 0 to 100. In a sprite, only what is behind it counts |
| `on makey_key_pressed("space") { }` | A key of a [Makey Makey](https://makeymakey.com) is down, and again and again until it is let go. Takes `"space"`, `"up arrow"`, `"down arrow"`, `"left arrow"`, `"right arrow"`, `"w"`, `"a"`, `"s"`, `"d"`, `"f"` or `"g"` |
| `on makey_code_pressed("left up right") { }` | These keys are pressed one after the other. Takes two or more of `left`, `right`, `up`, `down`, `space`, letters and digits |
| `on cloned { }` | In sprites: this sprite is copied, and the code runs in the copy. It can also [take values](#control) |

The timer starts at 0 when the green flag is clicked. `timer_above`, `loudness_above` and `video_motion_above` run once
each time the number is passed. To run `on timer_above(10)` every ten seconds, call `reset_timer();` in it. Scratch also
runs these three and the ones for the Makey Makey while the project is stopped, for example in the editor before the green
flag is clicked. Events of other extensions work as [raw blocks](#other-blocks).

- `let x = 1;` creates a variable, and `x = 2;` changes it. A variable keeps the type of its first value: `num` for
  numbers, `str` for text such as `"hello"`, or `bool` for `true` and `false`. You can also write the type yourself, as
  in `num x = 1;`.
- With a type, you can leave out the value: `num x;` starts at 0, `str name;` is empty, and `bool is_done;` is `false`.
  `num[] scores;` is an empty list, a [struct](#structs) starts with this in each field that has no value of its own, and
  an [enum](#constants-and-enums) with its first value. In a loop, the variable starts like this again in each round.
- Long numbers are easier to read with a `_` between digits, as in `1_000_000`. `0xff` is a number with the digits 0 to 9
  and `a` to `f`, here 255.
- Operators, from tightest to loosest: `!` and unary `-`, then `* / %`, `+ -`, `< > <= >=`, `== !=`, `&&`, `||`.
- `==` and `!=` compare two values of the same type, so `4 == "4"` is an error. Convert one side first, as in
  `4 == num("4")`.
- Two texts are equal if they have exactly the same characters, so `"07" == "7"` and `"A" == "a"` are `false`.
  Scratch's own blocks ignore upper and lower case, so this takes [more than one block](#comparing-texts).
- `<`, `>`, `<=` and `>=` compare two numbers, two values of an [enum](#the-values-of-an-enum), or two texts by
  alphabetical order. For these, `"A"` and `"a"` count as
  the same, and digits come first, so `"10" < "9"` is `true`.
- `word[0]` is the first letter of a text, and `word[length(word) - 1]` the last one. A letter that does not exist is
  empty. The letters cannot be changed one by one. The functions for text, such as `letter_of` and `substring`,
  count from 0 too.
- `+` adds two numbers, or joins two texts: `1 + 2` is `3`, and `"1" + "2"` is `"12"`. It does not mix them, so turn a
  number into text first, as in `"Score: " + str(score)`.
- `"Score: ${score}"` is a shorter way to write that. Between `${` and `}` can be everything that `str(...)` takes, also
  a calculation or a call, as in `"${score + 1} of ${best()}"`. To write the characters `${` themselves, use `\${`. A
  `$` without a `{` after it needs nothing.
- `num(...)` turns text into a number, but gives 0 if it is not one, so check it with `is_num(...)` first. `str(...)` turns
  a number, a `bool` or a [struct](#structs) into text.
- `if (...) { }` and `while (...) { }` need a `bool`, such as a comparison. After an `if` you can add
  `else if (...) { }` and `else { }`.
- `score > 9 ? "won" : "lost"` is the first value if the condition in front of the `?` is `true`, and otherwise the
  second. Only that one is worked out. Both need the same type, and cannot be lists. It can choose between more than
  two, as in `n > 0 ? "plus" : n < 0 ? "minus" : "zero"`. It binds looser than every operator, so put it in `( )` to add
  something.
- `score += 5` adds 5 to a variable that holds a number, and `score++` adds 1. `-=`, `*=`, `/=`, `%=` and `--` work the
  same way, also on a list item, as in `scores[0] += 5`. They are statements, so `let a = score++;` is an error.
  Of these, only `+=` works on text. It adds more text to the end, as in `name += "!"`.
- `for (let i = 0; i < 10; i++) { }` runs its block ten times, with `i` going from 0 to 9. The first part runs once
  at the start. The second is checked before each round, and the loop ends when it is `false`. The third runs after each
  round. A variable created in the first part only exists in the loop.
  If all three parts only use written-out whole numbers, as here, the loop becomes a "repeat 10" block, which is faster.
  That needs a loop without `break` that does not change `i` itself. If the loop does not use `i`, it is left out.
- `for (let i in 0..10) { }` is a shorter way to write the same. The number behind the `..` is not part of it, so `i` ends
  at 9. Both numbers can be calculations, as in `1..length(names) + 1`, and are worked out once, before the first round.
  If the first one is not smaller than the second, nothing runs. Nothing can change this `i`.
- `for (let score in scores) { }` goes through the items of a [list](#lists), and `score` is a copy of each one in turn.
  `for (let letter in word) { }` does the same with the letters of a text.
- With two names, as in `for (let i, score in scores) { }`, the first one is the number of the item or letter, which starts
  at 0.
- `for (ref score in scores) { score *= 2; }` changes the items themselves. See [below](#changing-the-items-of-a-list).
- `repeat (10) { }` runs its block ten times, and `forever { }` runs it until a `break;` or `return`, or until the
  project stops. `repeat` works out the number once, before the first round, and rounds it.
- `do { } while (lives > 0);` checks its condition after each round instead of before, so it runs at least once. The
  condition cannot use variables that the block creates.
- `break;` leaves the innermost loop around it, and `continue;` goes on to its next round. In a `for` loop, `continue`
  still runs the third part, and in a `do` loop it still checks the condition.
- To leave more than one loop at once, give the outer one a name, as in `rows: for (let row in board) { }`. In any loop
  inside it, `break rows;` leaves it, and `continue rows;` goes on to its next round.
- `switch (level) { case 1 { } case 2, 3 { } else { } }` runs the block of the `case` with an equal value, or the one of
  `else`, which you can leave out. It only runs that one, so it needs no `break;`, which leaves the loop around the
  `switch` as always. Values are compared as with `==`. If it is about an [enum](#constants-and-enums), `spc` warns
  about values that have no `case`, unless there is an `else`.
- With a value in each `{ }`, without a `;`, a `switch` is a value itself:
  `let name = switch (level) { case 1 { "easy" } case 2, 3 { "hard" } else { "?" } };`. Only the one that fits is worked
  out. All need the same type, and cannot be lists. It has to have an `else`, unless there is a `case` for each value of an
  enum.
- `&&` and `||` stop early: in `a > 0 && check(a)`, `check` only runs if `a > 0`.
- `fn name(num a, str b) -> num { }` creates a function. Leave out `-> num` if it returns nothing. Functions can
  be anywhere in the script, can call themselves and each other, and can share a name if their parameter types differ.
- A parameter can have a value for calls that leave it out: `fn jump(num height = 50) { }` works as `jump()` and
  `jump(80)`. The parameters after it need one too. It has to be [known in advance](#constants-and-enums), and lists and
  `ref` parameters cannot have one.
- You can write the names of parameters in front of the values: `box(width: 5, height: 2)`. Then the order does not
  matter, and you can leave out any parameter that has a value of its own. Values without a name come first. All of them
  are worked out in the order of the parameters, and not in the one of the call. This also works for the [functions of
  Scratch](#scratch-blocks), as in `say_for("Hi", time: 2)`; if a name is wrong, the error shows the right ones. The
  parts of the language that take lists or values of every type, such as `add`, `length` and `str`, have no names.
- A function can change its parameters, as in `fn countdown(num n) { while (n > 0) { n--; } }`. They are copies, so
  that does nothing to what the call gave it. To change that, use [`ref`](#functions-that-change-what-they-are-given).
- `fn first<T>(T[] list) -> T { }` creates a function [for every type](#functions-for-every-type).
- `player.move(5)` is another way to write `move(player, 5)`, for every function. That includes the
  built-in ones, as in `scores.add(5)`.
- A call to a function that only returns a small calculation, such as `add` at the top, costs nothing: the calculation
  goes where the call was, and that is also what you see in the editor. This does not happen if the statement calls
  another function that has to run first, or for blocks that wait, such as `sleep`, or if it compares texts.
- `// text` is a comment up to the end of the line, and `/* text */` can go over several lines. Large and small numbers
  can be written as `1.5e6` and `2e-3`.
- Names can have letters of every language in them, as in `größe` or `点数`, and also digits and `_`. Upper and lower case
  matter.
- Calculations with only written-out values, such as `60 * 60 * 24`, are done by `spc`, so the editor shows `86400`. Code
  that can never run, as in `if (1 > 2) { }`, is left out.
- A function that no `on` block uses, directly or through other functions, is left out of the project, and `spc` warns
  about it. One that is copied to every place that calls it has no block of its own in the editor either.
- The editor also shows variables that `spc` needs for itself: `return value` is what the last function returned,
  `temp 1` holds a result until it is used, `loop 1` is how a round of a loop ended, `found position` is for searching
  lists, `letter number` and `place in alphabet` are for comparing texts, and the list `saved values` is for functions
  that call themselves. `score number` is where a loop through a list is, `rounds left` counts for `repeat`, `switch
  value` is what a `switch` compares, `i end` is where a loop through numbers stops, `leave rows` and `continue rows`
  are for jumps to a loop with a name, `list 1` is a list without a name or a value that is needed several times, and
  `returned num[]` is the last list that a function returned. The name of a function, block or sprite can come first,
  as in `total.temp 1`.
- A variable only exists inside the `{ }` that creates it, so two loops can both have an `i`. To use a variable after an
  `if` or a loop, create it before. A name cannot be used again while its variable still exists, except that a function
  can have its own variable with the name of one outside it.
- To share a variable between `on` blocks, create it above them, outside every `{ }`. It has to start from a value that is
  [known in advance](#constants-and-enums), such as `0`, `"hi"` or `60 * 60`, and goes back to it each time the green flag is clicked, before any `on started`
  runs, unless it is [kept](#variables-that-outlast-the-green-flag). If the stage creates it, every sprite can use it too. Each clone has its own copy of its sprite's variables.
- Sprites can also use the functions of the stage, which is how they share code. Such a function runs as the sprite that
  calls it, so it can move that sprite, and a costume or sound it uses has to be one of the sprite's. The stage itself can
  only call it if it uses nothing that is just for sprites. If a sprite has its own function with the same name and types, it uses that one. The
  editor shows the function in every sprite that uses it, because Scratch has no custom blocks that sprites can share.
- `cat.hp` is the variable `hp` of the sprite `cat`, for the stage and all other sprites. They can only read it, and only
  single values: numbers, texts, enums and so on, also in a struct, as in `cat.pos.x`, but no lists. It has to be outside
  every `{ }`, and is the one of the sprite itself, and not of its clones. A variable, constant or
  enum of your own with the name `cat` comes first. For its position and the like, there are [functions](#sensing) such as `x_of("cat")`.
- The names of keys, messages and backdrops in `on` have to be [known in advance](#constants-and-enums). `spc` warns about a message that is only sent
  or only received. Messages can also [bring values](#messages).
- `[stdcall]` functions stand for a single Scratch block, like most of the ones below.
- `[no_refresh]` functions run all at once, without updating the screen in between. See
  [below](#functions-that-run-at-once).

Some things work differently from most languages, because of how Scratch runs projects:

- Function calls run before the rest of their statement, from left to right. In `a + next()`, `a` is read after `next`
  has run. Only `&&` and `||` finish their left side before a call on their right. `[stdcall]` functions are part of the
  statement itself, so they do not run early, and neither do `contains` and `index_of`. Calls in the condition of
  a loop or `wait_until` run again before each check.
- Several `on` blocks can run at the same time, taking turns after each round of a loop and whenever one waits. If two of
  them change the same variable, check that it still makes sense when they do so in between. A function's own variables
  are safe: `spc` makes a copy of the function for each `on` block if it needs one, which you can see in the editor.
- An event does not wait for its `on` block to finish. If the block is still running, `key_pressed` ignores the new event,
  and all others start the block over.
- If the order matters, the `on started` blocks turn into "when I receive [on started]" in the editor. The stage sends that
  message once every variable is set.

A function that calls itself keeps its variables in a Scratch list, which holds 200,000 values. Going deeper than
that gives wrong results without an error.

### Code in other files

`import` adds what another file declares, so that you can split a large script, or use the same functions in several
sprites or projects. This could be `shapes.spc`, next to the script of the stage:

```
// shapes.spc
const SIDES = 4;

fn draw_shape(num size, num sides = SIDES) {
    repeat (sides) { move_steps(size); turn_right_by(360 / sides); }
}
```

And this the script of a sprite, in the folder `cat`:

```
// cat/script.spc
import "../shapes.spc";

on started { draw_shape(50, sides: 3); }
```

- The path starts at the folder of the file that has the `import`, so sprites need `../` to get to a file next to the
  script of the stage. Use `/` between folders, on every system.
- `import` goes outside every `{ }`. Like constants, the ones of a file can only be used after its `import`.
- Such a file can have everything that a script can, except for `on` blocks. Put a function there instead, and call it
  from an `on` block of the script.
- Files can import each other. If several files import the same one, it is only added once.
- Sprites can use everything that the stage imports, as if it was in the stage's script, unless it is
  [`private`](#private-parts-of-a-file). For sprites that share code, that is often enough. If the stage does not import a
  file, each sprite that does has its own copy.
- This is also true for variables: the ones in a file that the stage imports are there once, for the whole project, and
  otherwise each sprite has its own. As in a script, a function can only use the variables above it.
- `spc` does not warn about functions and structs in such a file that nothing uses, and leaves them out.

#### Private parts of a file

Write `private` in front of what only its own file needs. Other files cannot use it then, and can have something else with
the same name. This could be `score.spc`:

```
// score.spc
private num points = 0;
private const MOST = 100;

private fn limit(num value) -> num { return value > MOST ? MOST : value; }

fn add_points(num more) { points = limit(points + more); }
fn points_so_far() -> num { return points; }
```

A script that imports it can call `add_points(5)`, but only the functions in `score.spc` can change `points`:

```
import "../score.spc";

num points = 3;

on started { add_points(points); say(points_so_far()); }
```

- `private` works for variables, constants, functions, structs and enums outside every `{ }`. It comes first, as in
  `private keep num best = 0;`.
- In its own file, something private hides what other files call the same.
- It works in scripts too. What is private in the script of the stage is not there for sprites, and no other script can read
  a private variable of a sprite, as in `cat.hp`.
- Functions for everyone can return a private struct. Other files can store it with `let` and use its fields, but not
  create one.
- In the editor, a private variable has a number behind its name if there is another one that is called the same, such as
  `points 2`.

### Constants and enums

A constant gives a name to a value that never changes. An enum is a type with a few values that have names:

```
const SPEED = 5;
const FAST = SPEED * 2;
const GAME_OVER = "game over";

enum State { menu, playing, won }

let state = State.menu;

on started {
    state = State.playing;
    forever {
        switch (state) {
            case State.menu { say("Click me!"); }
            case State.playing { move_steps(FAST); }
            case State.won { break; }
        }
    }
    send(GAME_OVER);
}
on clicked { state = State.won; }
on received(GAME_OVER) { say("Bye!"); }
```

- A constant needs a value that is known in advance, before anything runs: a written-out one, another constant, or a
  calculation with these, such as `"Level " + str(FIRST + 1)`. It can be a `num`, `str`, `bool`, enum or struct.
  The same goes for other places that need such a value.
- The calculation can use the [functions that come with `spc`](#scratch-blocks), as in `const HALF = floor(SPEED / 2);`
  or `const LAST = length(LEVELS) - 1;`, if they always give the same result. That leaves out ones such as `random` and
  `answer`. The functions of the script only work while the project runs. `spc` does the calculation, so the project
  only has the result. For `asin`, `ln` and others like them, its last digit can differ from what a browser gives.
- A constant can also be a list, as in `const LEVELS = ["cave", "castle"];`, or have lists in it. Nothing can change it,
  so copy it first if you need to, as in `let levels = LEVELS;`. The editor shows it as a list. Other constants can use
  its items, as in `const FIRST = LEVELS[0];`, and an item that it does not have is an error there. A function can also
  make the list, as in `const WORDS = split("up,down", ",");`.
- Constants can be outside every `{ }` or in a block. One that uses another constant or a struct comes after it.
- Enums have to be outside every `{ }`. Each one is a type of its own, so `State.menu` can only be compared with another
  `State`, and a typing mistake such as `State.meun` is an error. `str(state)` gives its name as text, and `say` shows it.
- The name of an enum is also a [list](#lists) with all of its values, in the order in which the enum has them. See
  [below](#the-values-of-an-enum).
- `State(answer(), State.menu)` is the value with the name that a text has, here `State.menu` if there is none. Upper
  and lower case do not matter. If the text is [known in advance](#constants-and-enums), one value is enough, as in
  `State("won")`.
- Values of an enum cannot only differ in upper and lower case, because Scratch cannot tell these apart.
- Sprites can use the constants and enums of the stage.
- Scratch has neither, so the editor shows the value of a constant that is not a list, and an enum is a text such as `menu`.
  To go through all values or find one, the editor has a list such as `State values`.

#### The values of an enum

Wherever a list works, so does the name of an enum. That is how to count its values or go from one to the next:

```
enum Season { spring, summer, autumn, winter }

let season = Season.spring;

fn next(Season from) -> Season {
    return Season[(index_of(Season, from) + 1) % length(Season)];
}
on started {
    for (let other in Season) { say_for(str(other), 1); }
    season = next(season);
    if (season > Season.spring) { say("It is getting warm!"); }
}
```

| Code | What it does |
|---|---|
| `for (let season in Season) { }` | Go through all values |
| `length(Season)` | How many there are, here 4. This is [known in advance](#constants-and-enums) |
| `index_of(Season, season)` | The number of a value. As in every list, the first one is 0 |
| `Season[2]` | The value with this number, here `Season.autumn` |
| `random_item(Season)` | One of the values by chance |
| `join(Season, ", ")` | The names of all values as one text |
| `Season[] rest = Season;` | A list of your own that starts with all values, for example to `shuffle` it |

- `<`, `>`, `<=` and `>=` compare two values of the same enum by their order in it, so `Season.spring < Season.winter`.
  `sort` uses that order too.
- The values of the enum itself cannot change, so `add(Season, ...)` and `shuffle(Season)` are errors.
- In a function [for every type](#functions-for-every-type), all of this works with `T` if it stands for an enum.

### Variables that outlast the green flag

A variable outside every `{ }` can start with `keep` or `cloud`. The green flag then leaves it alone:

```
// stage
keep let runs = 0;
cloud num best = 0;

on started { runs++; }
on received("game over") { if (runs > best) { best = runs; } }
on clicked { send("game over"); }
```

- `keep` works for every type, lists and structs included, for the stage and for sprites. The value lasts until someone
  closes or reloads the project. In the editor, saving the project saves the value too, but the next `spc` starts over.
- `cloud` keeps the value on Scratch's servers, where everyone who uses the project shares it, which is what a high score
  needs. Scratch only does that for projects on its website and people who are signed in, and it has more rules for new
  accounts. Everywhere else, such a variable works like one with `keep`.
- Only the stage can create `cloud` variables, at most 10 of them, and they have to be a `num`. Every sprite can use them.
  The editor shows them with a cloud in front, as in `☁ best`.
- Others can change a `cloud` variable at any time, and changes take a moment to arrive.

### Functions that change what they are given

A function gets a copy of each value, so changing it does nothing for the code that calls the function. With `ref` in
front of the type, it gets the variable itself:

```
struct Enemy { str name; num hp; }
Enemy boss = Enemy("dragon", 100);
Enemy[] enemies = [Enemy("bat", 10), Enemy("rat", 5)];

fn hurt(ref Enemy enemy, num damage) {
    enemy.hp -= damage;
    if (enemy.hp < 0) { enemy.hp = 0; }
}
on started {
    boss.hurt(20);
    enemies[0].hurt(3);
}
```

- What you give it has to be something that can change: a variable, an item of a list, a field of one, or another `ref`
  parameter. `ref` works for `num`, `str` and `bool` too, as in `fn swap(ref num a, ref num b)`.
- The number of an item is worked out once, before the function starts.
- Scratch cannot do this, so the editor shows a custom block for each variable or list that the script gives to the
  function, such as `hurt (boss)` and `hurt (enemies)`. The one for a list takes the number of the item.
- `[stdcall]` functions cannot have any.

### Functions for every type

A function that does the same for numbers, texts and everything else can leave the type open. Give it a name in `< >`:

```
struct Enemy { str name; num hp; }
Enemy[] enemies = [Enemy("bat", 10), Enemy("rat", 5)];

fn first<T>(T[] list) -> T { return list[0]; }

fn swap<T>(ref T a, ref T b) {
    let old = a;
    a = b;
    b = old;
}
on started {
    swap(enemies[0], enemies[1]);
    let names = ["Ann", "Bo"];
    say(first(names) + " meets " + first(enemies).name);
}
```

- Each call shows what `T` stands for: here a `str` and an `Enemy` for `first`. So `T` has to be the type of a parameter
  without a value of its own, as in `T a`, `T[] list` or `T[][] rows`. There can be several, as in `<A, B>`.
- `T` can be anything but a list. For lists, write `T[]` or `T[][]`.
- `spc` checks the function for each type that something calls it with. `a * 2` is fine as long as `T` is a `num`, and an error
  says what `T` was. If nothing calls the function, its code is not checked.
- If `T` is an [enum](#the-values-of-an-enum), it is also a list of its values, as in `for (let value in T) { }`,
  `length(T)` or `T[0]`. So `fn next<T>(T from) -> T { return T[(index_of(T, from) + 1) % length(T)]; }` works for every
  enum.
- A function with the same name for one type comes first, such as `fn first(str[] list) -> str`.
- A function can also take or return a [struct for every type](#structs-for-every-type), such as `Stack<T>`.
- The editor shows a custom block for each type, because Scratch has nothing like this.

### Functions that run at once

Scratch updates the screen after a round of a loop that moves or changes something. That is what makes an animation
visible, but it slows down everything else: while any sprite is moving, a loop in another script only gets about one
round for each of the 30 updates in a second. Write `[no_refresh]` before the `{` of a function that should not wait for
the screen, such as a long calculation or a drawing that should appear in one go:

```
fn sum_up_to(num last) -> num [no_refresh] {
    let sum = 0;
    for (let i = 1; i <= last; i++) { sum += i; }
    return sum;
}
on started { say(sum_up_to(1000)); }
```

- This is the "Run without screen refresh" setting of a custom block. The functions that it calls also run that way while
  it calls them.
- `spc` gives a hint if a function only calculates, but has to wait because another script keeps moving something. It
  leaves out functions that could be waiting for something or showing their progress, so it does not find all of them.
- Nothing else in the project can run at the same time, so keep these functions short. After half a second, Scratch lets
  the other scripts run and updates the screen once, and then goes on.
- For the same reason, do not use one for a loop that waits for something, such as `while (!mouse_down()) { }`, or for
  one that never ends.
- `sleep`, `wait_until`, `send_and_wait` and the `glide_to` functions would freeze the project, so using them here is an
  error, also through another function. Waiting for an answer, a sound or a bubble is fine.

### Comparing texts

Scratch thinks that "A" and "a" are equal, and has no block that tells them apart. It does tell the names of sprites
apart, so `spc` uses those. If a project compares texts that could have letters in them, the editor also shows:

- A custom block called `... is the same text as ...`, which looks at one letter after the other.
- A hidden sprite with the alphabet as its name. Without it, upper and lower case count as the same.
- The lists `all letters`, `letters before` and `letters after`, which the stage has for the custom block.

The function `contains` uses these too, and becomes a custom block of its own. It goes through the whole text, so it is
slower than Scratch's block, which ignores upper and lower case.

If upper and lower case do not matter, such as for an answer that someone typed, use
`equals_ignoring_case(answer(), "yes")` or `contains_ignoring_case(answer(), "yes")`. They need none of this.

This works for Latin letters, including those of European languages and Vietnamese, and for Greek and Cyrillic. In other
alphabets, two texts that only differ in upper and lower case can still count as equal, unless both are written out.

`to_lowercase` and `to_uppercase` know the same letters and leave all others as they are. Each is a custom block that
looks letters up in the lists `all letters` and `capital letters`, and does not need the hidden sprite. `"ß"` turns into
`"SS"`, and `"Σ"` always into `"σ"`, also at the end of a word.

## Structs

A struct is a type of your own that keeps several values together:

```
struct Point { num x; num y; }
struct Player { Point pos; str name; }

Player player = Player(Point(0, 0), "Ann");

fn distance(Point a, Point b) -> num {
    return sqrt(pow(a.x - b.x, 2) + pow(a.y - b.y, 2));
}

fn halfway(Point a, Point b) -> Point {
    return Point((a.x + b.x) / 2, (a.y + b.y) / 2);
}

on started {
    let goal = Point(100, 50);
    player.pos.x += 10;
    player.name = "Bo";
    player.pos = halfway(player.pos, goal);
    say(distance(player.pos, goal));
}
```

- `Point(100, 50)` creates a struct. It takes a value for each field, in the order in which they are declared. You can
  also write the name of the field in front, as in `Point(y: 50, x: 100)`, and then the order does not matter. Values
  without a name come first.
- A field can have a value to start from, as in `struct Enemy { str name; num hp = 10; }`. Then you can leave it out:
  `Enemy("bat")` has 10 `hp`, and `Enemy("rat", hp: 5)` has 5. The value has to be
  [known in advance](#constants-and-enums), such as `0`, `"hi"` or `Point(0, 0)`.
- Declare structs outside every `{ }`. If the stage declares one, every sprite can use
  it too. A struct can have others in it, but not itself. It can also have [lists](#lists-in-structs).
- A struct cannot have the name of a built-in function, such as `size`. `spc` warns about a struct that nothing uses.
- Setting a variable to a struct, or giving one to a function, makes a copy. Changing the copy does not change the
  original. A function that should change a struct can return the new one, as in `p = moved(p);`, or
  [take it with `ref`](#functions-that-change-what-they-are-given).
  `spc` warns about `moved(p);`, which leaves `p` as it is, if that is all the function does.
- The same goes for `let e = enemies[0]; e.hp -= 1;`, which does not change the enemy. Add `enemies[0] = e;`, or write
  `enemies[0].hp -= 1;` instead. In a loop, [`ref`](#changing-the-items-of-a-list) does that. `spc` warns about a
  change to a copy if nothing uses it. This also works for copies that a function returns, as in `let e =
  weakest(enemies); e.hp -= 1;`. If the change is only checked afterwards, as in `if (e.hp <= 0) { ... }`, it warns if
  nothing in the project changes the `hp` of the enemies themselves.
- Two structs are different types, even if they have the same fields.
- Two structs of the same type are equal if all of their fields are, so `player.pos == goal` compares both `x` and `y`.
  Comparing a struct with anything else is an error.
- `str(player)` turns a struct into text that looks like it does in a script, as in `Player(Point(0, 0), "Ann")`. `say`,
  `think`, `say_for` and `think_for` also take a struct and show the same, which helps to find mistakes.
- A struct has at most 100 values and lists, counting the ones of the structs in it. `[stdcall]` functions cannot take or
  return one.
- Scratch has no structs, so the editor shows a variable for each value, such as `player.pos.x`. A function has an input
  for each value too, and leaves the ones it returns in `return value`, `return value 2` and so on.

### Structs for every type

A struct can leave the types of its fields open too, just like [a function](#functions-for-every-type):

```
struct Pair<A, B> { A first; B second; }
struct Stack<T> { T[] items; }

Stack<num> stack = Stack([]);

fn push<T>(ref Stack<T> stack, T item) {
    add(stack.items, item);
}
fn turned<A, B>(Pair<A, B> pair) -> Pair<B, A> {
    return Pair(pair.second, pair.first);
}
on started {
    push(stack, 5);
    let best = Pair(12, "Ann");
    say(turned(best).first + " has " + str(stack.items[0]));
}
```

- As a type, write what the names stand for: `Pair<num, str>`. That can be any type but a list, and also another one of
  these, as in `Pair<num, Stack<str>>`. For lists, let the struct have a field such as `T[] items;`.
- `Pair(12, "Ann")` finds out the types from the values, or from what needs it, such as `Stack<num> stack = Stack([]);`. If
  neither shows them, as in `let stack = Stack([]);`, write `Stack<num>([])`.
- `Pair<num, str>` and `Pair<str, num>` are different types, so one cannot be stored in a variable for the other.
- Every name has to be the type of a field, or be in one, as in `Pair<T, num> pair;`.
- A value to start from has to fit each type that the script uses the struct with. `T value = 0;` is fine as long as `T`
  is `num`.
- `f(a < b, c > (d))` looks like a struct with types, so put brackets around such comparisons: `f((a < b), c > (d))`.
- `str(best)` leaves out the types, as in `Pair(12, "Ann")`.

## Lists

```
num[] scores = [];

on started {
    add(scores, 30);
    add(scores, 50);
    scores[0] = 35;

    for (let score in scores) {
        say_for(score, 1);
    }
}
```

`let names = ["Ann", "Bo"];` creates a list with items in it. All items have the same type. An empty list needs its type
written down: `num[]`, `str[]`, `bool[]`, or a [struct](#structs) such as `Enemy[]`.

The first item is number 0, so the last one is `scores[length(scores) - 1]`. Scratch counts from 1, so in the editor
every number is one higher. The letters of a text count from 0 too, in `name[0]` as well as in functions such as
`letter_of(0, name)`.

| Code | What it does |
|---|---|
| `scores[0]` | Get an item |
| `scores[0] = 5;` | Change an item |
| `scores = [1, 2];` | Replace every item. `scores = others;` copies another list |
| `add(scores, 5);` | Add an item to the end |
| `insert(scores, 0, 5);` | Add an item before the one with this number |
| `remove(scores, 0);` | Remove the item with this number |
| `clear(scores);` | Remove every item |
| `length(scores)` | How many items there are |
| `contains(scores, 5)` | Whether an item is equal to this, as with `==` |
| `index_of(scores, 5)` | The number of the first item that is equal to this, or -1 |
| `pop(scores)` | Remove the last item, and get it |
| `random_item(scores)` | Get one of the items by chance |
| `join(scores, ", ")` | All items as one text, with this between them |
| `sort(scores);` | Sort numbers from small to large, texts as [`comes_before`](#numbers-and-text) does, or values of an [enum](#the-values-of-an-enum) by their order in it |
| `sort(enemies.hp);` | Sort a list of [structs](#structs) by one of their fields, which is a `num`, `str` or enum |
| `reverse(scores);` | Turn the order around. After `sort`, the largest comes first |
| `shuffle(scores);` | Put the items in an order by chance |
| `add_all(scores, others);` | Add every item of another list to the end |
| `fill(scores, 0, 10);` | Replace every item, here with ten times 0 |
| `slice(scores, 1, 3)` | A new list with the items from number 1 up to number 3, but without that one. If you leave out the 3, it goes on to the end |
| `is_empty(scores)` | Whether there are no items |
| `sum(scores)`, `min(scores)`, `max(scores)` | All numbers added up, or the smallest or largest one |

- An item that does not exist is empty. It shows as nothing, and counts as 0 in calculations and as `false` in
  conditions, but is not `==` to either. Changing or removing one does nothing. `spc` warns about a written-out number
  that is too large, such as `names[9]` if nothing ever adds items to `names` and it has two. In all other cases, check
  `length(names)` first if you are not sure. A [debug build](#finding-mistakes) shows where that is missing.
- Lists follow the same rules as variables for where they can be used and shared. One outside every `{ }` starts with
  items that are [known in advance](#constants-and-enums), and goes back to them each time the green flag is clicked, unless it starts with `keep`.
- A function can take lists, as in `fn weakest(Enemy[] list) -> Enemy { ... }`, which is called as `weakest(enemies)`. It
  gets the list itself and not a copy, so `add(list, ...)` in the function changes `enemies`. Scratch cannot give lists
  to a custom block, so the editor shows one for each list, such as `weakest (enemies)` and `weakest (pets)`.
- `[stdcall]` functions cannot take lists.
- You can also give it a list without a name, as in `sum([1, 2, 3])` or `sum(evens(scores))`.
- A function can return a list, as in `fn evens(num[] from) -> num[] { ... }`. What it returns is a copy, so
  `let found = evens(scores);` gives you a list of your own. `let old = scores;` copies a list too. Copying takes longer
  for longer lists, because Scratch has to go through the items.
- Lists cannot be compared, but their items can.
- `str(scores)` turns a list into text that looks like it does in a script, as in `[35, 50]` or `["Ann", "Bo"]`. `say`,
  `think` and `"${scores}"` do the same. `join` only puts something between the items. A list with lists in it cannot be
  turned into text, but its rows can.
- There is `sort(num[])`, `sort(str[])` and a `sort` for the values of each enum. `sum`, `min` and `max` take numbers, and the other functions in the table take
  every list. A script can have its own functions with the names from `pop` on. In the editor, these are custom blocks,
  except for `is_empty`.
- `pop`, `random_item`, `min` and `max` give an empty item if the list is empty.
- If `sort` finds several items that are the same, or have the same `hp`, these can end up in any order.
- A function that calls itself, also through another one, can create lists and pass on any list. While the inner call runs,
  the lists of the outer one are in `saved values`. Putting them there and back takes longer for longer lists, and the
  editor shows a custom block for each, such as `save found` and `restore found`.
- A loop through a list checks its length before each round. If you remove items in the loop, it skips the ones that move
  up, so go from the last to the first with `for (let i = length(scores) - 1; i >= 0; i--) { }` instead.
- If the loop adds items to the end, it goes through these too. `for (let i in 0..length(scores)) { }` does not, because it
  works out the length only once.
- A list holds at most 200,000 items. Adding more does nothing.
- A list of structs works the same way, and `enemies[0].hp -= 1` changes one field of an item. The editor shows a
  list for each value, such as `enemies.hp`.
- `contains` and `index_of` also look for structs, and compare them as `==` does. If the struct has more than one value,
  they become a custom block that goes through the items one by one.
- To look for one field, write it behind the list: `index_of(enemies.name, "Bo")` is the number of the first enemy with
  that name, or -1. The field can be a struct too, as in `contains(enemies.pos, Point(0, 0))`.
- `sum`, `min`, `max` and `join` can also look at one field, as in `sum(enemies.hp)` and `join(enemies.name, ", ")`.
- `sort(enemies.hp)` moves the enemies as a whole, so each one keeps its name. Other functions need all of the list.

### Changing the items of a list

In `for (let enemy in enemies) { }`, `enemy` is a copy, so changing it does nothing for the list. With `ref` instead of
`let`, it is the item itself:

```
struct Enemy { str name; num hp; }
Enemy[] enemies = [Enemy("bat", 10), Enemy("rat", 5)];
num[][] board = [[0, 0, 0], [0, 0, 0]];

fn heal(ref Enemy enemy) { enemy.hp += 1; }

on started {
    for (ref enemy in enemies) {
        enemy.hp *= 2;
        heal(enemy);
    }
    for (let y, ref row in board) {
        for (let x, ref cell in row) { cell = x + y; }
    }
}
```

- `enemy` means `enemies[0]` in the first round, `enemies[1]` in the second, and so on, and can do everything that these
  can. You can also give the whole item another value, as in `enemy = Enemy("cat", 9);`.
- The list has to be one that can change: a variable, a field of one, a parameter, or a row of a list of lists. The type
  can be there too, as in `for (ref num score in scores) { }`.
- If the loop removes items or adds some in front, the name stands for whatever has this number then.

### Lists of lists

The items of a list can be lists, which is good for a map or a board:

```
num[][] board = [[0, 0, 0], [0, 1, 0], [0, 0, 0]];

fn show_row(num[] cells) {
    let text = "";
    for (let cell in cells) { text += str(cell) + " "; }
    say_for(text, 1);
}

on started {
    board[1][2] = 5;
    add(board, [7, 8]);
    for (let row in board) { show_row(row); }
    say(length(board) + length(board[0]));
}
```

- The first number is the row, and the second is the item in it. Rows can have different lengths.
- The functions up to `length` in the table above, and `is_empty`, work with `board` and rows, and with `board[0]` and its
  items. The ones that only find something out, such as `contains`, `join` and `sum`, work on a row. To `sort`, `reverse`
  or change a row in another way, copy it first and put it back.
- `let row = board[0];` is a copy, and so is the row in a loop or one that you give to a function. Write
  `board[0] = row;` to put it back. To let a function change the items, give it all of `board`.
- The items can be anything but lists, so there is no `num[][][]`.
- Scratch only has simple lists, so the editor shows one with the items of all rows, and `board row ends`, which says how
  many items there are up to the end of each row. Getting or changing an item is fast. Adding or removing one in the
  middle takes longer in a board with many rows.

### Lists in structs

A field of a struct can be a list:

```
struct Slot { str name; num count; }
struct Bag { Slot[] slots = []; num gold = 0; }

Bag bag = Bag([Slot("rope", 1)], 5);

fn buy(ref Bag bag, str name, num price) {
    bag.gold -= price;
    bag.slots.add(Slot(name, 1));
}

on started {
    bag.buy("map", 3);
    bag.slots[0].count += 1;
    say(bag.slots[length(bag.slots) - 1].name);
}
```

- Everything that works with a list also works with `bag.slots`, such as `add`, `contains(bag.slots.name, "map")`, and
  giving it to a function that takes a `Slot[]`.
- When you create the struct, write the items there, or the name of a list to copy, as in `Bag(old_slots, 5)`.
- `let old = bag;` copies the lists too, and so does `bag = old;`. For that, the editor shows a custom block that goes
  through the items one by one, such as `copy bag.slots to old.slots`.
- A function can return such a struct, but has to take it
  [with `ref`](#functions-that-change-what-they-are-given). Two of them cannot be compared or turned into text, but their fields can.
- The items of a list can be such structs, as in `Bag[] bags = [];`. Then `bags[0].slots[1].name = "map";` and
  `add(bags[0].slots, Slot("key", 1));` change one bag, and `for (let bag in bags) { }` goes through copies of them. That
  is as deep as it goes: the lists in such an item cannot have lists in them, so there is no `Bag[][]`, and no
  `num[][]` in the items either.
- `contains` and `index_of` cannot look for a whole `Bag`, but for one of its fields without lists, as in `contains(bags.gold, 5)`.
  To search a field of `bags[0].slots`, copy it first, as in `let slots = bags[0].slots;`.
- `sum(bags.gold)` and `is_empty(bags)` work too, but `sort` and the others that move or copy whole items do not.
- For `Bag[]`, the editor shows a list for each value, such as `bags.gold`, and two for each list in it, as for a
  [list of lists](#lists-of-lists).

## Scratch blocks

These functions are built in, so every script can use them. The types in brackets are what they need, and `->` shows what
they return. Functions marked with * only work in sprites. If a script declares a function with the same name and types,
it uses its own.

Where a function takes the name of a sprite, costume, backdrop or sound, a name that does not exist does nothing. `spc`
warns about the ones that are written out in the script. Upper and lower case matter. A number always counts from the
first one, so `switch_costume(2)` is the second costume, and `switch_costume("2")` is the one with the name "2".
Use `str(...)` to pick by name with a number that was calculated, as in `switch_costume(str(digit))`.

### Motion *

| Function | What it does |
|---|---|
| `move_steps(num)` | Move forward |
| `turn_right_by(num)`, `turn_left_by(num)` | Turn by an angle in degrees |
| `set_direction(num)`, `direction() -> num` | Set or get the direction; 90 is right |
| `point_towards(str)`, `point_towards_mouse()`, `point_towards_random()` | Turn to another sprite, the mouse or a random direction |
| `move_to(num, num)`, `move_to(str)` | Go to a position, or to another sprite |
| `move_to_random()`, `move_to_mouse()` | Go to a random place or the mouse |
| `glide_to(num, num, num)`, `glide_to(str, num)` | The same, but take some seconds, which come last |
| `glide_to_random(num)`, `glide_to_mouse(num)` | The same, in some seconds |
| `change_x_by(num)`, `change_y_by(num)` | Move sideways, or up and down |
| `set_xpos(num)`, `set_ypos(num)`, `xpos() -> num`, `ypos() -> num` | Set or get the position |
| `if_on_edge_bounce()` | Turn around at the edge |
| `set_rotation_style(str)` | `"left-right"`, `"don't rotate"` or `"all around"` |

### Looks

| Function | What it does |
|---|---|
| `say(str)`, `say(num)`, `think(str)`, `think(num)` | * Show a bubble. All of these also take a `bool`, enum or [struct](#structs) |
| `say_for(str, num)`, `say_for(num, num)`, `think_for(str, num)`, `think_for(num, num)` | * Show a bubble for some seconds |
| `switch_costume(str)`, `switch_costume(num)`, `switch_to_next_costume()` | * Change the costume by name or number |
| `costume_name() -> str`, `costume_number() -> num` | * Get the costume |
| `switch_backdrop(str)`, `switch_backdrop(num)`, `switch_to_next_backdrop()` | Change the backdrop by name or number |
| `switch_backdrop_and_wait(str)`, `switch_backdrop_and_wait(num)` | The same, and wait until every `on backdrop(...)` that this starts is done |
| `backdrop_name() -> str`, `backdrop_number() -> num` | Get the backdrop |
| `set_size(num)`, `change_size_by(num)`, `size() -> num` | * Set, change or get the size in percent |
| `show_sprite()`, `hide_sprite()` | * Show or hide |
| `go_to_front()`, `go_to_back()`, `go_forward(num)`, `go_backward(num)` | * Change what is on top |
| `set_visual_effect_to(str, num)`, `change_visual_effect_by(str, num)` | `"COLOR"`, `"FISHEYE"`, `"WHIRL"`, `"PIXELATE"`, `"MOSAIC"`, `"BRIGHTNESS"` or `"GHOST"` |
| `clear_visual_effects()` | Remove all of them |

### Pen

A sprite with its pen down draws a line wherever it moves. Drawings and pens stay as they are when the project starts
again, so most scripts that draw begin with `erase_all();` and `pen_up();`.

| Function | What it does |
|---|---|
| `pen_down()`, `pen_up()` | * Start or stop drawing |
| `stamp()` | * Draw a picture of the sprite where it is |
| `erase_all()` | Remove everything that was drawn, by any sprite |
| `set_pen_color(str)` | * Choose a color, written like `"#ff0000"`, or [worked out with `rgb`](#colors) |
| `set_pen_effect_to(str, num)`, `change_pen_effect_by(str, num)` | * `"color"`, `"saturation"`, `"brightness"` or `"transparency"`, from 0 to 100 |
| `set_pen_size(num)`, `change_pen_size_by(num)` | * Set or change how thick the line is |

### Sound

To play `sounds/pop.wav`, write `play_sound("pop")`. A sprite only has the sounds in its own `sounds/` folder, and the
stage the ones in the `sounds/` folder of the project. Sounds can also be played by number, in alphabetical order from 1.
`spc` warns about files that Scratch cannot play.

| Function | What it does |
|---|---|
| `play_sound(str)`, `play_sound(num)` | Start a sound, and go on while it plays |
| `play_sound_and_wait(str)`, `play_sound_and_wait(num)` | Play a sound, and wait until it is over |
| `set_volume(num)`, `change_volume_by(num)`, `volume() -> num` | Set, change or get the volume |
| `set_sound_effect_to(str, num)`, `change_sound_effect_by(str, num)` | `"PITCH"` or `"PAN"` |
| `clear_sound_effects()`, `stop_all_sounds()` | Remove all effects, or stop all sounds |

### Music

A beat is as long as the tempo says: at 60 beats per minute, which is what a project starts with, it takes one second.

| Function | What it does |
|---|---|
| `play_note(num, num)` | Play a note for some beats, as in `play_note(60, 0.5)`. 60 is the C in the middle of a piano, and 61 the next key |
| `play_drum(num, num)` | Play a drum from 1 to 18 for some beats, such as 1 for a snare drum or 2 for a bass drum |
| `rest(num)` | Wait for some beats |
| `set_instrument(num)` | Choose an instrument from 1 to 21 for the notes of this sprite, such as 1 for a piano or 4 for a guitar |
| `set_tempo(num)`, `change_tempo_by(num)`, `tempo() -> num` | Set, change or get the tempo, from 20 to 500 beats per minute |

In the editor, the menus of the blocks show the names of all drums and instruments.

### Speech and translation

These only work with an internet connection. Scratch sends the text to a server.

| Function | What it does |
|---|---|
| `speak(str)`, `speak(num)` | Say something out loud, and wait until it is over. Scratch only reads the first 128 letters |
| `set_voice(str)` | `"ALTO"`, `"TENOR"`, `"SQUEAK"`, `"GIANT"` or `"KITTEN"`, for this sprite |
| `set_speech_language(str)` | Choose the language of all voices, such as `"en"`, `"es"` or `"fr"` |
| `translate(str, str) -> str` | Translate a text, as in `translate("hello", "fr")` |
| `viewer_language() -> str` | Get the name of the language that the user has chosen for Scratch, in that language. `translate` also takes such a name, as in `translate("hello", viewer_language())` |

`spc` lists the languages if one does not exist. The voices know fewer than `translate`.

### Video

| Function | What it does |
|---|---|
| `turn_video(str)` | `"on"`, `"off"` or `"on-flipped"`, which does not show the camera like a mirror |
| `set_video_transparency(num)` | From 0, which hides nothing of the camera's picture, to 100, which hides all of it |
| `video_motion() -> num`, `video_direction() -> num` | How much, and in which direction, things move behind this sprite |
| `video_motion_on_stage() -> num`, `video_direction_on_stage() -> num` | The same for the whole stage |

A project with any of these, or with `on video_motion_above(...)`, turns the camera on as soon as it is opened.

### Control

| Function | What it does |
|---|---|
| `sleep(num)` | Wait for some seconds |
| `wait_until(bool)` | Wait until a condition is true, as in `wait_until(touching("cat"))` |
| `create_clone_of(str)` | Make a copy of a sprite, which runs its `on cloned` |
| `create_clone()` | * Make a copy of this sprite. It can also give the copy values, as in `create_clone(5)` |
| `delete_clone()` | * Remove this copy and stop its scripts. Does nothing in the sprite itself |
| `stop_all()` | Stop every script in the project |
| `stop_other_scripts()` | Stop the other scripts of this sprite |

Values in `create_clone(...)` are for the new clone. `on cloned` gives each one a type and a name, like a function does:

```
on started {
    for (let i = 0; i < 5; i++) { create_clone(i, "bat"); }
}
on cloned(num place, str name) {
    move_to(place * 40, 0);
    say(name);
}
```

- They can be a `num`, `str`, `bool`, enum or struct without lists. A sprite with several `on cloned` blocks can leave them
  out in some, but the others all have to take the same types.
- Only the script of the sprite itself can give values. If its `on cloned` takes some, `create_clone_of("bat")` in other
  scripts is an error, because the clone would have none. Send the sprite a message instead, and let it create the clone.
- In the editor, the values are variables of the sprite.

### Messages

| Function | What it does |
|---|---|
| `send(str)` | Run every `on received(...)` with this message |
| `send_and_wait(str)` | The same, and wait until they are done |

The name can be worked out, as in `send("level " + str(level));`. If no `on received(...)` has that name, nothing happens.
Upper and lower case do not matter.

Values can follow the name. The `on received` block gives each one a type and a name, like a function does:

```
let hp = 100;

on clicked { send("hit", 5, "bat"); }
on received("hit", num damage, str by) {
    hp -= damage;
    say(by + " did " + str(damage));
}
```

- The types have to be the same everywhere, or `spc` reports an error. An `on received("hit")` without any values is fine.
- Values can be a `num`, `str`, `bool` or a struct without lists. Each block gets its own copy, which it can change.
- The name of a message with values has to be [known in advance](#constants-and-enums) in `send`.
- As in Scratch, a message that is sent again starts its `on received` blocks over. If a script sends the same one twice
  without waiting, they only get the values of the second. `send_and_wait` avoids that.
- In the editor, the values are variables of the stage, such as `message hit 1`.

### Variables on the stage

`show(score);` puts a small display on the stage, which always has the newest value. `hide(score);` takes it away again:

```
let score = 0;

on started { show(score); }
on clicked { score++; }
```

| Code | What it does |
|---|---|
| `show(score);` | Show a variable or list on the stage |
| `show(score, x: -230, y: 170);` | Choose where the top left corner of the display is, with the same numbers as for sprites |
| `show(score, large: true);` | Show only the value, in a larger size |
| `show(speed, min: 1, max: 10);` | Add a slider, which people can move to change a `num` |
| `show(names, width: 120, height: 200);` | Choose the size of a list |
| `hide(score);` | Hide it |

- Settings can be combined, as in `show(speed, x: -230, y: 170, min: 1, max: 10);`. They have to be
  [known in advance](#constants-and-enums), because Scratch only shows and hides a display, and cannot change it. That is
  also why every `show` of the same variable has to have the same settings, or none.
- A slider only stops at whole numbers. If `min` or `max` is written with a `.`, as in `min: 0.0, max: 1`, it also stops
  between them.
- A slider that someone has moved goes back to the first value when the project starts again, like every variable. To
  avoid that, [keep the variable](#variables-that-outlast-the-green-flag).
- The variable has to be outside every `{ }`. A sprite can also show one of the stage's. One of its own comes with the
  name of the sprite, as in `cat: hp`, and does not show the values of clones.
- A struct gets a display for each value in it. To show only one, write `show(player.hp)`. A list of structs gets one for
  each field, and `show(enemies.name)` shows only the names. One item of a list cannot be shown.
- Displays stay as they are when the project starts again, so a script that shows something later should begin with
  `hide(...)`.
- Everything is hidden at first. Scratch chooses a place for each display that has none. You can drag them in the editor,
  but the next `spc` starts over.
- If a script has its own function called `show` or `hide`, it uses that one.

### Sensing

| Function | What it does |
|---|---|
| `touching(str) -> bool`, `touching_mouse() -> bool`, `touching_edge() -> bool` | * Whether this sprite touches something |
| `touching_color(str) -> bool` | * Whether it touches a color, written like `"#ff0000"` |
| `color_touching_color(str, str) -> bool` | * Whether the first color, in this sprite, touches the second |
| `distance_to(str) -> num`, `distance_to_mouse() -> num` | * How far away something is |
| `key_pressed(str) -> bool` | `"space"`, `"enter"`, `"up arrow"` and the other arrows, `"a"` to `"z"`, `"0"` to `"9"`, or `"any"` |
| `mouse_down() -> bool`, `mouse_x() -> num`, `mouse_y() -> num` | Get the state of the mouse |
| `ask_wait(str)`, `answer() -> str` | Ask a question, and get the last answer |
| `ask_number(str) -> num` | Ask until the answer is a number |
| `x_of(str) -> num`, `y_of(str) -> num`, `direction_of(str) -> num`, `size_of(str) -> num`, `volume_of(str) -> num` | Get something from another sprite |
| `costume_number_of(str) -> num`, `costume_name_of(str) -> str` | Get the costume of another sprite |
| `set_draggable()`, `set_not_draggable()`, `set_drag_mode(str)` | * Whether the mouse can drag it; `"draggable"` or `"not draggable"` |
| `timer_time() -> num`, `reset_timer()` | Get or restart the timer, in seconds |
| `get_year() -> num`, `get_month() -> num`, `get_day() -> num`, `get_dayofweek() -> num` | Get the date; Sunday is 1 |
| `get_hour() -> num`, `get_minute() -> num`, `get_second() -> num` | Get the time |
| `get_time_property(str) -> num` | `"YEAR"`, `"MONTH"`, `"DATE"`, `"DAYOFWEEK"`, `"HOUR"`, `"MINUTE"` or `"SECOND"` |
| `time() -> num` | Days since the start of 2000 |
| `loudness() -> num`, `get_username() -> str` | Get how loud the microphone is, or the name of the user |

### Numbers and text

| Function | What it does |
|---|---|
| `random(num, num) -> num` | A random whole number, as in `random(1, 6)`. If one of them is written with a `.`, as in `random(0.0, 1.0)`, it has decimals |
| `random_decimal(num, num) -> num` | A random number with decimals, also between variables |
| `min(num, num) -> num`, `max(num, num) -> num` | The smaller or larger one |
| `min(num[]) -> num`, `max(num[]) -> num`, `sum(num[]) -> num` | The smallest or largest number in a [list](#lists), or all of them added up |
| `pi() -> num` | 3.14159... |
| `round(num) -> num`, `floor(num) -> num`, `ceil(num) -> num`, `abs(num) -> num` | Round to the nearest, down or up, or remove the sign |
| `round(num, num) -> num` | Round to a number of places after the point, so `round(3.14159, 2)` is 3.14. With `-2`, it rounds to hundreds |
| `clamp(num, num, num) -> num` | The first number, but not less than the second or more than the third, as in `clamp(x, 0, 100)` |
| `sign(num) -> num` | 1 for a number above 0, -1 for one below, or 0 |
| `pow(num, num) -> num`, `sqrt(num) -> num` | Powers and square roots |
| `sin(num) -> num`, `cos(num) -> num`, `tan(num) -> num`, `asin(num) -> num`, `acos(num) -> num`, `atan(num) -> num` | In degrees |
| `atan2(num, num) -> num` | The angle of a point, from its `y` and `x`, in degrees from -180 to 180. Directions in Scratch start at the top, so to face something that is `dx` to the right and `dy` up, write `set_direction(atan2(dx, dy))` |
| `ln(num) -> num`, `log(num) -> num`, `epow(num) -> num`, `tenpow(num) -> num` | Logarithms, and powers of e and 10 |
| `apply_mathop(str, num) -> num` | The Scratch block behind most of these, such as `apply_mathop("sqrt", 9)` |
| `length(str) -> num`, `letter_of(num, str) -> str`, `contains(str, str) -> bool` | Work with text. The first letter is number 0, so `letter_of(0, word)` is the same as `word[0]`, and `contains` is exact, as with `==` |
| `equals_ignoring_case(str, str) -> bool`, `contains_ignoring_case(str, str) -> bool` | Like `==` and `contains`, but `"A"` and `"a"` count as the same |
| `to_lowercase(str) -> str`, `to_uppercase(str) -> str` | Change all letters, as in `to_uppercase("Hi 5!")`, which is `"HI 5!"` |
| `substring(str, num, num) -> str` | The letters from one number up to another, but without that one, as `slice` does for lists. So `substring("hello", 1, 4)` is `"ell"` |
| `position_of(str, str) -> num` | The number of the letter where the second text starts in the first, or -1 if it is not there. For the first letter, that is 0 |
| `starts_with(str, str) -> bool`, `ends_with(str, str) -> bool` | Whether the second text is at the start or end of the first |
| `repeat_text(str, num) -> str` | A text several times, so `repeat_text("ab", 3)` is `"ababab"` |
| `replace(str, str, str) -> str` | Replace a text wherever it is, as in `replace("a-b-c", "-", " ")`, which is `"a b c"` |
| `trim(str) -> str` | Remove spaces and line breaks from the start and end |
| `split(str, str) -> str[]` | Cut a text into a list, as in `split("Ann,Bo", ",")`. With `""`, every letter is an item |
| `comes_before(str, str) -> bool` | Whether the first text is earlier in alphabetical order. `"A"` and `"a"` count as the same, and letters such as `"é"` come after `"z"` |
| `code_of(str) -> num`, `letter_from_code(num) -> str` | The character code of the first letter, and back, so `code_of("A")` is 65 and `letter_from_code(65)` is `"A"` |

`position_of`, `starts_with`, `ends_with`, `replace` and `split` are exact, as with `==`.

The character codes are the ones from 32 to 126: the letters from A to Z, digits, space and the usual punctuation. For any
other letter, such as `"é"`, `code_of` gives 0, and `letter_from_code` gives an empty text for any other number.

### Colors

| Function | What it does |
|---|---|
| `rgb(num, num, num) -> str` | A color made of red, green and blue, from 0 to 255 each, so `rgb(255, 128, 0)` is `"#ff8000"` |

It works wherever a function takes a color, as in `set_pen_color(rgb(heat, 0, 255 - heat))` or `touching_color(rgb(r, g, b))`.
Numbers outside 0 to 255 count as the closest one.

### Other blocks

A `[stdcall]` function can stand for any other Scratch block that is a single statement or value, including those of
extensions:

```
fn show_on_microbit(str text) [stdcall] {
    __scratch_stdcall_hook_void("microbit_displayText", "TEXT", text);
}
on started { show_on_microbit("Hello!"); }
```

Use `__scratch_stdcall_hook_return` for a block that has a value. After the name of the block come the name and value of
each input. The compiler checks these names, except for the extensions of devices: micro:bit, LEGO and Go Direct Force &
Acceleration. `src/library.spc` has examples, also of menus.

`on __scratch_hat_hook(...)` does the same for a block that starts a script. The options of a menu come before the name of
its block and of the input:

```
let presses = 0;

on __scratch_hat_hook(
    "microbit_whenButtonPressed",
    "FIELD_BEGIN", "A", "B", "any", "FIELD_END", "inputs", "microbit_menu_buttons", "BTN", "A"
) {
    presses++;
}
```

## Finding mistakes

Scratch never stops because of a mistake. If something goes wrong, these help to find out where:

```
let hp = 10;
num[] hits = [];

fn hit(num damage) {
    assert(damage > 0, "the damage is ${damage}");
    hp -= damage;
    add(hits, damage);
    print("hp:", hp, "hits:", hits);
}

on clicked { hit(3); }
```

| Code | What it does |
|---|---|
| `print(hp);` | Show a value of any type in a list on the stage. Several values, as in `print("hp:", hp);`, get spaces between them |
| `assert(hp >= 0);` | Stop the project if this is not true, and show the line, as in `script.spc:12: assert(hp >= 0) failed` |
| `assert(hp >= 0, "hp is ${hp}");` | The same with your own text, which is only worked out if it is needed |

- The list is called `debug output`. The newest line is at the top, and the green flag clears it. You can move it in the
  editor if it is in the way. A project only has it if something in there can add to it.
- A line that is too long for the list ends in `…`. Click it in the editor to read the rest with the arrow keys, or
  right-click the list and choose "export" to save all lines as a text file.
- `print` and `assert` stay in the project until you remove them from the script.
- If a script has its own function called `print` or `assert`, it uses that one.

`spc build --debug` makes a project that also looks for mistakes that Scratch ignores. It stops at the first one and shows
the line, as in `cat/script.spc:7: there is no item 5 in scores; its length is 2`. These are:

- getting, changing or removing an item or row of a list that does not exist, and inserting one behind the end
- `pop` and `random_item` with an empty list
- dividing by 0 with `/` or `%`, unless the 0 is written out, as in `1 / 0`

The line is the one where the statement starts. This makes the project slower, and adds custom blocks such as
`check item`, so use `spc` without `--debug` for the project that you share.

## Development

```
cargo test                                            # everything except the next one
cd tests/vm && npm install --ignore-scripts && npm test    # run compiled projects in Scratch's own VM
```
