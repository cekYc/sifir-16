(function () {
  window.SifirSim = window.SifirSim || {};
  window.SifirSim.StepModules = window.SifirSim.StepModules || {};

  const { Config, State, Audio, Screen } = window.SifirSim;

  let timer = null;

  function stopClock() {
    if (timer) {
      clearInterval(timer);
      timer = null;
    }
    State.data.sandbox.running = false;
  }

  function decode(bits, rom) {
    const op = `${bits[0]}${bits[1]}`;
    const arg = `${bits[2]}${bits[3]}`;
    if (op === '00') return { op, arg, name: 'DUR' };
    if (op === '01') return { op, arg, name: `YAZ "${rom[arg].label}"` };
    if (op === '10') return { op, arg, name: 'TEMİZLE' };
    if (op === '11') return { op, arg, name: 'BAŞA DÖN (LOOP)' };
    return { op, arg, name: 'NOP' };
  }

  function rewind() {
    stopClock();
    const d = State.data.sandbox;
    d.pc = 0;
    d.cursor = 0;
    d.slots = ['00', '00', '00', '00'];
    d.halted = false;
    d.log = 'Başa sarıldı (PC = 000).';
  }

  function tick(api) {
    const d = State.data.sandbox;
    if (d.halted) {
      stopClock();
      return;
    }

    const pc = d.pc;
    const dec = decode(d.program[pc], d.rom);
    const addr = Config.toBinary(pc, 3);

    if (dec.op === '00') {
      d.halted = true;
      d.log = `PC=${addr} → DUR: Program sonlandı.`;
      Audio.playClock();
      stopClock();
    } else if (dec.op === '01') {
      const slot = d.cursor % 4;
      d.slots[slot] = dec.arg;
      d.cursor = (d.cursor + 1) % 4;
      d.log = `PC=${addr} → ${dec.name} (Kutu ${slot}).`;
      Audio.playPulse();
      d.pc = (pc + 1) % d.program.length;
    } else if (dec.op === '10') {
      d.slots = ['00', '00', '00', '00'];
      d.cursor = 0;
      d.log = `PC=${addr} → TEMİZLE: Ekran sıfırlandı.`;
      Audio.playSwitch(false);
      d.pc = (pc + 1) % d.program.length;
    } else if (dec.op === '11') {
      d.pc = 0;
      d.log = `PC=${addr} → BAŞA DÖN: PC = 000 oldu (Döngü!).`;
      Audio.playClock();
    }

    api.refresh();
  }

  function startLoop(api) {
    const d = State.data.sandbox;
    if (d.halted) rewind();
    d.running = true;
    api.refresh();
    tick(api);
    if (!d.halted) {
      timer = setInterval(() => {
        if (State.currentStepId !== 'sandbox') {
          stopClock();
          return;
        }
        tick(api);
      }, d.speedMs);
    }
  }

  window.SifirSim.StepModules.sandbox = {
    cleanup() {
      stopClock();
    },

    render(container, headerTools, api) {
      const d = State.data.sandbox;
      const grid = Screen.buildGridFromSlots(d.slots, d.rom);

      // Presets in header tools
      const presetHiBang = document.createElement('button');
      presetHiBang.type = 'button';
      presetHiBang.className = 'icon-btn';
      presetHiBang.textContent = 'Örnek: "Hi!"';
      presetHiBang.addEventListener('click', () => {
        rewind();
        d.program = [
          [0, 1, 0, 1],
          [0, 1, 1, 0],
          [0, 1, 1, 1],
          [0, 0, 0, 0],
          [0, 0, 0, 0],
          [0, 0, 0, 0],
          [0, 0, 0, 0],
          [0, 0, 0, 0],
        ];
        api.refresh();
      });

      const presetBlink = document.createElement('button');
      presetBlink.type = 'button';
      presetBlink.className = 'icon-btn';
      presetBlink.textContent = 'Örnek: Döngülü "Hi!"';
      presetBlink.addEventListener('click', () => {
        rewind();
        d.program = [
          [0, 1, 0, 1], // H
          [0, 1, 1, 0], // i
          [0, 1, 1, 1], // !
          [1, 0, 0, 0], // TEMIZLE
          [1, 1, 0, 0], // BASA DON
          [0, 0, 0, 0],
          [0, 0, 0, 0],
          [0, 0, 0, 0],
        ];
        api.refresh();
      });

      headerTools.appendChild(presetHiBang);
      headerTools.appendChild(presetBlink);

      // 16x5 Wide Screen (4 character slots)
      const screenEl = Screen.renderScreen({
        rows: 5,
        cols: 16,
        grid,
        wide: true,
        activeSlot: d.halted ? -1 : d.cursor % 4,
        slotLabels: d.slots.map((c, idx) => `Kutu ${idx}: ${d.rom[c].label}`),
        monitorLabel: 'SERBEST LAB · 16×5 GENİŞ EKRAN (4 SEMBOL)',
      });
      container.appendChild(screenEl);

      // Run bar + Clock Speed
      const ctrlPanel = document.createElement('div');
      ctrlPanel.className = 'control-panel';

      const actionBar = document.createElement('div');
      actionBar.className = 'action-bar';

      const btnGroup = document.createElement('div');
      btnGroup.className = 'preset-bar';

      const playBtn = document.createElement('button');
      playBtn.type = 'button';
      playBtn.className = 'primary-btn emerald-btn';
      playBtn.textContent = d.running ? '⏸ Duraklat' : '▶ Çalıştır';
      playBtn.addEventListener('click', () => {
        if (d.running) {
          stopClock();
          api.refresh();
        } else {
          startLoop(api);
        }
      });

      const stepBtn = document.createElement('button');
      stepBtn.type = 'button';
      stepBtn.className = 'primary-btn cyan-btn';
      stepBtn.textContent = '⏱ 1 Adım';
      stepBtn.addEventListener('click', () => {
        stopClock();
        if (d.halted) {
          rewind();
          api.refresh();
          return;
        }
        tick(api);
      });

      const resetBtn = document.createElement('button');
      resetBtn.type = 'button';
      resetBtn.className = 'icon-btn';
      resetBtn.textContent = '↺ Başa Sar';
      resetBtn.addEventListener('click', () => {
        rewind();
        Audio.playSwitch(false);
        api.refresh();
      });

      btnGroup.appendChild(playBtn);
      btnGroup.appendChild(stepBtn);
      btnGroup.appendChild(resetBtn);

      const speedWrap = document.createElement('label');
      speedWrap.className = 'speed-control';
      const hz = (1000 / d.speedMs).toFixed(1);
      speedWrap.innerHTML = `<span>Saat Hızı: <strong>${hz} Hz</strong></span>`;
      const slider = document.createElement('input');
      slider.type = 'range';
      slider.min = '160';
      slider.max = '950';
      slider.step = '50';
      slider.value = String(d.speedMs);
      slider.addEventListener('input', () => {
        d.speedMs = Number(slider.value);
        if (d.running) {
          stopClock();
          startLoop(api);
        } else {
          api.refresh();
        }
      });
      speedWrap.appendChild(slider);

      actionBar.appendChild(btnGroup);
      actionBar.appendChild(speedWrap);
      ctrlPanel.appendChild(actionBar);

      const logBox = document.createElement('div');
      logBox.className = 'cpu-log';
      logBox.innerHTML = `<span class="log-tag">LAB</span><span>${d.log}</span>`;
      ctrlPanel.appendChild(logBox);

      // Split: Left = 8-Line Program Tape, Right = Editable Font ROM
      const split = document.createElement('div');
      split.className = 'sandbox-split';

      // Program Tape
      const tapeBox = document.createElement('div');
      tapeBox.className = 'bus-box emerald-accent';
      tapeBox.innerHTML = `<div class="bus-label emerald"><span>8 SATIRLIK PROGRAM BELLEĞİ</span><span>PC: ${Config.toBinary(d.pc, 3)}</span></div>`;

      const tape = document.createElement('div');
      tape.className = 'program-tape';

      d.program.forEach((bits, rIdx) => {
        const dec = decode(bits, d.rom);
        const row = document.createElement('div');
        row.className = 'tape-row' + (d.pc === rIdx && !d.halted ? ' pc-active' : '');
        row.style.padding = '6px 8px';
        row.style.gap = '6px';

        const addr = document.createElement('span');
        addr.className = 'tape-addr';
        addr.textContent = Config.toBinary(rIdx, 3);

        const opGroup = document.createElement('div');
        opGroup.className = 'tape-group';
        [0, 1].forEach((bi) => {
          const sw = document.createElement('button');
          sw.type = 'button';
          sw.className = 'bit-switch mini emerald' + (bits[bi] ? ' on' : '');
          sw.textContent = String(bits[bi]);
          sw.addEventListener('click', () => {
            stopClock();
            d.program[rIdx][bi] = d.program[rIdx][bi] ? 0 : 1;
            Audio.playSwitch(d.program[rIdx][bi] === 1);
            api.refresh();
          });
          opGroup.appendChild(sw);
        });

        const argGroup = document.createElement('div');
        argGroup.className = 'tape-group';
        [2, 3].forEach((bi) => {
          const sw = document.createElement('button');
          sw.type = 'button';
          sw.className = 'bit-switch mini' + (bits[bi] ? ' on' : '');
          sw.textContent = String(bits[bi]);
          sw.addEventListener('click', () => {
            stopClock();
            d.program[rIdx][bi] = d.program[rIdx][bi] ? 0 : 1;
            Audio.playSwitch(d.program[rIdx][bi] === 1);
            api.refresh();
          });
          argGroup.appendChild(sw);
        });

        const meaning = document.createElement('div');
        meaning.className = 'tape-meaning';
        meaning.style.fontSize = '11px';
        meaning.innerHTML = `<strong>${dec.name}</strong>`;

        row.appendChild(addr);
        row.appendChild(opGroup);
        row.appendChild(argGroup);
        row.appendChild(meaning);
        tape.appendChild(row);
      });

      tapeBox.appendChild(tape);

      // Editable ROM Designer
      const romBox = document.createElement('div');
      romBox.className = 'bus-box amber-accent';
      romBox.innerHTML = `<div class="bus-label amber"><span>DÜZENLENEBİLİR FONT ROM</span><span>Kod: ${d.editingRom}</span></div>`;

      const romSelector = document.createElement('div');
      romSelector.className = 'preset-bar';
      ['00', '01', '10', '11'].forEach((code) => {
        const b = document.createElement('button');
        b.type = 'button';
        b.className = 'icon-btn' + (d.editingRom === code ? ' active' : '');
        b.style.padding = '5px 10px';
        b.textContent = `${code} (${d.rom[code].label})`;
        b.addEventListener('click', () => {
          d.editingRom = code;
          api.refresh();
        });
        romSelector.appendChild(b);
      });

      const editorCenter = document.createElement('div');
      editorCenter.style.display = 'flex';
      editorCenter.style.flexDirection = 'column';
      editorCenter.style.alignItems = 'center';
      editorCenter.style.gap = '10px';
      editorCenter.style.padding = '8px 0';

      const editingEntry = d.rom[d.editingRom];
      const glyphEditor = Screen.renderMiniGlyph(editingEntry.rows, {
        editable: true,
        onToggle(r, c) {
          editingEntry.rows[r][c] = editingEntry.rows[r][c] ? 0 : 1;
          Audio.playSwitch(editingEntry.rows[r][c] === 1);
          api.refresh();
        },
      });

      const editNote = document.createElement('p');
      editNote.className = 'inline-note';
      editNote.style.textAlign = 'center';
      editNote.textContent = `Kod ${d.editingRom} kalıbını değiştirmek için karelere tıkla! Ekrandaki tüm ${d.editingRom} kutuları anında güncellenir.`;

      editorCenter.appendChild(glyphEditor);
      editorCenter.appendChild(editNote);

      romBox.appendChild(romSelector);
      romBox.appendChild(editorCenter);

      split.appendChild(tapeBox);
      split.appendChild(romBox);
      ctrlPanel.appendChild(split);

      // ISA chips
      const isa = document.createElement('div');
      isa.className = 'isa-cheatsheet';
      isa.innerHTML = `
        <span class="isa-chip"><code style="color:var(--signal-emerald)">01</code> <code>XX</code> = YAZ</span>
        <span class="isa-chip"><code style="color:var(--signal-emerald)">10</code> <code>00</code> = TEMİZLE</span>
        <span class="isa-chip"><code style="color:var(--signal-emerald)">11</code> <code>00</code> = BAŞA DÖN (Döngü)</span>
        <span class="isa-chip"><code style="color:var(--signal-emerald)">00</code> <code>00</code> = DUR</span>
      `;
      ctrlPanel.appendChild(isa);

      container.appendChild(ctrlPanel);
    },

    isComplete() {
      return false;
    },

    getGuideStatus() {
      return {
        checklist: [
          {
            text: '"Örnek: Döngülü Hi!" düğmesini dene ve 11 00 (BAŞA DÖN) komutunun nasıl animasyon yarattığını gör.',
            done: true,
          },
          {
            text: 'Sağdaki Font ROM editöründen 11 (!) kodunun piksellerini değiştirip kendi özel sembolünü icat et!',
            done: true,
          },
        ],
        extraHtml: `
          <p class="inline-note" style="margin-top:8px;">
            Artık <strong>Hedef 2 (Mantık Kapıları)</strong> için hazırsın! Bir sonraki aşamada ROM’un ve işlemcinin içini açıp elektriğin nasıl karar verdiğini birlikte kuracağız.
          </p>
        `,
      };
    },
  };
})();
