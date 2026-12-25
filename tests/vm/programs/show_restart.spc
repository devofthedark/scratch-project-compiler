// What is shown stays on the stage when the project starts again.
// expect: shown = score 0
// actions: flag, wait, key a, wait, flag
let score = 0;
on key_pressed("a") { score = 5; show(score); }
