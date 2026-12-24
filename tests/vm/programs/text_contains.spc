// `contains` looks for exactly the same letters, also if only a part of them match at first.
// expect: basic = no yes yes no, places = yes yes yes no, ends = yes no yes no yes, partly = yes no yes, numbers = no yes no, letters = no yes no yes, greek = yes yes no, known = no yes, calls = 1, rounds = 4, waited = Go!, nested = yes, cat.seen = no yes
str basic = ""; str places = ""; str ends = ""; str partly = ""; str numbers = ""; str letters = ""; str greek = "";
str known = ""; str waited = "go"; str nested = ""; str shared = "Big Dog";
num calls = 0; num rounds = 0;
str[] words = ["Robot", "bot"];

fn yes(bool b) -> str { if (b) { return "yes"; } return "no"; }
fn read(str s) -> str { calls++; let copy = s; return copy; }
fn has_bot(str text) -> bool { return contains(text, "bot"); }
on started {
    let word = "Robot";
    basic = yes(contains(word, "BOT")) + " " + yes(contains(word, "bot")) + " " + yes(has_bot(word)) + " " + yes(contains(word, "Bot"));
    places = yes(contains(word, "Ro")) + " " + yes(contains(word, "obo")) + " " + yes(contains(word, "Robot")) + " " + yes(contains(word, "Robots"));
    let empty = "";
    ends = yes(contains(word, empty)) + " " + yes(contains(empty, word)) + " " + yes(contains(empty, empty)) + " " + yes(contains(word, " ")) + " " + yes(contains("a b", " "));
    let repeated = "aaAab";
    partly = yes(contains(repeated, "aAab")) + " " + yes(contains(repeated, "aaab")) + " " + yes(contains(repeated, "ab"));
    // Each letter is a text, not a number.
    let digits = "1.0e3";
    numbers = yes(contains(digits, "1000")) + " " + yes(contains(digits, ".0")) + " " + yes(contains(digits, "0E3"));
    let names = "Zoë, ÉLAN";
    letters = yes(contains(names, "zoë")) + " " + yes(contains(names, "ë, É")) + " " + yes(contains(names, "É, L")) + " " + yes(contains(names, "ÉLAN"));
    // Scratch writes the last sigma of a word in another way when it ignores case.
    let street = "ΟΔΟΣΑ";
    greek = yes(contains(street, "ΟΣ")) + " " + yes(contains("ΟΔΟΣ" + words[9], "Σ")) + " " + yes(contains(street, "οσ"));
    known = yes(contains("Hello", "h")) + " " + yes(contains("Hello", "H"));
    if (contains(word, "x") && contains(read("a"), "a")) { calls = 100; }
    if (contains(word, "R") && contains(read(word), "Rob")) { nested = yes(contains(words[0], words[1])); }
    let growing = "";
    while (!contains(growing, "aB")) { rounds++; if (rounds == 4) { growing += "B"; } else { growing += "a"; } }
    send("go");
    wait_until(contains(waited, "Go"));
}
on received("go") { sleep(0.01); waited = "GO!"; sleep(0.01); waited = "Go!"; }
//// sprite cat
str seen = "";
on received("go") {
    if (contains(shared, "dog")) { seen = "yes"; } else { seen = "no"; }
    if (contains(shared, "Dog")) { seen += " yes"; }
}
