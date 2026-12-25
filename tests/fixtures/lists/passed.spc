let t = 0;
fn sum(num[] all) { for (let n in all) { t += n; } }
on started { sum([1, 2]); sum([3]); }
