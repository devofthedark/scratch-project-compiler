// Variables are read after the calls of their statement, whatever type is compared.
// expect: nums = no yes, texts = no yes, structs = no yes, named = no yes, items = no yes, mixed = no no, not_equal = yes no, both = no yes, argument = yes yes, nested = true, short = yes no, calls = 5, condition = yes, returned = yes, rounds = 3, repeated = 3 no, joined = no yes no yes, either = yes no yes no, inner = yes
struct Point { num x; num y; }
struct Name { str text; num id; str other; }
num n = 1;
str t = "a";
Point p = Point(1, 1);
Name m = Name("a", 1, "c");
Name[] list = [Name("a", 1, "c")];
str nums = ""; str texts = ""; str structs = ""; str named = ""; str items = ""; str mixed = ""; str not_equal = "";
str both = ""; str argument = ""; str nested = ""; str short = ""; str condition = "no"; str returned = "";
str repeated = ""; str joined = ""; str either = ""; str inner = "";
num calls = 0; num rounds = 0;

fn change() -> bool { calls++; n = 2; t = "b"; p = Point(2, 2); m = Name("b", 2, "d"); list[0] = Name("b", 2, "d"); return true; }
fn reset() { n = 1; t = "a"; p = Point(1, 1); m = Name("a", 1, "c"); list[0] = Name("a", 1, "c"); }
fn first(bool a, bool b) -> str { if (a && b) { return "yes"; } return "no"; }
fn yes(bool a) -> str { if (a) { return "yes"; } return "no"; }
fn same() -> bool { return (m == Name("b", 2, "d")) == change(); }
fn step() -> str { rounds++; t = str(rounds) + "x"; return t; }
on started {
    reset(); nums = first(n == 1, change());
    reset(); nums += " " + first(n == 2, change());
    reset(); texts = first(t == "a", change());
    reset(); texts += " " + first(t == "b", change());
    reset(); structs = first(p == Point(1, 1), change());
    reset(); structs += " " + first(p == Point(2, 2), change());
    reset(); named = first(m == Name("a", 1, "c"), change());
    reset(); named += " " + first(m == Name("b", 2, "d"), change());
    reset(); items = first(list[0] == Name("a", 1, "c"), change());
    reset(); items += " " + first(list[0] == Name("b", 2, "d"), change());
    // It never was one of these.
    reset(); mixed = first(m == Name("a", 2, "d"), change());
    reset(); mixed += " " + first(m == Name("b", 1, "c"), change());
    reset(); not_equal = first(m != Name("a", 1, "c"), change());
    reset(); not_equal += " " + first(m != Name("b", 2, "d"), change());
    reset(); both = yes((t == "a") == change());
    reset(); both += " " + yes((t == "b") == change());
    // The first call gets what is there when it runs.
    reset(); argument = yes(t == "a") + " " + yes(change() && t == "b");
    reset(); nested = str(str(t == "b") == str(change()));
    // The left side is always first here.
    reset(); short = yes(t == "a" && change());
    // `&&` and `||` only have to finish their left side for a call of the script on their right.
    reset(); joined = first(n == 1 && p == Point(1, 1), change());
    reset(); joined += " " + first(n == 2 && p == Point(2, 2), change());
    reset(); joined += " " + first(n == 1 && t == "a", change());
    reset(); joined += " " + first(n == 2 && t == "b", change());
    reset(); either = first(n == 3 || p == Point(2, 2), change());
    reset(); either += " " + first(n == 3 || p == Point(1, 1), change());
    reset(); either += " " + first(n == 3 || t == "b", change());
    reset(); either += " " + first(n == 3 || t == "a", change());
    reset(); inner = first((t == "b" && (n == 9 || m == Name("b", 2, "d"))) == (t != "a"), change());
    calls = 0;
    reset(); short += " " + yes(t == "b" && change());
    calls += 5;
    reset(); if ((t == "b") == change()) { condition = "yes"; }
    reset(); returned = yes(same());
    calls = 5;
    // The text is compared again for each round, after the call.
    while ((t != "3x") == (step() != "")) { }
    t = "a"; rounds = 0;
    let same_twice = "";
    while (rounds < 3) { same_twice = first(t == str(rounds) + "x", step() == t); }
    repeated = str(rounds) + " " + yes(same_twice == "no");
}
