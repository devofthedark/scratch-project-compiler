// expect: r = 4/8/./32/one6/3-40/20/241-4-3true13b
const num[] SPEEDS = [1, 2 * 2, 3];
const LEVELS = [["#.#", "..."], ["###"]];
struct Level { str name; num[] waves; }
const FIRST = Level("one", [5, 6]);
struct P { num x; num y; }
const P[] SPOTS = [P(1, 2), P(3, 4)];
const num[] NONE = [];
let r = "";
fn total(num[] list) -> num { let s = 0; for (let n in list) { s += n; } return s; }
fn look(num i) -> num { const T = [10, 20, 30]; return T[i]; }
fn factorial(num n) -> num {
    const num[] BASE = [1];
    if (n < 1) { return BASE[0]; }
    return n * factorial(n - 1);
}
on started {
    let row = LEVELS[0];
    add(row, "!");
    let mine = SPEEDS;
    sort(mine);
    mine[0] = 9;
    r = str(SPEEDS[1]) + "/" + str(total(SPEEDS)) + "/" + LEVELS[0][0][1] + "/" + str(length(row));
    r += str(length(LEVELS[0])) + "/" + FIRST.name + str(FIRST.waves[1]) + "/" + str(SPOTS[1].x) + "-";
    r += str(SPOTS[1].y) + str(length(NONE)) + "/" + str(look(1)) + "/" + str(factorial(4));
    r += join(SPEEDS, "-") + str(contains(SPEEDS, 4));
    for (let s in SPOTS) { r += str(s.x); }
    const LOCAL = ["a", "b"];
    r += LOCAL[1];
}
