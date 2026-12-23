// stage
// Two scripts could use the variable, so both wait for a message that is sent after it is set.
let score = 5;
on started { score = score + 1; }
on started { score = score * 2; }
on clicked { }
