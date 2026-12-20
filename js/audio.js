(function () {
  window.SifirSim = window.SifirSim || {};

  let ctx = null;

  function getContext() {
    if (!window.SifirSim.State || !window.SifirSim.State.soundEnabled) return null;
    try {
      if (!ctx) {
        const AudioCtx = window.AudioContext || window.webkitAudioContext;
        if (!AudioCtx) return null;
        ctx = new AudioCtx();
      }
      if (ctx.state === 'suspended') {
        ctx.resume();
      }
      return ctx;
    } catch (_) {
      return null;
    }
  }

  function tone(freq, duration, type, gainVal, delay) {
    const audio = getContext();
    if (!audio) return;
    const now = audio.currentTime + (delay || 0);
    const osc = audio.createOscillator();
    const gain = audio.createGain();
    osc.type = type || 'sine';
    osc.frequency.setValueAtTime(freq, now);

    gain.gain.setValueAtTime(0.0001, now);
    gain.gain.exponentialRampToValueAtTime(gainVal || 0.05, now + 0.008);
    gain.gain.exponentialRampToValueAtTime(0.0001, now + duration);

    osc.connect(gain);
    gain.connect(audio.destination);
    osc.start(now);
    osc.stop(now + duration + 0.02);
  }

  const AudioEngine = {
    playSwitch(isOn) {
      tone(isOn ? 520 : 280, 0.055, 'triangle', 0.045, 0);
    },
    playPulse() {
      tone(440, 0.07, 'sine', 0.04, 0);
      tone(660, 0.09, 'sine', 0.035, 0.04);
    },
    playClock() {
      tone(740, 0.04, 'square', 0.022, 0);
    },
    playError() {
      tone(190, 0.14, 'sawtooth', 0.03, 0);
    },
    playSuccess() {
      tone(523.25, 0.12, 'sine', 0.045, 0);
      tone(659.25, 0.14, 'sine', 0.045, 0.08);
      tone(783.99, 0.22, 'triangle', 0.05, 0.16);
    },
    playVictory() {
      tone(523.25, 0.14, 'sine', 0.05, 0);
      tone(659.25, 0.14, 'sine', 0.05, 0.09);
      tone(783.99, 0.16, 'sine', 0.05, 0.18);
      tone(1046.5, 0.35, 'triangle', 0.055, 0.27);
    },
  };

  window.SifirSim.Audio = AudioEngine;
})();
