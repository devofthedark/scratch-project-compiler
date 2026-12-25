// Loads an .sb3 into Scratch's own VM, uses it like a person would, and reports final variable values.
'use strict';
const fs = require('fs');

// What the blocks for speech and translating ask their servers for. Nothing here uses the network.
const requests = [];
global.fetch = async address => {
    const url = new URL(address);
    const text = url.searchParams.get('text');
    if (url.pathname.endsWith('/synth')) {
        requests.push(`speak ${url.searchParams.get('locale')} ${url.searchParams.get('gender')} ${text}`);
        return {status: 200, arrayBuffer: async () => new ArrayBuffer(8)};
    }
    if (url.pathname.endsWith('/translate')) {
        const result = `${text} in ${url.searchParams.get('language')}`;
        return {status: 200, text: async () => JSON.stringify({result})};
    }
    throw new Error(`unexpected request: ${address}`);
};

const VirtualMachine = require('scratch-vm');
const {ScratchStorage} = require('scratch-storage');
// There is no renderer here, and the VM warns about that. It turns logging on when loaded.
require('minilog').disable();
// Extensions look for translations of their names.
require('format-message').setup({missingTranslation: 'ignore'});

// Only needed by the requests, and other parts of the VM behave differently if it is there when they load.
global.window = {AbortController};

const MAX_STEPS = 200000;
const PROMISE_WAIT = 1;

const gain = () => ({
    gain: {setValueAtTime: () => {}, linearRampToValueAtTime: () => {}},
    connect: () => {}
});

/** Plays one sound of an extension, which is over right away. */
function player() {
    const stopped = (event, done) => setImmediate(done);
    return {
        take: player,
        play: () => {},
        connect: () => {},
        setPlaybackRate: () => {},
        on: stopped,
        once: stopped,
        outputNode: {playbackRate: {}, stop: () => {}}
    };
}

/**
 * Adds what the blocks of extensions are given to `log`. The ones for video get their values from `video`, because
 * finding motion needs a renderer.
 */
function watchExtensions(runtime, log, video) {
    const blocks = runtime._primitives;
    for (const [opcode, name, what] of [['playNoteForBeats', 'note', 'NOTE'], ['playDrumForBeats', 'drum', 'DRUM']]) {
        const play = blocks[`music_${opcode}`];
        if (!play) continue;
        blocks[`music_${opcode}`] = (args, util) => {
            // It runs again and again until its time is over.
            if (!util.stackFrame.timer) log.push(`${name} ${args[what]} ${args.BEATS}`);
            return play(args, util);
        };
    }
    if (!blocks.videoSensing_videoOn) return;
    blocks.videoSensing_whenMotionGreaterThan = args => video.motion > Number(args.REFERENCE);
    blocks.videoSensing_videoOn = args => `${args.ATTRIBUTE} of ${args.SUBJECT}`;
    for (const [opcode, key] of [['videoToggle', 'VIDEO_STATE'], ['setVideoTransparency', 'TRANSPARENCY']]) {
        blocks[`videoSensing_${opcode}`] = args => { log.push(`${opcode} ${args[key]}`); };
    }
}

/**
 * Stands in for Scratch's audio engine, which needs a browser. Each sound takes a few turns to play. `log` gets the
 * name of a sound when it starts, and `/name` when it is over.
 */
function audioEngine(log) {
    let count = 0;
    return {
        loudness: 0,
        currentTime: 0,
        audioContext: {currentTime: 0, createGain: gain},
        getInputNode: () => null,
        createEffectChain: () => ({set: () => {}}),
        getLoudness() { return this.loudness; },
        decodeSoundPlayer: async sound => {
            if (!sound.data || sound.data.length === 0) throw new Error(`${sound.name} has no data`);
            return {
                ...player(),
                id: ++count,
                name: sound.name,
                buffer: {sampleRate: 48000, length: sound.data.length}
            };
        },
        createBank: () => {
            const players = {};
            return {
                addSoundPlayer: player => { players[player.id] = player; },
                playSound: async (target, id) => {
                    log.push(players[id].name);
                    for (let i = 0; i < 5; i++) await new Promise(resolve => setImmediate(resolve));
                    log.push(`/${players[id].name}`);
                },
                setEffects: () => {},
                stopAllSounds: () => {},
                stop: () => {}
            };
        }
    };
}

/** What a sprite's pen is set to. Drawing needs a browser. */
function penState(state) {
    if (!state) return 'unused';
    const {penDown, penAttributes, color, saturation, brightness, transparency} = state;
    const numbers = [penAttributes.diameter, color, saturation, brightness, transparency].map(n => Math.round(n));
    return [penDown ? 'down' : 'up', ...numbers].join(' ');
}

/**
 * `answers` are typed in, one for each question a sprite asks. `actions` are done in order:
 *   flag               click the green flag
 *   key NAME           press and release a key
 *   hold NAME          press a key, let scripts run for a few frames, and release it
 *   click SPRITE       click a sprite, or the stage if it is called Stage
 *   timer N            make the timer show N seconds, and let scripts run for a frame
 *   loudness N         make the microphone hear a sound this loud, and let scripts run for a frame
 *   motion N           make the camera see this much motion, and let scripts run for a frame
 *   slide NAME N       move the slider of a variable
 *   steps N            let scripts run for N frames
 *   cloud NAME N       change a cloud variable, as someone else who uses the project would
 *   wait               let scripts run until all of them are done, which also happens at the end
 */
