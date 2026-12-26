// expect: a = 3, b = 2 4, c = 5 1 a-b, d = 9, e = 3, f = 1 2 3, g = 2, h = x y, i = 10, j = 12, k = 30, l = 7, m = 4 1, n = 3
const LEVELS = ["cave", "castle", "moon"];
const COUNT = length(LEVELS);
const PARTS = split("x,y", ",");
const EVEN = [2, floor(4.5)];
const ROWS = [[1, max(EVEN)], slice(EVEN, 1)];
struct Pet { num hp = max(COUNT, 5); num[] marks = [min(1, 2)]; str name = join(split("ab", ""), "-"); }
enum Mode { slow, fast }
const FAST = Mode[length(Mode) - 1];

num a = length(LEVELS);
str b = join(EVEN, " ");
str c;
num d = pow(COUNT, 2);
num e = COUNT;
let copy = slice([1, 2, 3, 4], 0, COUNT);
str f;
num g = length(ROWS);
str h = join(PARTS, " ");
num i;
num j = sum(ROWS[0]) + COUNT + 4;
num k;
num l;
str m;
num n;
Pet pet = Pet();

fn times(num x, num factor = max(EVEN) + 6) -> num { return x * factor; }

on started {
    c = str(pet.hp) + " " + str(pet.marks[0]) + " " + pet.name;
    f = join(copy, " ");
    i = times(1);
    const HERE = length([1, 2, 3]);
    k = times(HERE);
    const PICK = switch (FAST) { case Mode.slow { 1 } case Mode.fast { abs(-7) } };
    l = PICK;
    let row = ROWS[1];
    m = str(ROWS[0][1]) + " " + str(length(row));
    for (let x in 0..COUNT) { n++; }
}
