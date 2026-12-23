// answers: "Sam", "dog", "", "0"
// expect: cat.greeting = Hi Sam, cat.right = true, cat.n = 0
//// sprite cat
on started {
    ask_wait("What is your name?");
    let greeting = join("Hi ", answer());
    let n = ask_number("What is 5 - 5?");
    let right = n == 0;
}
