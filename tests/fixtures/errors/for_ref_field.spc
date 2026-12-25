struct P { num x; num[] s; } let l = [P(1, [])]; on started { for (ref p in l) { p.y = 1; } }
