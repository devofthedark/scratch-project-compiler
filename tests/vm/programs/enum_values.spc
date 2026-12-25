// Going through the values of an enum, and finding the one with a name.
// expect: all = Walk.Run.Fly., pairs = Run.Fly.Walk.Fly., found = Run Walk Fly Fly, is_run = true, cat.seen = Walk.Run.Fly., cat.last = Fly
enum Move { Walk, Run, Fly }
let all = "";
let pairs = "";
let found = "";
let is_run = false;
fn every() -> str { let s = ""; for (let move in Move) { s += "${move}."; } return s; }
fn read(str text) -> Move { return Move(text, Move.Walk); }
on started {
    all = every();
    for (let a in Move) {
        for (Move b in Move) { if (a == b) { continue; } pairs += "${b}."; }
        if (a == Move.Run) { break; }
    }
    let text = "ru";
    text += "n";
    found = "${read(text)} ${read("no")} ${Move("fLY")} ${Move("no", Move.Fly)}";
    is_run = read(text) == Move.Run;
}
//// sprite cat
let seen = "";
let last = Move.Walk;
on started { seen = every(); for (let move in Move) { last = move; } }
