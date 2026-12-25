// Both wait for the answer of a server, which `vm.js` stands in for.
// expect: requests = speak en-US female hello|speak fr-FR female bonjour|speak fr-FR male 12, first = good day in fr, second = five in zh-cn, joined = <a in ja>, viewer = English
let first = "";
let second = "";
let joined = "";
let viewer = "";

on started {
    set_speech_language("en");
    speak("hello");
    set_speech_language("fr");
    speak("bonjour");
    set_voice("GIANT");
    speak(12);
    first = translate("good day", "fr");
    let language = "zh-cn";
    second = translate("five", language);
    joined = "<" + translate("a", "ja") + ">";
    viewer = viewer_language();
}
