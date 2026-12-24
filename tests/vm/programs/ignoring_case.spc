// Only upper and lower case are ignored. Texts that look like the same number are still different.
// answers: "YES please"
// expect: equal = yes yes no no yes, numbers = no no yes no, part = yes yes no yes no, empty = yes no yes, asked = no yes, letters = yes yes, calls = 2, waited = GO
str equal = ""; str numbers = ""; str part = ""; str empty = ""; str asked = ""; str letters = ""; str waited = "no";
num calls = 0;
fn yes(bool b) -> str { if (b) { return "yes"; } return "no"; }
fn next() -> str { calls++; return "Two"; }
on started {
    let word = "Robot";
    let seven = "7";
    equal = yes(equals_ignoring_case(word, "rOBOT")) + " " + yes(equals_ignoring_case(word, word)) + " " + yes(equals_ignoring_case(word, "robots"));
    equal += " " + yes(equals_ignoring_case(word, " robot")) + " " + yes(equals_ignoring_case("A", "a"));
    numbers = yes(equals_ignoring_case(seven, "07")) + " " + yes(equals_ignoring_case("1e3", "1000")) + " " + yes(equals_ignoring_case("1e3", "1E3")) + " " + yes(equals_ignoring_case(seven, "7.0"));
    part = yes(contains_ignoring_case(word, "BOT")) + " " + yes(contains_ignoring_case(word, "bot")) + " " + yes(contains_ignoring_case(word, "bots"));
    part += " " + yes(contains_ignoring_case("107", "07")) + " " + yes(contains_ignoring_case("7", "07"));
    empty = yes(equals_ignoring_case("", "")) + " " + yes(equals_ignoring_case("", "0")) + " " + yes(contains_ignoring_case(word, ""));
    ask_wait("?");
    asked = yes(equals_ignoring_case(answer(), "yes")) + " " + yes(contains_ignoring_case(answer(), "yes"));
    letters = yes(equals_ignoring_case("ÉLAN", "élan")) + " " + yes(contains_ignoring_case("МОСКВА", "ква"));
    if (!equals_ignoring_case(next(), next())) { calls = 100; }
    send("go");
    wait_until(equals_ignoring_case(waited, "go"));
}
on received("go") { sleep(0.01); waited = "GO"; }
