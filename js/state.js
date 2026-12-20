(function () {
  window.SifirSim = window.SifirSim || {};
  const { DEFAULT_ROM, cloneGrid, createEmptyGrid } = window.SifirSim.Config;

  const STORAGE_KEY = 'sifir_sim_v1_progress';

  function cloneRom(romObj) {
    const out = {};
    Object.keys(romObj).forEach((k) => {
      out[k] = {
        code: romObj[k].code,
        label: romObj[k].label,
        symbol: romObj[k].symbol,
        rows: cloneGrid(romObj[k].rows),
      };
    });
    return out;
  }

  function makeInitialStepData() {
    return {
      step1: {
        bit: 0,
        everLit: false,
      },
      step2: {
        bits: [0, 0, 0, 0, 0, 0, 0, 0],
        showHint: false,
      },
      step3: {
        grid: createEmptyGrid(5, 8),
        showHint: false,
        hoveredCell: null,
      },
      step4: {
        addrBits: [0, 0, 0],
        dataBits: [0, 0, 0, 0, 0, 0, 0, 0],
        ram: createEmptyGrid(5, 8),
        showHint: false,
        lastWrittenRow: -1,
        writesCount: 0,
      },
      step5: {
        slotBit: 0,
        codeBits: [0, 1],
        slots: ['00', '00'],
        selectedRom: '01',
        pulsedRom: null,
        lastWrittenSlot: -1,
      },
      step6: {
        program: [
          [0, 0, 0, 0],
          [0, 0, 0, 0],
          [0, 0, 0, 0],
          [0, 0, 0, 0],
        ],
        pc: 0,
        cursor: 0,
        slots: ['00', '00'],
        halted: false,
        running: false,
        ticks: 0,
        log: 'Programı 0 ve 1 ile hazırla, sonra Saat (1 Adım veya Çalıştır) düğmesine bas.',
        lastWrittenSlot: -1,
        everPrintedHi: false,
      },
      sandbox: {
        rom: cloneRom(DEFAULT_ROM),
        editingRom: '11',
        program: [
          [0, 1, 0, 1], // YAZ H
          [0, 1, 1, 0], // YAZ i
          [0, 1, 1, 1], // YAZ !
          [0, 0, 0, 0], // DUR
          [0, 0, 0, 0],
          [0, 0, 0, 0],
          [0, 0, 0, 0],
          [0, 0, 0, 0],
        ],
        pc: 0,
        cursor: 0,
        slots: ['00', '00', '00', '00'],
        halted: false,
        running: false,
        speedMs: 550,
        log: 'Hazır! Programı çalıştırabilir veya kendi sembollerini tasarlayabilirsin.',
      },
    };
  }

  const State = {
    currentStepId: 'step1',
    completedSteps: new Set(),
    soundEnabled: true,
    victoryShown: false,
    data: makeInitialStepData(),

    load() {
      try {
        const raw = localStorage.getItem(STORAGE_KEY);
        if (!raw) return;
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed.completedSteps)) {
          this.completedSteps = new Set(parsed.completedSteps);
        }
        if (typeof parsed.soundEnabled === 'boolean') {
          this.soundEnabled = parsed.soundEnabled;
        }
        if (typeof parsed.victoryShown === 'boolean') {
          this.victoryShown = parsed.victoryShown;
        }
      } catch (_) {
        // Ignore storage errors
      }
    },

    save() {
      try {
        localStorage.setItem(
          STORAGE_KEY,
          JSON.stringify({
            completedSteps: Array.from(this.completedSteps),
            soundEnabled: this.soundEnabled,
            victoryShown: this.victoryShown,
          })
        );
      } catch (_) {
        // Ignore storage errors
      }
    },

    resetStep(stepId) {
      const fresh = makeInitialStepData();
      if (fresh[stepId]) {
        this.data[stepId] = fresh[stepId];
      }
    },

    markCompleted(stepId) {
      if (stepId === 'sandbox') return false;
      const wasDone = this.completedSteps.has(stepId);
      if (!wasDone) {
        this.completedSteps.add(stepId);
        this.save();
        return true;
      }
      return false;
    },
  };

  window.SifirSim.State = State;
})();
