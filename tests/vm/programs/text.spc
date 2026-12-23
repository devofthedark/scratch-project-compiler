// expect: cat.greeting = Hello Sam!, cat.count = 5, cat.last = t, cat.has = true, cat.sum = 12, cat.long = ababab, cat.score = Score: 7
//// sprite cat
fn greet(str who) -> str { return join("Hello ", who, "!"); }
fn repeat(str text, num times) -> str {
    if (times == 0) { return ""; }
    return join(text, repeat(text, times - 1));
}
on started {
    let greeting = greet("Sam");
    let word = "Robot";
    let count = length(word);
    let last = letter_of(count, word);
    let has = contains(word, "BOT");
    let sum = num("5") + num("7");
    let long = repeat("ab", 3);
    let points = 7;
    let score = join("Score: ", points);
    say(score);
    say(points);
}
