// Texts are joined, and numbers are added.
str[] names = ["Ann"];
on started {
    let name = "Sam";
    let full = name + " " + "Lee";
    name += "!";
    name += full + str(1 + 2);
    names[0] += name;
    let raw = "a" + __scratch_stdcall_hook_return("sensing_answer");
}
