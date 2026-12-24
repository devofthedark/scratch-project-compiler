// Upper and lower case letters are different, in variables as well as in written-out texts.
// answers: "Yes", "yes", "Élan", "ÉLAN"
// expect: known = no yes no, ascii = no yes no no yes, other = no no no no no no no no no no no no no no no, same = yes yes yes yes yes yes yes yes yes yes yes yes yes yes yes, sigma = no yes no no, answers = no yes no no, alphabet = 0, rounds = 3, skipped = 0, counted = 2, position = 1 3 -1 0, structs = no yes no, deep = yes, waited = Go, cat.own = no yes, cat.x = 0, cat.found = 2
str known = ""; str ascii = ""; str other = ""; str same = ""; str sigma = ""; str answers = ""; str position = "";
str structs = ""; str deep = ""; str waited = "go"; str shared = "Ann";
num alphabet = 0; num rounds = 0; num skipped = 0; num counted = 0;
struct Pet { str name; num age; str kind; }
str[] upper = ["É", "Ÿ", "Ž", "Ø", "ẞ", "Ơ", "Ế", "Ỹ", "Ω", "Ώ", "Я", "Ї", "Ґ", "xÑ", "Ñx"];
str[] lower = ["é", "ÿ", "ž", "ø", "ß", "ơ", "ế", "ỹ", "ω", "ώ", "я", "ї", "ґ", "xñ", "ñx"];
str[] words = ["yes", "Yes", "no", "YES"];

fn yes(bool b) -> str { if (b) { return "yes"; } return "no"; }
fn read(str s) -> str { let copy = s; return copy; }
fn skip() -> str { skipped++; return "x"; }
fn count() -> str { counted++; return "Two"; }
fn down(str text, num n) -> bool {
    if (n == 0) { return true; }
    let mine = text + "A";
    let rest = down(mine, n - 1);
    return rest && mine == text + "A" && mine != text + "a";
}
on started {
    known = yes("A" == "a") + " " + yes("A" == "A") + " " + yes("Yes" == "yes");
    let a = "Robot";
    ascii = yes(a == "robot") + " " + yes(a == "Robot") + " " + yes(a == "RoboT") + " " + yes("rObot" == a) + " " + yes(a != read("robot"));
    for (let i = 0; i < length(upper); i++) {
        if (i > 0) { other += " "; same += " "; }
        other += yes(upper[i] == lower[i]);
        same += yes(upper[i] == read(upper[i]) && lower[i] == read(lower[i]));
    }
    let word = "ΟΔΟΣ";
    sigma = yes(word == "οδος") + " " + yes(word == "ΟΔΟΣ") + " " + yes(read("ς") == read("σ")) + " " + yes(read("Σ") == read("ς"));
    // Every letter on its own, in the middle of others.
    let small = "abcdefghijklmnopqrstuvwxyz";
    let large = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    for (let i = 1; i <= 26; i++) {
        if ("1" + letter_of(i, small) + "?" == "1" + letter_of(i, large) + "?") { alphabet++; }
        if (letter_of(i, small) != letter_of(i, small)) { alphabet++; }
        if (letter_of(i, large) != letter_of(i, large)) { alphabet++; }
    }
    ask_wait("?"); answers = yes(answer() == "yes");
    ask_wait("?"); answers += " " + yes("yes" == answer());
    ask_wait("?"); answers += " " + yes(answer() == "élan");
    let before = answer();
    ask_wait("?"); answers += " " + yes(answer() == before);
    let growing = "";
    while (growing != "aaa") { growing += "a"; rounds++; }
    if (a == "robot" && skip() == "x") { skipped = 100; }
    if (count() == count()) { counted = counted; }
    position = str(index_of(words, "Yes")) + " " + str(index_of(words, "YES")) + " " + str(index_of(words, "yES")) + " " + str(index_of(words, "yes"));
    let pet = Pet("Bo", 3, "cat");
    structs = yes(pet == Pet("bo", 3, "cat")) + " " + yes(pet == Pet("Bo", 3, "cat")) + " " + yes(pet == Pet("Bo", 3, "Cat"));
    deep = yes(down("a", 4));
    send("go");
    wait_until(waited == "Go");
}
on received("go") { sleep(0.01); waited = "GO"; sleep(0.01); waited = "Go"; }
//// sprite cat
str own = "";
let found = 0;
str[] names = ["ANN", "ann", "Ann"];
on started { found = index_of(names, "Ann"); }
on received("go") {
    if (shared == "ann") { own = "yes"; } else { own = "no"; }
    if (shared == "Ann") { own += " yes"; }
}
