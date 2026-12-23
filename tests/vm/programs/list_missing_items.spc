// What the README says about items that do not exist, and lists in loops.
// expect: sum = 5, zero = false, text = [], yes = no, same = false, scores = 1|2, rounds = 1|1|1, i = 3
let scores = [1, 2];
num[] rounds = [];
on started {
    let sum = scores[9] + 5;
    let zero = scores[2] == 0;
    let names = ["Ann"];
    let text = join("[", names[1], "]");
    let flags = [true];
    let yes = "no";
    if (flags[1]) { yes = "yes"; }
    let same = flags[1] == false;
    scores[2] = 7;
    remove(scores, 2);
    insert(scores, 3, 7);
    let i = 0;
    while (i < 3) {
        num[] fresh = [];
        add(fresh, i);
        add(rounds, length(fresh));
        i = i + 1;
    }
}
