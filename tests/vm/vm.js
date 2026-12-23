// Loads an .sb3 into Scratch's own VM, presses the green flag, and reports final variable values.
'use strict';
const fs = require('fs');

const VirtualMachine = require('scratch-vm');
// There is no renderer, audio or asset storage here, and the VM warns about that. It turns logging on when loaded.
require('minilog').disable();

const MAX_STEPS = 200000;
const PROMISE_WAIT = 1;

/** `answers` are typed in, one for each question a sprite asks. */
async function runProject(path, answers = []) {
    const vm = new VirtualMachine();
    vm.setTurboMode(true);
    vm.setCompatibilityMode(false);
    vm.runtime.currentStepTime = 1000 / 30;
    await vm.loadProject(fs.readFileSync(path));
    let asked = 0;
    let answered = 0;
    vm.runtime.on('QUESTION', question => { if (question !== null) asked++; });
    vm.greenFlag();
    let steps = 0;
    while (vm.runtime.threads.length > 0) {
        if (++steps > MAX_STEPS) throw new Error(`still running after ${MAX_STEPS} steps`);
        vm.runtime._step();
        if (vm.runtime.threads.some(thread => thread.status === PROMISE_WAIT)) {
            // Some blocks finish outside the step, such as the ones for the volume.
            await new Promise(resolve => setImmediate(resolve));
        }
        if (asked > answered) {
            if (answered === answers.length) throw new Error('asked more questions than there are answers');
            vm.runtime.emit('ANSWER', answers[answered++]);
            // Scratch continues the script from a promise.
            await new Promise(resolve => setImmediate(resolve));
        }
    }
    if (answered < answers.length) throw new Error(`asked only ${answered} questions`);
    const targets = {};
    for (const target of vm.runtime.targets) {
        const variables = {};
        const lists = {};
        for (const v of Object.values(target.variables)) (v.type === 'list' ? lists : variables)[v.name] = v.value;
        const {x, y} = target;
        targets[target.isStage ? 'Stage' : target.getName()] = {variables, lists, x, y};
    }
    vm.quit();
    return targets;
}

module.exports = {runProject};

if (require.main === module) {
    runProject(process.argv[2]).then(
        r => { console.log(JSON.stringify(r)); process.exit(0); },
        e => { console.error(typeof e === 'string' ? e : (e.stack || JSON.stringify(e))); process.exit(1); }
    );
}
