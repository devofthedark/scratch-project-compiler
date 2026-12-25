struct Slot { str name; num count; }
struct Bag { Slot[] slots; num[] marks = []; num gold = 0; }
Bag bag = Bag([Slot("rope", 1)], gold: 5);
fn drop(ref Bag b, num index) { remove(b.slots, index); }
on started {
    bag.slots.add(Slot("map", 1));
    bag.slots[0].count++;
    drop(bag, bag.slots.length() - 1);
    let old = bag;
    bag = Bag([], old.marks, 1);
    bag = Bag([bag.slots[0]], [], length(bag.marks));
}
