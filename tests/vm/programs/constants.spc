// Calculations with written-out values give the same results as if Scratch did them.
// expect: day = 86400, sums = 0.30000000000000004|1|-1|1.5|0, rounded = 3|-2|-3|4|3|0.5, infinite = Infinity, nothing = 0, text = 0.1x3, chosen = else|then|after, rounds = 6, same = true, never = 0
fn seconds(num days) -> num { return days * 60 * 60 * 24; }
let never = 0;
num[] sums = [];
num[] rounded = [];
str[] chosen = [];
on started {
    let day = seconds(1);
    add(sums, 0.1 + 0.2); add(sums, -9 % 5); add(sums, 9 % -5); add(sums, 5.5 % 2); add(sums, 5 - 5);
    add(rounded, round(2.5)); add(rounded, round(-2.5)); add(rounded, floor(-2.5)); add(rounded, sqrt(16));
    add(rounded, abs(2 - 5)); add(rounded, 1 / 2);
    let infinite = 1 / 0;
    let nothing = 0 / 0 + 0;
    let text = str(1 / 10) + "x" + str(1 + 2);
    if (1 > 2) { add(chosen, "then"); } else { add(chosen, "else"); }
    if (2 > 1) { add(chosen, "then"); } else { add(chosen, "else"); }
    while (1 > 2) { never++; }
    let rounds = 0;
    for (let i = 0; i < 2 * 3; i++) { rounds++; }
    let same = (3 > 2) == (1 + 1 == 2) && !(1 > 2);
    if (true) { add(chosen, "after"); return; }
    never++;
}
