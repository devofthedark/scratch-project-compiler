// expect: wrong = none, count = 149
enum Color { red, green, blue }
struct Pet { str name; num age; }
struct Bag { num gold; num[] slots; }
const NUMS = [10, 20, 30];
const WORDS = ["a", "b", "07"];
const GRID = [[1, 2], [3, 4, 5]];
const PETS = [Pet("tom", 7), Pet("rex", 3)];
const BAG = Bag(floor(5.5), [4, 5]);
let wrong = "";
let count = 0;

const num C1 = floor(-3.5);
const num C2 = ceil(-3.5);
const num C3 = round(-2.5);
const num C4 = round(2.5);
const num C5 = abs(-4.2);
const num C6 = sqrt(2);
const num C7 = sin(30);
const num C8 = cos(100);
const num C9 = tan(45);
const num C10 = round(asin(0.3), 9);
const num C11 = round(acos(0.3), 9);
const num C12 = round(atan(2), 9);
const num C13 = round(ln(10), 9);
const num C14 = round(log(1000), 9);
const num C15 = round(log(50), 9);
const num C16 = round(epow(1.5), 9);
const num C17 = tenpow(3);
const num C18 = tenpow(-3);
const num C19 = round(tenpow(0.5), 9);
const num C20 = pow(2, 10);
const num C21 = pow(2, -3);
const num C22 = round(pow(2, 0.5), 9);
const num C23 = pow(-3, 3);
const num C24 = round(3.14159, 2);
const num C25 = round(12345, -2);
const num C26 = round(1.005, 2);
const num C27 = round(atan2(1, -1), 9);
const num C28 = round(atan2(-1, -1), 9);
const num C29 = round(atan2(5, 0), 9);
const num C30 = min(3, 2);
const num C31 = max(3, 2);
const num C32 = clamp(12, 0, 10);
const num C33 = sign(-3);
const num C34 = pi();
const num C35 = -7 % 5;
const num C36 = 7 % -5;
const num C37 = 0.1 + 0.2;
const num C38 = 10 / 4;
const num C39 = 1 / 3;
const num C40 = length("a\"b");
const num C41 = length("héllo 😀");
const num C42 = position_of("hello", "ll");
const num C43 = position_of("hello", "LL");
const num C44 = code_of("a");
const num C45 = code_of("é");
const num C46 = num(" 12 ");
const num C47 = num("0x1F");
const num C48 = num("1e3");
const num C49 = num("abc");
const num C50 = num("");
const num C51 = num("1_000");
const num C52 = num(".5");
const num C53 = num("-");
const num C54 = num("5.");
const num C55 = num("+7");
const num C56 = num(true);
const num C57 = apply_mathop("floor", 2.7);
const num C58 = length(NUMS);
const num C59 = sum(NUMS);
const num C60 = min(NUMS);
const num C61 = max(NUMS);
const num C62 = NUMS[1];
const num C63 = NUMS[length(NUMS) - 1];
const num C64 = index_of(NUMS, 20);
const num C65 = index_of(NUMS, 21);
const num C66 = index_of(WORDS, "b");
const num C67 = index_of(WORDS, "B");
const num C68 = length(GRID);
const num C69 = length(GRID[1]);
const num C70 = GRID[1][2];
const num C71 = BAG.slots[1];
const num C72 = length(BAG.slots);
const num C73 = BAG.gold;
const num C74 = PETS[1].age;
const num C75 = length(PETS);
const num C76 = length(Color);
const num C77 = index_of(Color, Color.blue);
const num C78 = sum([1, 2, 3]);
const num C79 = length(split("a,b,c", ","));
const num C80 = switch (length(NUMS)) { case 3 { 7 } else { 8 } };
const num C81 = length(NUMS) > 2 ? 1 : 2;
const num C82 = num(str(0.1 + 0.2));
const num C83 = length(str(1 / 3));
const num C84 = num("Infinity") > 5 ? 1 : 0;
const num C85 = num("nan");
const str C86 = to_uppercase("straße éñ abc");
const str C87 = to_lowercase("İX ÉA Σ");
const str C88 = trim("  a b ");
const str C89 = replace("banana", "an", "-");
const str C90 = substring("hello", 2, 4);
const str C91 = letter_of(2, "hello");
const str C92 = letter_of(9, "hello");
const str C93 = letter_of(-1, "hello");
const str C94 = repeat_text("ab", 3);
const str C95 = letter_from_code(65);
const str C96 = rgb(255, 128, 0);
const str C97 = rgb(300, -5, 15.6);
const str C98 = join(WORDS, "-");
const str C99 = join(NUMS, ", ");
const str C100 = join(slice(NUMS, 1), " ");
const str C101 = join(split("abc", ""), ".");
const str C102 = WORDS[2];
const str C103 = PETS[0].name;
const str C104 = PETS[length(PETS) - 1].name;
const str C105 = str(1 / 3);
const str C106 = str(1e21);
const str C107 = str(1.5e-7);
const str C108 = str(-0.000001);
const str C109 = str(123456789012345680000);
const str C110 = str(0.1 + 0.2);
const str C111 = str(2 > 1);
const str C112 = "a" + str(floor(2.5)) + "b";
const str C113 = str(PETS[0]);
const str C114 = str(Color[1]);
const str C115 = join(Color, "/");
const str C116 = "😀x";
const str C117 = letter_of(2, "😀x");
const str C118 = replace("😀x", "x", "y");
const str C119 = GRID[0][1] == 2 ? "yes" : "no";
const bool C120 = contains("Hello", "ell");
const bool C121 = contains("Hello", "ELL");
const bool C122 = contains("Hello", "!");
const bool C123 = contains_ignoring_case("Hello", "ELL");
const bool C124 = equals_ignoring_case("Abc", "aBC");
const bool C125 = equals_ignoring_case("07", "7");
const bool C126 = comes_before("apple", "Banana");
const bool C127 = comes_before("10", "9");
const bool C128 = starts_with("hello", "he");
const bool C129 = starts_with("hello", "He");
const bool C130 = ends_with("hello", "llo");
const bool C131 = ends_with("lo", "hello");
const bool C132 = is_num("12");
const bool C133 = is_num("");
const bool C134 = is_num(" ");
const bool C135 = is_num("1e5");
const bool C136 = is_num("abc");
const bool C137 = is_num("0x10");
const bool C138 = is_num("Infinity");
const bool C139 = is_num("1,5");
const bool C140 = is_num(" 5 ");
const bool C141 = is_empty(NUMS);
const bool C142 = is_empty([""]);
const bool C143 = contains(NUMS, 20);
const bool C144 = contains(WORDS, "A");
const bool C145 = contains(PETS, Pet("rex", 3));
const bool C146 = PETS[0] == Pet("tom", 7);
const bool C147 = length(NUMS) == 3 && NUMS[0] == 10;
const bool C148 = Color[0] == Color.red;
const bool C149 = Color.red < Color.blue;

