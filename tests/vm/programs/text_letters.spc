// expect: order = truefalsetruetruetrue, letters = hoebFdexoy, dotted = h.e.l.l.o., looped = a bpecba
struct Person { str name; num age; }
enum Mode { menu, play }
let order = "";
let letters = "";
let dotted = "";
let looped = "";
let word = "hello";
str[] names = ["pear", "Fig"];
str[][] grid = [["ab", "cd"]];
let person = Person("Zoe", 1);

fn first(str text) -> str { return text[0]; }
fn reversed(str text) -> str {
    let out = "";
    for (let c in text) { out = c + out; }
    return out;
}
on started {
    let a = "10";
    let b = "9";
    order = str(a < b) + str(a > b) + str(a <= a) + str("b" >= "A") + str("a" < "B");
    let i = 4;
    letters = word[0] + word[i] + word[i - 3] + word[9] + "abc"[1] + names[1][0] + grid[0][1][1];
    letters += person.name[2] + first("xyz") + reversed(word)[0] + str(Mode.play)[3];
    // It goes through the text that was there at the start.
    let all = "";
    for (let c in word) { word = ""; all += c + "."; }
    dotted = all;
    for (str c in "a b") { looped += c; }
    for (let c in names[0]) { looped += c; if (c == "e") { break; } }
    for (let c in "") { looped += "!"; }
    looped += reversed("abc");
}
