// Loads an .sb3 into Scratch's own VM, uses it like a person would, and reports final variable values.
'use strict';
const fs = require('fs');

const VirtualMachine = require('scratch-vm');
// There is no renderer, audio or asset storage here, and the VM warns about that. It turns logging on when loaded.
require('minilog').disable();

const MAX_STEPS = 200000;
const PROMISE_WAIT = 1;

/**
 * `answers` are typed in, one for each question a sprite asks. `actions` are done in order:
 *   flag               click the green flag
 *   key NAME           press and release a key
 *   click SPRITE       click a sprite, or the stage if it is called Stage
 *   steps N            let scripts run for N frames
 *   wait               let scripts run until all of them are done, which also happens at the end
 */
async function runProject(path, answers = [], actions = ['flag']) {
    const vm = new VirtualMachine();
    vm.setTurboMode(true);
    vm.setCompatibilityMode(false);
    vm.runtime.currentStepTime = 1000 / 30;
    await vm.loadProject(fs.readFileSync(path));
    let asked = 0;
    let answered = 0;
    vm.runtime.on('QUESTION', question => { if (question !== null) asked++; });
    let steps = 0;
    const step = async () => {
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
    };
    const isRunning = () => vm.runtime.threads.some(thread => !thread.updateMonitor);
    for (const action of [...actions, 'wait']) {
        const [, verb, what] = action.match(/^(\S+) ?(.*)$/);
        if (verb === 'flag') {
            vm.greenFlag();
        } else if (verb === 'key') {
            for (const isDown of [true, false]) vm.postIOData('keyboard', {key: what, isDown});
        } else if (verb === 'click') {
            const target = vm.runtime.targets.find(t => t.isOriginal && t.getName() === what);
            vm.runtime.startHats(what === 'Stage' ? 'event_whenstageclicked' : 'event_whenthisspriteclicked', null, target);
        } else if (verb === 'steps') {
            // Without turbo mode, every script gets one turn in a frame that draws something.
            vm.setTurboMode(false);
            for (let i = 0; i < Number(what); i++) {
                vm.runtime.redrawRequested = false;
                await step();
            }
            vm.setTurboMode(true);
        } else if (verb === 'wait') {
            while (isRunning()) await step();
        } else {
            throw new Error(`unknown action: ${action}`);
        }
    }
    if (answered < answers.length) throw new Error(`asked only ${answered} questions`);
    const targets = {};
    for (const target of vm.runtime.targets.filter(t => t.isOriginal)) {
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