async function runProject(path, answers = [], actions = ['flag']) {
    const vm = new VirtualMachine();
    vm.setTurboMode(true);
    vm.setCompatibilityMode(false);
    vm.runtime.currentStepTime = 1000 / 30;
    const played = [];
    vm.attachStorage(new ScratchStorage());
    vm.attachAudioEngine(audioEngine(played));
    await vm.loadProject(fs.readFileSync(path));
    const video = {motion: 0};
    requests.length = 0;
    watchExtensions(vm.runtime, played, video);
    const cloud = [];
    vm.setCloudProvider({updateVariable: (name, value) => cloud.push(`${name} ${value}`), requestCloseConnection() {}});
    let asked = 0;
    let answered = 0;
    vm.runtime.on('QUESTION', question => { if (question !== null) asked++; });
    let steps = 0;
    const step = async () => {
        if (++steps > MAX_STEPS) throw new Error(`still running after ${MAX_STEPS} steps`);
        try {
            vm.runtime._step();
        } catch (error) {
            // The first turn of this block fails if it starts a script, because Scratch then looks for its notes in that
            // script. A browser goes on with the next frame, where the block finds them.
            if (!/reading 'length'/.test(error.message) || !/switchBackdropAndWait/.test(error.stack)) throw error;
        }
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
        } else if (verb === 'hold') {
            vm.postIOData('keyboard', {key: what, isDown: true});
            for (let i = 0; i < 4; i++) {
                // The blocks for the Makey Makey count these in real time.
                await new Promise(resolve => setTimeout(resolve, 20));
                await step();
            }
            vm.postIOData('keyboard', {key: what, isDown: false});
        } else if (verb === 'click') {
            const target = vm.runtime.targets.find(t => t.isOriginal && t.getName() === what);
            vm.runtime.startHats(what === 'Stage' ? 'event_whenstageclicked' : 'event_whenthisspriteclicked', null, target);
        } else if (verb === 'timer') {
            const {clock} = vm.runtime.ioDevices;
            clock._projectTimer.startTime -= (Number(what) - clock.projectTimer()) * 1000;
            await step();
        } else if (verb === 'loudness') {
            vm.runtime.audioEngine.loudness = Number(what);
            await step();
        } else if (verb === 'slide') {
            const [name, value] = what.split(' ');
            const slider = vm.runtime.getMonitorState().valueSeq().find(monitor => monitor.params.VARIABLE === name);
            if (!slider || slider.mode !== 'slider' || !slider.visible) throw new Error(`there is no slider for ${name}`);
            vm.setVariableValue(slider.targetId || vm.runtime.getTargetForStage().id, slider.id, Number(value));
        } else if (verb === 'motion') {
            video.motion = Number(what);
            await step();
        } else if (verb === 'steps') {
            // Without turbo mode, every script gets one turn in a frame that draws something.
            vm.setTurboMode(false);
            for (let i = 0; i < Number(what); i++) {
                vm.runtime.redrawRequested = false;
                await step();
            }
            vm.setTurboMode(true);
        } else if (verb === 'cloud') {
            const [name, value] = what.split(' ');
            vm.postIOData('cloud', {varUpdate: {name: `☁ ${name}`, value}});
        } else if (verb === 'wait') {
            while (isRunning()) await step();
        } else {
            throw new Error(`unknown action: ${action}`);
        }
    }
    // Scratch only updates the displays on the stage while the project is running.
    if (vm.runtime.getMonitorState().some(monitor => monitor.visible)) await step();
    if (answered < answers.length) throw new Error(`asked only ${answered} questions`);
    const targets = {};
    for (const target of vm.runtime.targets.filter(t => t.isOriginal)) {
        const variables = {};
        const lists = {};
        for (const v of Object.values(target.variables)) (v.type === 'list' ? lists : variables)[v.name] = v.value;
        const {x, y} = target;
        const pen = penState(target.getCustomState('Scratch.pen'));
        targets[target.isStage ? 'Stage' : target.getName()] = {variables, lists, x, y, pen};
    }
    targets.Stage.lists.played = played;
    targets.Stage.lists.cloud = cloud;
    targets.Stage.lists.requests = [...requests];
    targets.Stage.lists.displays = vm.runtime.getMonitorState().valueSeq().toArray()
        .map(({params, mode, x, y, width, height, sliderMin, sliderMax, isDiscrete}) => {
            const name = params.VARIABLE || params.LIST;
            const more = {slider: [sliderMin, sliderMax, isDiscrete ? 'whole' : 'any'], list: [width, height]}[mode] || [];
            return [name, mode, x, y, ...more].join(' ');
        })
        .sort();
    targets.Stage.lists.shown = vm.runtime.getMonitorState().valueSeq().toArray().filter(monitor => monitor.visible)
        .map(({params, spriteName, value}) => [spriteName, params.VARIABLE || params.LIST].filter(Boolean).join(': ') +
            ` ${Array.isArray(value) ? `[${value.join(' ')}]` : value}`)
        .sort();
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
