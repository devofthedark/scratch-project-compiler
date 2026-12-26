// The list for what is printed is on the stage. A mistake stops everything, and nothing in the function goes on after it.
let hp = 3;

fn hit(num damage) {
    print("hit", damage);
    hp -= damage;
    assert(hp >= 0, "too much");
    assert(damage > 0);
}

on started {
    hit(1);
    hit(2);
}
