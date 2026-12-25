struct Bag { num[] items; }
Bag b = Bag([]);
on started { send("go", b); }
