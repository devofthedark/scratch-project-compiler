// actions: flag, wait, flag
// expect: total = 15, last = 9, size = 3, at = 1, none = -1, text = a-c-d, out = , flag = 1, runs = 3, cat.seen = 30, cat.sum = 60, shared_size = 4, shared = 10|20|30|40, numbers = 4|2|9
let shared = [10, 20, 30];
let shared_size = 0;
let numbers = [1, 2];
fn sum() -> num {
    let result = 0;
    let i = 0;
    while (i < length(numbers)) { result = result + numbers[i]; i = i + 1; }
    return result;
}
on started {
    add(numbers, 9);
    insert(numbers, 0, 4);
    numbers[1] = numbers[0] - 2;
    remove(numbers, 2);
    // Outside the list, so nothing happens.
    remove(numbers, 7);
    numbers[7] = 1;
    let total = sum();
    let last = numbers[length(numbers) - 1];
    let size = length(numbers);
    let at = index_of(numbers, 2);
    let none = index_of(numbers, 77);
    let letters = ["a", "b", "c"];
    letters[1] = letters[2];
    letters[2] = "d";
    let text = join(letters[0], "-", letters[1], "-", letters[2]);
    let out = letters[3];
    bool[] flags = [];
    add(flags, total > 100);
    add(flags, contains(numbers, 9) && !contains(numbers, 1));
    let flag = 0;
    if (flags[1] && !flags[0]) { flag = 1; }
    // A list in a block starts from its first items every time.
    let runs = 0;
    let round = 0;
    while (round < 3) { let own = [0]; add(own, 1); runs = runs + length(own) - 1; round = round + 1; }
}
on received("done") { shared_size = length(shared); }
//// sprite cat
on started {
    let seen = shared[2];
    let sum = shared[0] + shared[1] + shared[2];
    add(shared, 40);
    send("done");
}
