struct Bag { str[] items; num gold = 2 * 3; }
Bag bag = Bag([]);
fn filled() -> Bag { return Bag(["a", "b"]); }
on started { bag = filled(); bag.items = ["c"]; let items = bag.items; add(items, "d"); }
