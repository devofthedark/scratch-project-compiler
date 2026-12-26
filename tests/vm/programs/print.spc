// expect: debug output = clicked|cat 5|2 and more|[7]|1 a true red Pet("Al")|hi, shown = debug output [clicked cat 5 2 and more [7] 1 a true red Pet("Al") hi]
// actions: flag, wait, click cat
//
// The newest line comes first, and the green flag removes the ones from before.
enum Color { red, green }
struct Pet { str name; }
let pet = Pet("Al");

on started {
    print("hi");
    print(1, "a", 1 < 2, Color.red, pet);
    print([3 + 4]);
    print(str(length(Color)) + " and more");
    send("go");
}

//// sprite cat
fn show_all(num[] list) [no_refresh] { for (let n in list) { print("cat", n); } }
on received("go") { show_all([5]); }
on clicked { print("clicked"); }
