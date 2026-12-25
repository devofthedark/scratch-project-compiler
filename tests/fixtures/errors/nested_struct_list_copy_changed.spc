struct E { num hp; str[] tags; } E[] all = []; E e = E(1, []);
fn hit(ref E e) -> num { e.hp--; return e.hp; } on started { let a = hit(all[0]); }
