// Loads an .sb3 into Scratch's own VM, presses the green flag, and reports final variable values.
'use strict';
const fs = require('fs');

// scratch-vm logs through minilog; projects here have no renderer or audio, so its warnings are expected.
require('minilog').disable();
const VirtualMachine = require('scratch-vm');

const MAX_STEPS = 200000;

async function runProject(path) {
    const vm = new VirtualMachine();
    vm.setTurboMode(true);
    vm.setCompatibilityMode(false);
    vm.runtime.currentStepTime = 1000 / 30;
    await vm.loadProject(fs.readFileSync(path));
    vm.greenFlag();
    let steps = 0;
    while (vm.runtime.threads.length > 0) {
        if (++steps > MAX_STEPS) throw new Error(`still running after ${MAX_STEPS} steps`);
        vm.runtime._step();
    }
    const targets = {};
    for (const target of vm.runtime.targets) {
        const variables = {};
        for (const v of Object.values(target.variables)) variables[v.name] = v.value;
        targets[target.isStage ? 'Stage' : target.getName()] = {
            variables, x: target.x, y: target.y, size: target.size, blocks: Object.keys(target.blocks._blocks).length
        };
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
