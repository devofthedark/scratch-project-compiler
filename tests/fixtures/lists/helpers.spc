struct Pet { str name; num age; }
Pet[] pets = [Pet("Bo", 5), Pet("Al", 3)];
num[] a = [1, 2];
on started {
    sort(pets.age);
    if (is_empty(a)) { fill(a, 0, 3); }
    let b = slice(a, 1);
    let c = sum(pets.age) + max(b);
}
