// These need no custom blocks, and nothing else in the project.
on started {
    let a = "Robot";
    let b = equals_ignoring_case(a, "robot") || contains_ignoring_case(a, "BOT");
}
