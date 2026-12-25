struct Point { num x; num y; }
struct Enemy { str name; Point pos; }
Enemy boss = Enemy("Al", Point(1, 2));
Enemy[] enemies = [];
fn move(ref Point p, num dx) {
    p.x += dx;
    p.y = p.x;
}
// Gives what it was given to another function.
fn push(num n, ref Enemy e) { e.pos.move(n); }
on started {
    boss.pos.move(1);
    push(2, boss);
    push(3, enemies[length(enemies) - 1]);
}
