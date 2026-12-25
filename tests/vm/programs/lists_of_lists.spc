// expect: a = 5, b = 3, c = 2, d = 9, total = 45, text = 1 2 3 /4 50 6 /7 8 9 /, e = 0, f = 4, g = 10, rows = 4, h = 6, k = 8, m = 77, n = 21, o = 2, p = 33, q = 3, r = 5, s = 12, t = 1 9 2 3 /10 11 /4 5 /, u = 7, v = 60, x = 0, y = 12, z = 3, row = 4|5|6, aa = 5, bb = 7, cc = 3, dd = a-b/c-/, ee = 1 2 /3 4 /, ff = 100 1 /, gg = 2 1, hh = 4
struct Point { num x; num y; }
struct Level { num[][] cells; str name; }
num[][] grid = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
num[][] empty = [];
let a = 0; let b = 0; let c = 0; let d = 0; let total = 0; let text = ""; let e = 0; let f = 0; let g = 0; let rows = 0;
let h = 0; let k = 0; let m = 0; let n = 0; let o = 0; let p = 0; let q = 0; let r = 0; let s = 0; let t = ""; let u = 0;
let v = 0; let x = 0; let y = 0; let z = 0; num[] row = []; let aa = 0; let bb = 0; let cc = 0; let dd = ""; let ee = "";
let ff = ""; let gg = ""; let hh = 0;
fn shown(num[][] g) -> str {
    let out = "";
    for (let row in g) { for (let cell in row) { out += str(cell) + " "; } out += "/"; }
    return out;
}
fn identity(num size) -> num[][] {
    num[][] made = [];
    for (let y = 0; y < size; y++) {
        num[] line = [];
        for (let x = 0; x < size; x++) { if (x == y) { add(line, 1); } else { add(line, 0); } }
        add(made, line);
    }
    return made;
}
fn sum(num[] l) -> num { let t = 0; for (let v in l) { t += v; } return t; }
fn set(num[][] g, num r, num c, num v) { g[r][c] = v; }
fn twice(ref num v) { v *= 2; }
on started {
    a = grid[1][1];
    b = length(grid);
    c = length(grid[1]) - 1;
    d = grid[length(grid) - 1][length(grid[2]) - 1];
    for (let line in grid) { total += sum(line); }
    grid[1][1] *= 10;
    text = shown(grid);
    grid[1][1] = 5;
    e = length(empty);
    row = grid[1];
    f = row[0];
    add(grid, [10, 11]);
    g = grid[3][0];
    rows = length(grid);
    remove(grid, 0);
    h = grid[0][2];
    k = grid[1][1];
    set(grid, 0, 0, 77);
    m = grid[0][0];
    n = sum(grid[2]);
    o = length(grid[2]);
    let id = identity(3);
    p = sum(id[0]) * 3 + length(id) * 10;
    q = length(identity(3)[1]);
    r = identity(2)[1][1] + 4;
    num[][] built = [[1, 2, 3]];
    add(built, []);
    add(built[1], 10);
    add(built[1], 11);
    insert(built[0], 1, 9);
    add(built, [4, 5, 6]);
    remove(built[2], 2);
    s = length(built[0]) * 3;
    t = shown(built);
    clear(built[0]);
    u = length(built[0]) + 7;
    v = sum([10, 20, 30]);
    clear(built);
    x = length(built);
    insert(built, 0, [12]);
    y = built[0][0];
    built[0] = [1, 2, 3];
    z = length(built[0]);
    Point[][] points = [[Point(1, 2)], [Point(3, 4), Point(5, 6)]];
    points[1][1].x -= 0;
    aa = points[1][1].x;
    let one = points[1][0];
    bb = one.x + one.y;
    points[0][0] = Point(3, 3);
    cc = points[0][0].y;
    str[][] words = [["a", "b"], ["c"]];
    for (let line in words) { for (let word in line) { dd += word; if (word != "b") { dd += "-"; } } dd += "/"; }
    Level level = Level([[1, 2], [3, 4]], "first");
    ee = shown(level.cells);
    let mixed = [[1], sum_row(1)];
    mixed[0] = mixed[1];
    twice(mixed[0][0]);
    remove(mixed, 1);
    ff = shown([[100, 1]]);
    gg = str(mixed[0][0]) + " " + str(length(mixed));
    let other = level.cells;
    other[0][0] = 9;
    level.cells[1][1] = level.cells[1][1] + level.cells[0][0] - 1;
    hh = level.cells[1][1];
}
fn sum_row(num n) -> num[] { return [n, n]; }
