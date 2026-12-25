// Sorting, also of lists that functions get, and of ones that are long enough for several gaps.
// expect: scores = -3|0|2.5|5|10|10, names = 10|9|Apple|fig|pear, empty = , one = 4, is_sorted = true, count = 100, sum = 4950, row = 1|2|3
num[] scores = [5, -3, 10, 2.5, 10, 0];
str[] names = ["pear", "Apple", "fig", "10", "9"];
num[] empty = [];
num[] one = [4];
num[] many = [];
num[] row = [];
num[][] board = [[3, 1, 2]];
let is_sorted = true;
let count = 0;
let sum = 0;

fn arrange(num[] list) {
    list.sort();
}

on started {
    arrange(scores);
    sort(names);
    sort(empty);
    sort(one);
    for (let i = 0; i < 100; i++) { add(many, i * 37 % 100); }
    sort(many);
    for (let i = 1; i < length(many); i++) {
        if (many[i - 1] > many[i]) { is_sorted = false; }
    }
    for (let number in many) { sum += number; }
    count = length(many);
    row = board[0];
    sort(row);
}
