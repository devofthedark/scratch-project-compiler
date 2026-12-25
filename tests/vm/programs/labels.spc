// expect: found = 1 2, visited = 3, went = 02, deep = 1, mixed = ab1-, counted = 2, letters = xy, again = 4, last = 6, both = 0 0-1 1-, from_fn = 12
let found = "";
let visited = 0;
let went = "";
let deep = 0;
let mixed = "";
let counted = 0;
let letters = "";
let again = 0;
let last = 0;
let both = "";
let from_fn = 0;
let grid = [[1, 2], [3, 4, 5], [6]];

fn search(num wanted) -> num {
    let result = -1;
    rows: for (let y, row in grid) {
        for (let x, cell in row) {
            if (cell == wanted) { result = y * 10 + x; break rows; }
        }
    }
    return result;
}

fn endless() -> num {
    outer: forever {
        forever {
            forever { deep++; if (deep > 0) { continue outer; } }
        }
        return 0;
    }
}

on started {
    outer: for (let y in 0..3) {
        for (let x in 0..3) {
            if (y == 1 && x == 2) { found = str(y) + " " + str(x); break outer; }
        }
        visited += 3;
    }
    outer: for (let i in 0..3) {
        repeat (5) { if (i == 1) { continue outer; } break; }
        went += str(i);
    }
    a: while (true) {
        b: while (true) {
            repeat (3) { mixed += "a"; break b; }
            mixed += "never";
        }
        mixed += "b";
        do { repeat (2) { mixed += "1-"; break a; } } while (true);
    }
    deep = 0;
    one: repeat (2) { two: repeat (3) { repeat (3) { deep++; break one; } } deep += 100; }
    many: repeat (4) { counted++; forever { forever { if (counted == 2) { break many; } continue many; } } }
    words: for (let word in ["xz", "yz"]) {
        for (let letter in word) { if (letter == "z") { continue words; } letters += letter; }
    }
    same: do { again++; for (let i = 0; i < 5; i++) { if (i == 1) { continue same; } } } while (again < 4);
    step: for (let i = 0; i < 6; i += 2) { while (true) { last = i + 2; continue step; } }
    mix: for (let i in 0..5) {
        for (let j in 0..5) {
            if (i == 2) { break mix; }
            if (j > i) { continue mix; }
            if (i == j) { both += str(i) + " " + str(j) + "-"; }
        }
    }
    from_fn = search(5);
}
