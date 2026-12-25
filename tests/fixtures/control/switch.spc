enum Dir { left, right, up }
let n = 0; let d = Dir.up;
on started {
    switch (n) { case 0 { say("a"); } case 1, 2 { say("b"); } else { say("c"); } }
    switch (n + 1) { case 5 { say("d"); } }
    switch (d) { case Dir.left { n = 1; } case Dir.right { n = 2; } case Dir.up { n = 3; } }
}
