let word = "ab";
num[] list = [1, 2];

on started {
    // Runs a known number of times.
    for (let i in 0..0x0a) { turn_right_by(15); }
    for (let i in 1..4) { say(i); }
    // The end is worked out once.
    for (let i in 0..length(list)) { add(list, i); }
    for (let i, letter in word) { say_for(letter, i); }
    for (let i, item in list) { say_for(item, i); }
}
