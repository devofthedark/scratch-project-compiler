// Every letter changes, and everything else stays.
// answers: "yEs"
// expect: lower = hello world 42!, upper = HELLO WORLD 42!, empty = [], number = 1E5, same = true true, alphabet = true true, accents = éàñøÿžơếỹ|ÉÀÑØŸŽƠẾỸ, greek = ΟΔΟΣ|οδοσ|ΈΏ, cyrillic = ПРИВІТ Ґ|привіт ґ, special = STRASSE|ß|I|i̇, others = 日本 ÷×_, asked = true, first = Bob, repeated = true, rounds = 3, cat.name = ANN, cat.back = ann, cat.kept = Ann
str lower = ""; str upper = ""; str empty = ""; str number = ""; str same = ""; str alphabet = ""; str accents = "";
str greek = ""; str cyrillic = ""; str special = ""; str others = ""; str first = ""; str shared = "Ann";
bool asked = false; bool repeated = false; num rounds = 0;
fn capitalized(str word) -> str {
    let rest = "";
    for (let i = 2; i <= length(word); i++) { rest += letter_of(i, word); }
    return to_uppercase(letter_of(1, word)) + to_lowercase(rest);
}
on started {
    let text = "Hello World 42!";
    lower = to_lowercase(text);
    upper = to_uppercase(text);
    empty = "[" + to_lowercase("") + to_uppercase("") + "]";
    number = to_uppercase(str(1) + "e5");
    // Checked with `==`, which tells the two apart.
    same = str(lower == "hello world 42!") + " " + str(upper == "HELLO WORLD 42!");
    let small = "abcdefghijklmnopqrstuvwxyz";
    let large = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    alphabet = str(to_uppercase(small) == large) + " " + str(to_lowercase(large) == small);
    accents = to_lowercase("ÉÀÑØŸŽƠẾỸ") + "|" + to_uppercase("éàñøÿžơếỹ");
    greek = to_uppercase("οδος") + "|" + to_lowercase("ΟΔΟΣ") + "|" + to_uppercase("έώ");
    cyrillic = to_uppercase("привіт ґ") + "|" + to_lowercase("ПРИВІТ Ґ");
    special = to_uppercase("straße") + "|" + to_lowercase("ẞ") + "|" + to_uppercase("ı") + "|" + to_lowercase("İ");
    others = to_uppercase(to_lowercase("日本 ÷×_"));
    ask_wait("?");
    asked = to_lowercase(answer()) == "yes";
    first = capitalized("bOB");
    repeated = to_uppercase(to_lowercase(text)) == upper;
    let growing = "";
    while (to_uppercase(growing) != "AAA") { growing += "a"; rounds++; }
    send("go");
}
//// sprite cat
str name = ""; str back = ""; str kept = "";
on received("go") { name = to_uppercase(shared); back = to_lowercase(name); kept = shared; }