on started {
    num v1 = floor(-3.5);
    count++;
    if (!(str(C1) == str(v1))) { wrong += "floor(-3.5)" + ": " + str(C1) + " / " + str(v1) + "; "; }
    num v2 = ceil(-3.5);
    count++;
    if (!(str(C2) == str(v2))) { wrong += "ceil(-3.5)" + ": " + str(C2) + " / " + str(v2) + "; "; }
    num v3 = round(-2.5);
    count++;
    if (!(str(C3) == str(v3))) { wrong += "round(-2.5)" + ": " + str(C3) + " / " + str(v3) + "; "; }
    num v4 = round(2.5);
    count++;
    if (!(str(C4) == str(v4))) { wrong += "round(2.5)" + ": " + str(C4) + " / " + str(v4) + "; "; }
    num v5 = abs(-4.2);
    count++;
    if (!(str(C5) == str(v5))) { wrong += "abs(-4.2)" + ": " + str(C5) + " / " + str(v5) + "; "; }
    num v6 = sqrt(2);
    count++;
    if (!(str(C6) == str(v6))) { wrong += "sqrt(2)" + ": " + str(C6) + " / " + str(v6) + "; "; }
    num v7 = sin(30);
    count++;
    if (!(str(C7) == str(v7))) { wrong += "sin(30)" + ": " + str(C7) + " / " + str(v7) + "; "; }
    num v8 = cos(100);
    count++;
    if (!(str(C8) == str(v8))) { wrong += "cos(100)" + ": " + str(C8) + " / " + str(v8) + "; "; }
    num v9 = tan(45);
    count++;
    if (!(str(C9) == str(v9))) { wrong += "tan(45)" + ": " + str(C9) + " / " + str(v9) + "; "; }
    num v10 = round(asin(0.3), 9);
    count++;
    if (!(str(C10) == str(v10))) { wrong += "round(asin(0.3), 9)" + ": " + str(C10) + " / " + str(v10) + "; "; }
    num v11 = round(acos(0.3), 9);
    count++;
    if (!(str(C11) == str(v11))) { wrong += "round(acos(0.3), 9)" + ": " + str(C11) + " / " + str(v11) + "; "; }
    num v12 = round(atan(2), 9);
    count++;
    if (!(str(C12) == str(v12))) { wrong += "round(atan(2), 9)" + ": " + str(C12) + " / " + str(v12) + "; "; }
    num v13 = round(ln(10), 9);
    count++;
    if (!(str(C13) == str(v13))) { wrong += "round(ln(10), 9)" + ": " + str(C13) + " / " + str(v13) + "; "; }
    num v14 = round(log(1000), 9);
    count++;
    if (!(str(C14) == str(v14))) { wrong += "round(log(1000), 9)" + ": " + str(C14) + " / " + str(v14) + "; "; }
    num v15 = round(log(50), 9);
    count++;
    if (!(str(C15) == str(v15))) { wrong += "round(log(50), 9)" + ": " + str(C15) + " / " + str(v15) + "; "; }
    num v16 = round(epow(1.5), 9);
    count++;
    if (!(str(C16) == str(v16))) { wrong += "round(epow(1.5), 9)" + ": " + str(C16) + " / " + str(v16) + "; "; }
    num v17 = tenpow(3);
    count++;
    if (!(str(C17) == str(v17))) { wrong += "tenpow(3)" + ": " + str(C17) + " / " + str(v17) + "; "; }
    num v18 = tenpow(-3);
    count++;
    if (!(str(C18) == str(v18))) { wrong += "tenpow(-3)" + ": " + str(C18) + " / " + str(v18) + "; "; }
    num v19 = round(tenpow(0.5), 9);
    count++;
    if (!(str(C19) == str(v19))) { wrong += "round(tenpow(0.5), 9)" + ": " + str(C19) + " / " + str(v19) + "; "; }
    num v20 = pow(2, 10);
    count++;
    if (!(str(C20) == str(v20))) { wrong += "pow(2, 10)" + ": " + str(C20) + " / " + str(v20) + "; "; }
    num v21 = pow(2, -3);
    count++;
    if (!(str(C21) == str(v21))) { wrong += "pow(2, -3)" + ": " + str(C21) + " / " + str(v21) + "; "; }
    num v22 = round(pow(2, 0.5), 9);
    count++;
    if (!(str(C22) == str(v22))) { wrong += "round(pow(2, 0.5), 9)" + ": " + str(C22) + " / " + str(v22) + "; "; }
    num v23 = pow(-3, 3);
    count++;
    if (!(str(C23) == str(v23))) { wrong += "pow(-3, 3)" + ": " + str(C23) + " / " + str(v23) + "; "; }
    num v24 = round(3.14159, 2);
    count++;
    if (!(str(C24) == str(v24))) { wrong += "round(3.14159, 2)" + ": " + str(C24) + " / " + str(v24) + "; "; }
    num v25 = round(12345, -2);
    count++;
    if (!(str(C25) == str(v25))) { wrong += "round(12345, -2)" + ": " + str(C25) + " / " + str(v25) + "; "; }
    num v26 = round(1.005, 2);
    count++;
    if (!(str(C26) == str(v26))) { wrong += "round(1.005, 2)" + ": " + str(C26) + " / " + str(v26) + "; "; }
    num v27 = round(atan2(1, -1), 9);
    count++;
    if (!(str(C27) == str(v27))) { wrong += "round(atan2(1, -1), 9)" + ": " + str(C27) + " / " + str(v27) + "; "; }
    num v28 = round(atan2(-1, -1), 9);
    count++;
    if (!(str(C28) == str(v28))) { wrong += "round(atan2(-1, -1), 9)" + ": " + str(C28) + " / " + str(v28) + "; "; }
    num v29 = round(atan2(5, 0), 9);
    count++;
    if (!(str(C29) == str(v29))) { wrong += "round(atan2(5, 0), 9)" + ": " + str(C29) + " / " + str(v29) + "; "; }
    num v30 = min(3, 2);
    count++;
    if (!(str(C30) == str(v30))) { wrong += "min(3, 2)" + ": " + str(C30) + " / " + str(v30) + "; "; }
    num v31 = max(3, 2);
    count++;
    if (!(str(C31) == str(v31))) { wrong += "max(3, 2)" + ": " + str(C31) + " / " + str(v31) + "; "; }
    num v32 = clamp(12, 0, 10);
    count++;
    if (!(str(C32) == str(v32))) { wrong += "clamp(12, 0, 10)" + ": " + str(C32) + " / " + str(v32) + "; "; }
    num v33 = sign(-3);
    count++;
    if (!(str(C33) == str(v33))) { wrong += "sign(-3)" + ": " + str(C33) + " / " + str(v33) + "; "; }
    num v34 = pi();
    count++;
    if (!(str(C34) == str(v34))) { wrong += "pi()" + ": " + str(C34) + " / " + str(v34) + "; "; }
    num v35 = -7 % 5;
    count++;
    if (!(str(C35) == str(v35))) { wrong += "-7 % 5" + ": " + str(C35) + " / " + str(v35) + "; "; }
    num v36 = 7 % -5;
    count++;
    if (!(str(C36) == str(v36))) { wrong += "7 % -5" + ": " + str(C36) + " / " + str(v36) + "; "; }
    num v37 = 0.1 + 0.2;
    count++;
    if (!(str(C37) == str(v37))) { wrong += "0.1 + 0.2" + ": " + str(C37) + " / " + str(v37) + "; "; }
    num v38 = 10 / 4;
    count++;
    if (!(str(C38) == str(v38))) { wrong += "10 / 4" + ": " + str(C38) + " / " + str(v38) + "; "; }
    num v39 = 1 / 3;
    count++;
    if (!(str(C39) == str(v39))) { wrong += "1 / 3" + ": " + str(C39) + " / " + str(v39) + "; "; }
    num v40 = length("a\"b");
    count++;
    if (!(str(C40) == str(v40))) { wrong += "length(\"a\\\"b\")" + ": " + str(C40) + " / " + str(v40) + "; "; }
    num v41 = length("héllo 😀");
    count++;
    if (!(str(C41) == str(v41))) { wrong += "length(\"héllo 😀\")" + ": " + str(C41) + " / " + str(v41) + "; "; }
    num v42 = position_of("hello", "ll");
    count++;
    if (!(str(C42) == str(v42))) { wrong += "position_of(\"hello\", \"ll\")" + ": " + str(C42) + " / " + str(v42) + "; "; }
    num v43 = position_of("hello", "LL");
    count++;
    if (!(str(C43) == str(v43))) { wrong += "position_of(\"hello\", \"LL\")" + ": " + str(C43) + " / " + str(v43) + "; "; }
    num v44 = code_of("a");
    count++;
    if (!(str(C44) == str(v44))) { wrong += "code_of(\"a\")" + ": " + str(C44) + " / " + str(v44) + "; "; }
    num v45 = code_of("é");
    count++;
    if (!(str(C45) == str(v45))) { wrong += "code_of(\"é\")" + ": " + str(C45) + " / " + str(v45) + "; "; }
    num v46 = num(" 12 ");
    count++;
    if (!(str(C46) == str(v46))) { wrong += "num(\" 12 \")" + ": " + str(C46) + " / " + str(v46) + "; "; }
    num v47 = num("0x1F");
    count++;
    if (!(str(C47) == str(v47))) { wrong += "num(\"0x1F\")" + ": " + str(C47) + " / " + str(v47) + "; "; }
    num v48 = num("1e3");
    count++;
    if (!(str(C48) == str(v48))) { wrong += "num(\"1e3\")" + ": " + str(C48) + " / " + str(v48) + "; "; }
    num v49 = num("abc");
    count++;
    if (!(str(C49) == str(v49))) { wrong += "num(\"abc\")" + ": " + str(C49) + " / " + str(v49) + "; "; }
    num v50 = num("");
    count++;
    if (!(str(C50) == str(v50))) { wrong += "num(\"\")" + ": " + str(C50) + " / " + str(v50) + "; "; }
    num v51 = num("1_000");
    count++;
    if (!(str(C51) == str(v51))) { wrong += "num(\"1_000\")" + ": " + str(C51) + " / " + str(v51) + "; "; }
    num v52 = num(".5");
    count++;
    if (!(str(C52) == str(v52))) { wrong += "num(\".5\")" + ": " + str(C52) + " / " + str(v52) + "; "; }
    num v53 = num("-");
    count++;
    if (!(str(C53) == str(v53))) { wrong += "num(\"-\")" + ": " + str(C53) + " / " + str(v53) + "; "; }
    num v54 = num("5.");
    count++;
    if (!(str(C54) == str(v54))) { wrong += "num(\"5.\")" + ": " + str(C54) + " / " + str(v54) + "; "; }
    num v55 = num("+7");
    count++;
    if (!(str(C55) == str(v55))) { wrong += "num(\"+7\")" + ": " + str(C55) + " / " + str(v55) + "; "; }
    num v56 = num(true);
    count++;
    if (!(str(C56) == str(v56))) { wrong += "num(true)" + ": " + str(C56) + " / " + str(v56) + "; "; }
    num v57 = apply_mathop("floor", 2.7);
    count++;
    if (!(str(C57) == str(v57))) { wrong += "apply_mathop(\"floor\", 2.7)" + ": " + str(C57) + " / " + str(v57) + "; "; }
    num v58 = length(NUMS);
    count++;
    if (!(str(C58) == str(v58))) { wrong += "length(NUMS)" + ": " + str(C58) + " / " + str(v58) + "; "; }
    num v59 = sum(NUMS);
    count++;
    if (!(str(C59) == str(v59))) { wrong += "sum(NUMS)" + ": " + str(C59) + " / " + str(v59) + "; "; }
    num v60 = min(NUMS);
    count++;
    if (!(str(C60) == str(v60))) { wrong += "min(NUMS)" + ": " + str(C60) + " / " + str(v60) + "; "; }
    num v61 = max(NUMS);
    count++;
    if (!(str(C61) == str(v61))) { wrong += "max(NUMS)" + ": " + str(C61) + " / " + str(v61) + "; "; }
    num v62 = NUMS[1];
    count++;
    if (!(str(C62) == str(v62))) { wrong += "NUMS[1]" + ": " + str(C62) + " / " + str(v62) + "; "; }
    num v63 = NUMS[length(NUMS) - 1];
    count++;
    if (!(str(C63) == str(v63))) { wrong += "NUMS[length(NUMS) - 1]" + ": " + str(C63) + " / " + str(v63) + "; "; }
    num v64 = index_of(NUMS, 20);
    count++;
    if (!(str(C64) == str(v64))) { wrong += "index_of(NUMS, 20)" + ": " + str(C64) + " / " + str(v64) + "; "; }
    num v65 = index_of(NUMS, 21);
    count++;
    if (!(str(C65) == str(v65))) { wrong += "index_of(NUMS, 21)" + ": " + str(C65) + " / " + str(v65) + "; "; }
    num v66 = index_of(WORDS, "b");
    count++;
    if (!(str(C66) == str(v66))) { wrong += "index_of(WORDS, \"b\")" + ": " + str(C66) + " / " + str(v66) + "; "; }
    num v67 = index_of(WORDS, "B");
    count++;
    if (!(str(C67) == str(v67))) { wrong += "index_of(WORDS, \"B\")" + ": " + str(C67) + " / " + str(v67) + "; "; }
    num v68 = length(GRID);
    count++;
    if (!(str(C68) == str(v68))) { wrong += "length(GRID)" + ": " + str(C68) + " / " + str(v68) + "; "; }
    num v69 = length(GRID[1]);
    count++;
    if (!(str(C69) == str(v69))) { wrong += "length(GRID[1])" + ": " + str(C69) + " / " + str(v69) + "; "; }
    num v70 = GRID[1][2];
    count++;
    if (!(str(C70) == str(v70))) { wrong += "GRID[1][2]" + ": " + str(C70) + " / " + str(v70) + "; "; }
    num v71 = BAG.slots[1];
    count++;
    if (!(str(C71) == str(v71))) { wrong += "BAG.slots[1]" + ": " + str(C71) + " / " + str(v71) + "; "; }
    num v72 = length(BAG.slots);
    count++;
    if (!(str(C72) == str(v72))) { wrong += "length(BAG.slots)" + ": " + str(C72) + " / " + str(v72) + "; "; }
    num v73 = BAG.gold;
    count++;
    if (!(str(C73) == str(v73))) { wrong += "BAG.gold" + ": " + str(C73) + " / " + str(v73) + "; "; }
    num v74 = PETS[1].age;
    count++;
    if (!(str(C74) == str(v74))) { wrong += "PETS[1].age" + ": " + str(C74) + " / " + str(v74) + "; "; }
    num v75 = length(PETS);
    count++;
    if (!(str(C75) == str(v75))) { wrong += "length(PETS)" + ": " + str(C75) + " / " + str(v75) + "; "; }
    num v76 = length(Color);
    count++;
    if (!(str(C76) == str(v76))) { wrong += "length(Color)" + ": " + str(C76) + " / " + str(v76) + "; "; }
    num v77 = index_of(Color, Color.blue);
    count++;
    if (!(str(C77) == str(v77))) { wrong += "index_of(Color, Color.blue)" + ": " + str(C77) + " / " + str(v77) + "; "; }
    num v78 = sum([1, 2, 3]);
    count++;
    if (!(str(C78) == str(v78))) { wrong += "sum([1, 2, 3])" + ": " + str(C78) + " / " + str(v78) + "; "; }
    num v79 = length(split("a,b,c", ","));
    count++;
    if (!(str(C79) == str(v79))) { wrong += "length(split(\"a,b,c\", \",\"))" + ": " + str(C79) + " / " + str(v79) + "; "; }
    num v80 = switch (length(NUMS)) { case 3 { 7 } else { 8 } };
    count++;
    if (!(str(C80) == str(v80))) { wrong += "switch (length(NUMS)) { case 3 { 7 } else { 8 } }" + ": " + str(C80) + " / " + str(v80) + "; "; }
    num v81 = length(NUMS) > 2 ? 1 : 2;
    count++;
    if (!(str(C81) == str(v81))) { wrong += "length(NUMS) > 2 ? 1 : 2" + ": " + str(C81) + " / " + str(v81) + "; "; }
    num v82 = num(str(0.1 + 0.2));
    count++;
    if (!(str(C82) == str(v82))) { wrong += "num(str(0.1 + 0.2))" + ": " + str(C82) + " / " + str(v82) + "; "; }
    num v83 = length(str(1 / 3));
    count++;
    if (!(str(C83) == str(v83))) { wrong += "length(str(1 / 3))" + ": " + str(C83) + " / " + str(v83) + "; "; }
    num v84 = num("Infinity") > 5 ? 1 : 0;
    count++;
    if (!(str(C84) == str(v84))) { wrong += "num(\"Infinity\") > 5 ? 1 : 0" + ": " + str(C84) + " / " + str(v84) + "; "; }
    num v85 = num("nan");
    count++;
    if (!(str(C85) == str(v85))) { wrong += "num(\"nan\")" + ": " + str(C85) + " / " + str(v85) + "; "; }
    str v86 = to_uppercase("straße éñ abc");
    count++;
    if (!(str(C86) == str(v86))) { wrong += "to_uppercase(\"straße éñ abc\")" + ": " + str(C86) + " / " + str(v86) + "; "; }
    str v87 = to_lowercase("İX ÉA Σ");
    count++;
    if (!(str(C87) == str(v87))) { wrong += "to_lowercase(\"İX ÉA Σ\")" + ": " + str(C87) + " / " + str(v87) + "; "; }
    str v88 = trim("  a b ");
    count++;
    if (!(str(C88) == str(v88))) { wrong += "trim(\"  a b \")" + ": " + str(C88) + " / " + str(v88) + "; "; }
    str v89 = replace("banana", "an", "-");
    count++;
    if (!(str(C89) == str(v89))) { wrong += "replace(\"banana\", \"an\", \"-\")" + ": " + str(C89) + " / " + str(v89) + "; "; }
    str v90 = substring("hello", 2, 4);
    count++;
    if (!(str(C90) == str(v90))) { wrong += "substring(\"hello\", 2, 4)" + ": " + str(C90) + " / " + str(v90) + "; "; }
    str v91 = letter_of(2, "hello");
    count++;
    if (!(str(C91) == str(v91))) { wrong += "letter_of(2, \"hello\")" + ": " + str(C91) + " / " + str(v91) + "; "; }
    str v92 = letter_of(9, "hello");
    count++;
    if (!(str(C92) == str(v92))) { wrong += "letter_of(9, \"hello\")" + ": " + str(C92) + " / " + str(v92) + "; "; }
    str v93 = letter_of(-1, "hello");
    count++;
    if (!(str(C93) == str(v93))) { wrong += "letter_of(-1, \"hello\")" + ": " + str(C93) + " / " + str(v93) + "; "; }
    str v94 = repeat_text("ab", 3);
    count++;
    if (!(str(C94) == str(v94))) { wrong += "repeat_text(\"ab\", 3)" + ": " + str(C94) + " / " + str(v94) + "; "; }
    str v95 = letter_from_code(65);
    count++;
    if (!(str(C95) == str(v95))) { wrong += "letter_from_code(65)" + ": " + str(C95) + " / " + str(v95) + "; "; }
    str v96 = rgb(255, 128, 0);
    count++;
    if (!(str(C96) == str(v96))) { wrong += "rgb(255, 128, 0)" + ": " + str(C96) + " / " + str(v96) + "; "; }
    str v97 = rgb(300, -5, 15.6);
    count++;
    if (!(str(C97) == str(v97))) { wrong += "rgb(300, -5, 15.6)" + ": " + str(C97) + " / " + str(v97) + "; "; }
    str v98 = join(WORDS, "-");
    count++;
    if (!(str(C98) == str(v98))) { wrong += "join(WORDS, \"-\")" + ": " + str(C98) + " / " + str(v98) + "; "; }
    str v99 = join(NUMS, ", ");
    count++;
    if (!(str(C99) == str(v99))) { wrong += "join(NUMS, \", \")" + ": " + str(C99) + " / " + str(v99) + "; "; }
    str v100 = join(slice(NUMS, 1), " ");
    count++;
    if (!(str(C100) == str(v100))) { wrong += "join(slice(NUMS, 1), \" \")" + ": " + str(C100) + " / " + str(v100) + "; "; }
    str v101 = join(split("abc", ""), ".");
    count++;
    if (!(str(C101) == str(v101))) { wrong += "join(split(\"abc\", \"\"), \".\")" + ": " + str(C101) + " / " + str(v101) + "; "; }
    str v102 = WORDS[2];
    count++;
    if (!(str(C102) == str(v102))) { wrong += "WORDS[2]" + ": " + str(C102) + " / " + str(v102) + "; "; }
    str v103 = PETS[0].name;
    count++;
    if (!(str(C103) == str(v103))) { wrong += "PETS[0].name" + ": " + str(C103) + " / " + str(v103) + "; "; }
    str v104 = PETS[length(PETS) - 1].name;
    count++;
    if (!(str(C104) == str(v104))) { wrong += "PETS[length(PETS) - 1].name" + ": " + str(C104) + " / " + str(v104) + "; "; }
    str v105 = str(1 / 3);
    count++;
    if (!(str(C105) == str(v105))) { wrong += "str(1 / 3)" + ": " + str(C105) + " / " + str(v105) + "; "; }
    str v106 = str(1e21);
    count++;
    if (!(str(C106) == str(v106))) { wrong += "str(1e21)" + ": " + str(C106) + " / " + str(v106) + "; "; }
    str v107 = str(1.5e-7);
    count++;
    if (!(str(C107) == str(v107))) { wrong += "str(1.5e-7)" + ": " + str(C107) + " / " + str(v107) + "; "; }
    str v108 = str(-0.000001);
    count++;
    if (!(str(C108) == str(v108))) { wrong += "str(-0.000001)" + ": " + str(C108) + " / " + str(v108) + "; "; }
    str v109 = str(123456789012345680000);
    count++;
    if (!(str(C109) == str(v109))) { wrong += "str(123456789012345680000)" + ": " + str(C109) + " / " + str(v109) + "; "; }
    str v110 = str(0.1 + 0.2);
    count++;
    if (!(str(C110) == str(v110))) { wrong += "str(0.1 + 0.2)" + ": " + str(C110) + " / " + str(v110) + "; "; }
    str v111 = str(2 > 1);
    count++;
    if (!(str(C111) == str(v111))) { wrong += "str(2 > 1)" + ": " + str(C111) + " / " + str(v111) + "; "; }
    str v112 = "a" + str(floor(2.5)) + "b";
    count++;
    if (!(str(C112) == str(v112))) { wrong += "\"a\" + str(floor(2.5)) + \"b\"" + ": " + str(C112) + " / " + str(v112) + "; "; }
    str v113 = str(PETS[0]);
    count++;
    if (!(str(C113) == str(v113))) { wrong += "str(PETS[0])" + ": " + str(C113) + " / " + str(v113) + "; "; }
    str v114 = str(Color[1]);
    count++;
    if (!(str(C114) == str(v114))) { wrong += "str(Color[1])" + ": " + str(C114) + " / " + str(v114) + "; "; }
    str v115 = join(Color, "/");
    count++;
    if (!(str(C115) == str(v115))) { wrong += "join(Color, \"/\")" + ": " + str(C115) + " / " + str(v115) + "; "; }
    str v116 = "😀x";
    count++;
    if (!(str(C116) == str(v116))) { wrong += "\"😀x\"" + ": " + str(C116) + " / " + str(v116) + "; "; }
    str v117 = letter_of(2, "😀x");
    count++;
    if (!(str(C117) == str(v117))) { wrong += "letter_of(2, \"😀x\")" + ": " + str(C117) + " / " + str(v117) + "; "; }
    str v118 = replace("😀x", "x", "y");
    count++;
    if (!(str(C118) == str(v118))) { wrong += "replace(\"😀x\", \"x\", \"y\")" + ": " + str(C118) + " / " + str(v118) + "; "; }
    str v119 = GRID[0][1] == 2 ? "yes" : "no";
    count++;
    if (!(str(C119) == str(v119))) { wrong += "GRID[0][1] == 2 ? \"yes\" : \"no\"" + ": " + str(C119) + " / " + str(v119) + "; "; }
    bool v120 = contains("Hello", "ell");
    count++;
    if (!(str(C120) == str(v120))) { wrong += "contains(\"Hello\", \"ell\")" + ": " + str(C120) + " / " + str(v120) + "; "; }
    bool v121 = contains("Hello", "ELL");
    count++;
    if (!(str(C121) == str(v121))) { wrong += "contains(\"Hello\", \"ELL\")" + ": " + str(C121) + " / " + str(v121) + "; "; }
    bool v122 = contains("Hello", "!");
    count++;
    if (!(str(C122) == str(v122))) { wrong += "contains(\"Hello\", \"!\")" + ": " + str(C122) + " / " + str(v122) + "; "; }
    bool v123 = contains_ignoring_case("Hello", "ELL");
    count++;
    if (!(str(C123) == str(v123))) { wrong += "contains_ignoring_case(\"Hello\", \"ELL\")" + ": " + str(C123) + " / " + str(v123) + "; "; }
    bool v124 = equals_ignoring_case("Abc", "aBC");
    count++;
    if (!(str(C124) == str(v124))) { wrong += "equals_ignoring_case(\"Abc\", \"aBC\")" + ": " + str(C124) + " / " + str(v124) + "; "; }
    bool v125 = equals_ignoring_case("07", "7");
    count++;
    if (!(str(C125) == str(v125))) { wrong += "equals_ignoring_case(\"07\", \"7\")" + ": " + str(C125) + " / " + str(v125) + "; "; }
    bool v126 = comes_before("apple", "Banana");
    count++;
    if (!(str(C126) == str(v126))) { wrong += "comes_before(\"apple\", \"Banana\")" + ": " + str(C126) + " / " + str(v126) + "; "; }
    bool v127 = comes_before("10", "9");
    count++;
    if (!(str(C127) == str(v127))) { wrong += "comes_before(\"10\", \"9\")" + ": " + str(C127) + " / " + str(v127) + "; "; }
    bool v128 = starts_with("hello", "he");
    count++;
    if (!(str(C128) == str(v128))) { wrong += "starts_with(\"hello\", \"he\")" + ": " + str(C128) + " / " + str(v128) + "; "; }
    bool v129 = starts_with("hello", "He");
    count++;
    if (!(str(C129) == str(v129))) { wrong += "starts_with(\"hello\", \"He\")" + ": " + str(C129) + " / " + str(v129) + "; "; }
    bool v130 = ends_with("hello", "llo");
    count++;
    if (!(str(C130) == str(v130))) { wrong += "ends_with(\"hello\", \"llo\")" + ": " + str(C130) + " / " + str(v130) + "; "; }
    bool v131 = ends_with("lo", "hello");
    count++;
    if (!(str(C131) == str(v131))) { wrong += "ends_with(\"lo\", \"hello\")" + ": " + str(C131) + " / " + str(v131) + "; "; }
    bool v132 = is_num("12");
    count++;
    if (!(str(C132) == str(v132))) { wrong += "is_num(\"12\")" + ": " + str(C132) + " / " + str(v132) + "; "; }
    bool v133 = is_num("");
    count++;
    if (!(str(C133) == str(v133))) { wrong += "is_num(\"\")" + ": " + str(C133) + " / " + str(v133) + "; "; }
    bool v134 = is_num(" ");
    count++;
    if (!(str(C134) == str(v134))) { wrong += "is_num(\" \")" + ": " + str(C134) + " / " + str(v134) + "; "; }
    bool v135 = is_num("1e5");
    count++;
    if (!(str(C135) == str(v135))) { wrong += "is_num(\"1e5\")" + ": " + str(C135) + " / " + str(v135) + "; "; }
    bool v136 = is_num("abc");
    count++;
    if (!(str(C136) == str(v136))) { wrong += "is_num(\"abc\")" + ": " + str(C136) + " / " + str(v136) + "; "; }
    bool v137 = is_num("0x10");
    count++;
    if (!(str(C137) == str(v137))) { wrong += "is_num(\"0x10\")" + ": " + str(C137) + " / " + str(v137) + "; "; }
    bool v138 = is_num("Infinity");
    count++;
    if (!(str(C138) == str(v138))) { wrong += "is_num(\"Infinity\")" + ": " + str(C138) + " / " + str(v138) + "; "; }
    bool v139 = is_num("1,5");
    count++;
    if (!(str(C139) == str(v139))) { wrong += "is_num(\"1,5\")" + ": " + str(C139) + " / " + str(v139) + "; "; }
    bool v140 = is_num(" 5 ");
    count++;
    if (!(str(C140) == str(v140))) { wrong += "is_num(\" 5 \")" + ": " + str(C140) + " / " + str(v140) + "; "; }
    bool v141 = is_empty(NUMS);
    count++;
    if (!(str(C141) == str(v141))) { wrong += "is_empty(NUMS)" + ": " + str(C141) + " / " + str(v141) + "; "; }
    bool v142 = is_empty([""]);
    count++;
    if (!(str(C142) == str(v142))) { wrong += "is_empty([\"\"])" + ": " + str(C142) + " / " + str(v142) + "; "; }
    bool v143 = contains(NUMS, 20);
    count++;
    if (!(str(C143) == str(v143))) { wrong += "contains(NUMS, 20)" + ": " + str(C143) + " / " + str(v143) + "; "; }
    bool v144 = contains(WORDS, "A");
    count++;
    if (!(str(C144) == str(v144))) { wrong += "contains(WORDS, \"A\")" + ": " + str(C144) + " / " + str(v144) + "; "; }
    bool v145 = contains(PETS, Pet("rex", 3));
    count++;
    if (!(str(C145) == str(v145))) { wrong += "contains(PETS, Pet(\"rex\", 3))" + ": " + str(C145) + " / " + str(v145) + "; "; }
    bool v146 = PETS[0] == Pet("tom", 7);
    count++;
    if (!(str(C146) == str(v146))) { wrong += "PETS[0] == Pet(\"tom\", 7)" + ": " + str(C146) + " / " + str(v146) + "; "; }
    bool v147 = length(NUMS) == 3 && NUMS[0] == 10;
    count++;
    if (!(str(C147) == str(v147))) { wrong += "length(NUMS) == 3 && NUMS[0] == 10" + ": " + str(C147) + " / " + str(v147) + "; "; }
    bool v148 = Color[0] == Color.red;
    count++;
    if (!(str(C148) == str(v148))) { wrong += "Color[0] == Color.red" + ": " + str(C148) + " / " + str(v148) + "; "; }
    bool v149 = Color.red < Color.blue;
    count++;
    if (!(str(C149) == str(v149))) { wrong += "Color.red < Color.blue" + ": " + str(C149) + " / " + str(v149) + "; "; }
    if (wrong == "") { wrong = "none"; }
}
