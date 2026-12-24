struct Enemy { str name; num hp; }
Enemy[] enemies = [];
Enemy[] pets = [];
num[] scores = [];
fn heal(Enemy[] list) {
    for (let i = 0; i < length(list); i++) { list[i].hp += 1; }
}
fn put(num[] list, num value) { add(list, value); }
on started {
    heal(enemies);
    heal(pets);
    put(scores, 2);
}
