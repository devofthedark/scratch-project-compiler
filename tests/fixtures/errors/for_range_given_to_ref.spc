fn f(ref num a) { a = 1; } on started { for (let i in 0..3) { f(i); } }
