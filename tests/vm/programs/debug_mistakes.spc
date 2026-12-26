// options: --debug
// actions: flag, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage, wait, click Stage
// expect: step = 24, after = 0, scores = 4|5, cat.own = 7
// prints: script.spc:51: there is no item 2 in scores; its length is 2
// prints: script.spc:52: there is no item -1 in scores; its length is 2
// prints: script.spc:53: there is no item 2 in scores; its length is 2
// prints: script.spc:54: there is no item 2 in scores; its length is 2
// prints: script.spc:55: nothing can be inserted at 3 in scores; its length is 2
// prints: script.spc:56: there is no item 1 in pets.age; its length is 1
// prints: script.spc:57: there is no item 1 in pets; its length is 1
// prints: script.spc:41: there is no item 2 in scores; its length is 2
// prints: script.spc:43: there is no item 4 in pets.age; its length is 1
// prints: script.spc:60: there is no row 2 in rows; its length is 2
// prints: script.spc:61: there is no item 1 in rows[1]; its length is 1
// prints: script.spc:62: there is no item 2 in rows[0]; its length is 2
// prints: script.spc:63: there is no row 2 in rows; its length is 2
// prints: script.spc:64: there is no row -1 in rows; its length is 2
// prints: script.spc:65: there is no row 7 in rows; its length is 2
// prints: script.spc:66: nothing can be inserted at 2 in rows[1]; its length is 1
// prints: script.spc:67: this divides by 0
// prints: script.spc:68: this divides by 0
// prints: script.spc:69: this divides by 0
// prints: script.spc:70: pop needs an item, but names is empty
// prints: script.spc:71: there is no item 5 in scores; its length is 2
// prints: script.spc:72: there is no item 2 in scores; its length is 2
// prints: script.spc:45: there is no item 9 in scores; its length is 2
// prints: cat/script.spc:8: there is no item 3 in own; its length is 1
//
// Each click makes another mistake, which stops the project before it gets to `after`.
let step = 0;
let after = 0;
struct Pet { str name; num age; }
num[] scores = [4, 5];
Pet[] pets = [Pet("Al", 1)];
num[][] rows = [[1, 2], [3]];
str[] names = [];
let zero = 0;

fn next(num n) -> num { return n + 1; }
fn third(num[] list) -> num {
    return list[2];
}
fn older(ref num age) { age++; }
fn take(str text) { }
fn of_stage(num at) -> num { return scores[at]; }

on clicked {
    step++;
    let n = 0;
    switch (step) {
        case 1 { n = scores[2]; }
        case 2 { scores[zero - 1] = 5; }
        case 3 { scores[next(1)] += 5; }
        case 4 { remove(scores, 2); }
        case 5 { insert(scores, 3, 1); }
        case 6 { n = pets[1].age; }
        case 7 { pets[1] = Pet("Bo", 2); }
        case 8 { n = third(scores); }
        case 9 { older(pets[4].age); }
        case 10 { n = rows[2][0]; }
        case 11 { n = rows[1][1]; }
        case 12 { rows[0][2] = 5; }
        case 13 { add(rows[2], 5); }
        case 14 { n = length(rows[zero - 1]); }
        case 15 { n = third(rows[7]); }
        case 16 { insert(rows[1], 2, 5); }
        case 17 { n = 1 / zero; }
        case 18 { n = 5 % zero; }
        case 19 { scores[0] /= zero; }
        case 20 { take(pop(names)); }
        case 21 { if (scores[0] == 4 && scores[5] == 0) { n = 1; } }
        case 22 { while (scores[n] > 0) { let m = n; n = m + 1; } }
        case 23 { n = scores[0]; send("cat"); sleep(0.1); }
        case 24 { n = scores[1]; send("cat again"); sleep(0.1); }
    }
    after++;
}

//// sprite cat
let own = [7];
on received("cat") {
    let n = of_stage(1);
    own[0] = of_stage(9);
}
on received("cat again") {
    let n = own[3]; // Of the sprite
}
