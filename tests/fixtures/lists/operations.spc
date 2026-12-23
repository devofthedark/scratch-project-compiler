// Scratch counts from 1, so every index is one more there.
let scores = [30, -1.5];
str[] names = [];
let flags = [true, false];
on started {
    let i = 2;
    add(scores, 5);
    insert(scores, 0, i);
    scores[1] = scores[i] + 1;
    scores[i - 1] = scores[length(scores) - 1];
    remove(scores, i * 2);
    clear(names);
    if (flags[i]) { i = index_of(scores, 5); }
    let found = contains(scores, i) && !contains(flags, true) && contains(names, "dog");
    let local = [i, i + 1];
}
on clicked { let local = ["a"]; add(local, names[0]); }
