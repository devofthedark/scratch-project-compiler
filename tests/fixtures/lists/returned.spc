num[] a = [];
fn up_to(num n) -> num[] { num[] made = []; for (let i = 1; i <= n; i++) { add(made, i); } return made; }
on started {
    a = up_to(3);
    let n = length(up_to(4)) + up_to(5)[0];
}
