// options: --debug
// expect: total = 30, calls = 3, scores = 4|5|6|9, rounds = 4, inverse = 0.25, debug output =
// Checks find nothing here, and do not change what the project does.
struct Pet { str name; num age; }
num[] scores = [4, 5];
Pet[] pets = [Pet("Al", 1), Pet("Bo", 2)];
num[][] rows = [[1, 2], [3], []];
let total = 0;
let calls = 0;
let rounds = 0;
let inverse = 0;

fn count() -> num { calls++; return calls; }
fn has(num[] list, num at, num value) -> bool { return at < length(list) && list[at] == value; }

on started {
    insert(scores, 2, 6);
    insert(scores, length(scores), 9);
    // The position is only worked out once, and before the list changes.
    total += scores[count()];
    scores[count() - 1] += 1;
    scores[1] = scores[count() - 2] - 1;
    if (scores[1.5] == 5 && !has(scores, 4, 0)) { total += 1; }
    let i = 0;
    while (i < length(scores) && scores[i] > 0) { i++; rounds++; }
    for (let row = length(rows) - 1; row >= 0; row--) {
        for (let n in rows[row]) { total += n; }
        add(rows[row], 1);
    }
    total += rows[2][0] + length(rows[1]) + rows[0][length(rows[0]) - 1];
    for (ref pet in pets) { pet.age++; }
    total += pets[0].age * pets[1].age;
    remove(pets, 1);
    let last = pets[length(pets) - 1];
    total += last.age;
    wait_until(scores[0] == 4);
    inverse = 1 / scores[0];
    let endless = 1 / 0;
    if (endless > 1000) { total += rows[1][1]; }
    total += random_item([5]);
    print("");
}
