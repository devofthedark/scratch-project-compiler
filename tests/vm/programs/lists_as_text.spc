// expect: right = 11, wrong =
// A list as text looks like it does in a script.
enum Color { red, green }
struct Point { num x; num y; }
struct Pet { str name; Color color; Point at; }
struct Bag { str[] things; }
let right = 0;
let wrong = "";
num[] numbers = [1, 2.5, -3];
Pet[] pets = [Pet("Al", Color.red, Point(1, 2)), Pet("Bo", Color.green, Point(3, 4))];
Bag bag = Bag(["key", "7"]);
num[][] rows = [[1, 2], [], [3]];
const DAYS = str(["Mo", "Tu"]);

fn check(str found, str expected) {
    if (found == expected) { right++; } else { wrong += found + "; "; }
}

fn text_of(num[] list) -> str { return "${list}!"; }
fn some() -> str[] { return ["x"]; }

on started {
    check(str(numbers), "[1, 2.5, -3]");
    check(str(pets), "[Pet(\"Al\", Color.red, Point(1, 2)), Pet(\"Bo\", Color.green, Point(3, 4))]");
    check(str(bag.things), "[\"key\", \"7\"]");
    check("${rows[0]} and ${rows[1]}", "[1, 2] and []");
    check(str([1 < 2, false]), "[true, false]");
    check(str(Color), "[Color.red, Color.green]");
    check(text_of(numbers), "[1, 2.5, -3]!");
    check(text_of([length(str(numbers))]), "[12]!");
    check(str(some()) + str(some()), "[\"x\"][\"x\"]");
    check(DAYS, "[\"Mo\", \"Tu\"]");
    str[] none = [];
    if (str(none) == "[]" && length(str(numbers)) == 12) { right++; }
}

//// sprite cat
on started {
    say(numbers);
    think_for([numbers[0]], 0);
}
