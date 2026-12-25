struct Enemy { str name; num hp; }
struct Bag { num gold; num[] slots; }
num[] scores = [1, 2];
Enemy[] enemies = [Enemy("bat", 10)];
num[][] board = [[1, 2], [3]];
Bag[] bags = [Bag(1, [2])];

fn hurt(ref Enemy enemy) { enemy.hp -= 1; }

on started {
    for (ref score in scores) { score *= 2; }
    for (let i, ref enemy in enemies) {
        enemy.hp += i;
        hurt(enemy);
        enemy = Enemy("rat", enemy.hp);
    }
    for (ref row in board) { for (ref cell in row) { cell = 0; } }
    for (ref bag in bags) { bag.gold++; add(bag.slots, 5); }
}
