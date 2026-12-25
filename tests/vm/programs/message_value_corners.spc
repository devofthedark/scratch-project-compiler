// Values also work with unusual names, for what `ref` stands for, for clones, and next to other functions called `send`.
// expect: odd = 6, passed = 7|20, sum = 5, total = 33, cat.own = 9, once = 4
struct Enemy { num hp; }
let odd = 0;
num[] passed = [];
let sum = 0;
let total = 0;
let once = 0;
let hp = 7;
Enemy[] enemies = [Enemy(10), Enemy(20)];
fn tell(ref num value) { send_and_wait("told", value); }
fn quickly(num n) [no_refresh] { for (let i = 0; i < n; i++) { once++; } send("quick", once); }
on started {
    send_and_wait("<a> & \"b\" 'c'", 6);
    tell(hp);
    tell(enemies[1].hp);
    quickly(4);
    send_and_wait("all", 11);
}
on received("<A> & \"b\" 'c'", num n) { odd = n; }
on received("told", num n) { passed.add(n); }
on received("quick", num n) { sum = n + 1; }
//// sprite cat
let own = 0;
fn send(num a, num b) { own = a * b; }
on started { create_clone(); create_clone(); send(3, 3); }
on received("all", num n) { total += n; }
