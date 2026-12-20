(function () {
  window.SifirSim = window.SifirSim || {};
  window.SifirSim.StepModules = window.SifirSim.StepModules || {};

  const { Config, State, Audio, Screen } = window.SifirSim;
  const ROM = Config.DEFAULT_ROM;

  let clockTimer = null;

  function decodeInstruction(bits) {
    const op = `${bits[0]}${bits[1]}`;
    const arg = `${bits[2]}${bits[3]}`;
    if (op === '00') {
      return { op, arg, name: 'DUR (HALT)', detail: 'Makineyi durdur' };
    }
    if (op === '01') {
      const sym = ROM[arg] ? ROM[arg].label : '?';
      return { op, arg, name: `YAZ "${sym}"`, detail: `ROM[${arg}] sembolünü imlece çiz` };
    }
    if (op === '10') {
      return { op, arg, name: 'TEMİZLE', detail: 'Ekranı sil, imleci başa (0) al' };
    }
    return { op, arg, name: 'BOŞ (NOP)', detail: 'Hiçbir şey yapma, sonraki satıra geç' };
  }

  function stopAutoClock() {
    if (clockTimer) {
      clearInterval(clockTimer);
      clockTimer = null;
    }
    State.data.step6.running = false;
  }

  function resetMachine(keepProgram) {
    stopAutoClock();
    const d = State.data.step6;
    d.pc = 0;
    d.cursor = 0;
    d.slots = ['00', '00'];
    d.halted = false;
    d.ticks = 0;
    d.lastWrittenSlot = -1;
    d.log = 'Makine başa sarıldı (PC = 00). Programın hazır!';
    if (!keepProgram) {
      d.program = [
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
      ];
    }
  }

  function stepClock(api) {
    const d = State.data.step6;
    if (d.halted) {
      stopAutoClock();
      return;
    }

    const pc = d.pc;
    const instrBits = d.program[pc];
    const dec = decodeInstruction(instrBits);
    const addrBin = Config.toBinary(pc, 2);

    d.ticks++;

    if (dec.op === '00') {
      d.halted = true;
      d.log = `[Saat #${d.ticks}] PC=${addrBin} → 00 00 (DUR): Program başarıyla sonlandı.`;
      Audio.playClock();
      stopAutoClock();
    } else if (dec.op === '01') {
      const targetSlot = d.cursor % 2;
      d.slots[targetSlot] = dec.arg;
      d.lastWrittenSlot = targetSlot;
      d.cursor = (d.cursor + 1) % 2;
      d.log = `[Saat #${d.ticks}] PC=${addrBin} → 01 ${dec.arg} (${dec.name}): Kutu ${targetSlot} çizildi, imleç → ${d.cursor}.`;
      Audio.playPulse();
      if (pc + 1 >= d.program.length) {
        d.halted = true;
        stopAutoClock();
      } else {
        d.pc = pc + 1;
      }
    } else if (dec.op === '10') {
      d.slots = ['00', '00'];
      d.cursor = 0;
      d.log = `[Saat #${d.ticks}] PC=${addrBin} → 10 ${dec.arg} (TEMİZLE): Ekran temizlendi, imleç = 0.`;
      Audio.playSwitch(false);
      if (pc + 1 >= d.program.length) {
        d.halted = true;
        stopAutoClock();
      } else {
        d.pc = pc + 1;
      }
    } else {
      d.log = `[Saat #${d.ticks}] PC=${addrBin} → ${dec.op} ${dec.arg} (BOŞ): Sonraki satıra geçildi.`;
      Audio.playClock();
      if (pc + 1 >= d.program.length) {
        d.halted = true;
        stopAutoClock();
      } else {
        d.pc = pc + 1;
      }
    }

    if (d.slots[0] === '01' && d.slots[1] === '10') {
      d.everPrintedHi = true;
    }

    api.refresh();
  }

  window.SifirSim.StepModules.step6 = {
    cleanup() {
      stopAutoClock();
    },

    render(container, headerTools, api) {
      const d = State.data.step6;
      const grid = Screen.buildGridFromSlots(d.slots, ROM);

      // Header quick reset screen button
      const rewindBtn = document.createElement('button');
      rewindBtn.type = 'button';
      rewindBtn.className = 'icon-btn ghost';
      rewindBtn.textContent = '↺ Makineyi Başa Sar (Programı Koru)';
      rewindBtn.addEventListener('click', () => {
        resetMachine(true);
        Audio.playSwitch(false);
        api.refresh();
      });
      headerTools.appendChild(rewindBtn);

      // 8x5 Screen with cursor highlight
      const screenEl = Screen.renderScreen({
        rows: 5,
        cols: 8,
        grid,
        activeSlot: d.halted ? -1 : d.cursor % 2,
        pulsedSlot: d.lastWrittenSlot,
        slotLabels: [
          `Kutu 0: ${ROM[d.slots[0]].label}`,
          `Kutu 1: ${ROM[d.slots[1]].label}`,
        ],
        monitorLabel: 'SİMSİYAH EKRAN · OTOMATİK İŞLEMCİ ÇIKTISI',
      });
      container.appendChild(screenEl);

      if (d.lastWrittenSlot !== -1) d.lastWrittenSlot = -1;

      // CPU Control Panel
      const panel = document.createElement('div');
      panel.className = 'control-panel';

      // Registers bar
      const regs = document.createElement('div');
      regs.className = 'cpu-registers';
      regs.innerHTML = `
        <div class="reg-card">
          <span class="reg-label">PROGRAM SAYACI (PC)</span>
          <span class="reg-value emerald">${Config.toBinary(d.pc, 2)} <span style="font-size:11px;color:var(--text-muted);font-weight:500;">(Satır ${d.pc})</span></span>
        </div>
        <div class="reg-card">
          <span class="reg-label">EKRAN İMLECİ</span>
          <span class="reg-value cyan">${d.cursor % 2} <span style="font-size:11px;color:var(--text-muted);font-weight:500;">(${d.cursor % 2 === 0 ? 'Sol Kutu' : 'Sağ Kutu'})</span></span>
        </div>
        <div class="reg-card">
          <span class="reg-label">MAKİNE DURUMU</span>
          <span class="reg-value ${d.halted ? 'amber' : d.running ? 'emerald' : ''}">${d.halted ? 'DURDU (HALT)' : d.running ? 'ÇALIŞIYOR ●' : 'HAZIR'}</span>
        </div>
      `;
      panel.appendChild(regs);

      // Clock & Run Action Bar
      const runBar = document.createElement('div');
      runBar.className = 'action-bar';

      const leftBtns = document.createElement('div');
      leftBtns.style.display = 'flex';
      leftBtns.style.gap = '8px';
      leftBtns.style.flexWrap = 'wrap';

      const playBtn = document.createElement('button');
      playBtn.type = 'button';
      playBtn.className = 'primary-btn emerald-btn';
      playBtn.textContent = d.running ? '⏸ DURAKLAT' : '▶ ÇALIŞTIR (Otomatik Saat)';
      playBtn.addEventListener('click', () => {
        if (d.running) {
          stopAutoClock();
          api.refresh();
          return;
        }
        if (d.halted) {
          resetMachine(true);
        }
        d.running = true;
        api.refresh();
        stepClock(api);
        if (!d.halted) {
          clockTimer = setInterval(() => {
            if (State.currentStepId !== 'step6') {
              stopAutoClock();
              return;
            }
            stepClock(api);
          }, 700);
        }
      });

      const stepBtn = document.createElement('button');
      stepBtn.type = 'button';
      stepBtn.className = 'primary-btn cyan-btn';
      stepBtn.textContent = '⏱ 1 ADIM (Tek Saat Darbesi)';
      stepBtn.addEventListener('click', () => {
        stopAutoClock();
        if (d.halted) {
          resetMachine(true);
          api.refresh();
          return;
        }
        stepClock(api);
      });

      leftBtns.appendChild(playBtn);
      leftBtns.appendChild(stepBtn);

      const resetBtn = document.createElement('button');
      resetBtn.type = 'button';
      resetBtn.className = 'icon-btn';
      resetBtn.textContent = '↺ Başa Sar';
      resetBtn.addEventListener('click', () => {
        resetMachine(true);
        Audio.playSwitch(false);
        api.refresh();
      });

      runBar.appendChild(leftBtns);
      runBar.appendChild(resetBtn);
      panel.appendChild(runBar);

      // Live Fetch-Decode-Execute Log
      const logBox = document.createElement('div');
      logBox.className = 'cpu-log';
      logBox.innerHTML = `<span class="log-tag">SAAT GÜNLÜĞÜ</span><span>${d.log}</span>`;
      panel.appendChild(logBox);

      // Program Tape (4 lines x 4 bits)
      const tapeHead = document.createElement('div');
      tapeHead.className = 'panel-header';
      tapeHead.innerHTML = `
        <span class="panel-title">PROGRAM BELLEĞİ (4 SATIR × 4 BİT MAKİNE KODU)</span>
        <span class="panel-status">[<span style="color:var(--signal-emerald)">2 Bit İşlem</span>] + [<span style="color:var(--light-amber)">2 Bit Sembol</span>]</span>
      `;
      panel.appendChild(tapeHead);

      const tape = document.createElement('div');
      tape.className = 'program-tape';

      d.program.forEach((bits, rowIdx) => {
        const dec = decodeInstruction(bits);
        const row = document.createElement('div');
        row.className = 'tape-row' + (d.pc === rowIdx && !d.halted ? ' pc-active' : '');

        const addr = document.createElement('span');
        addr.className = 'tape-addr';
        addr.innerHTML = `${d.pc === rowIdx && !d.halted ? '▶' : '&nbsp;'} ${Config.toBinary(rowIdx, 2)}`;

        // Opcode group (2 emerald bits)
        const opGroup = document.createElement('div');
        opGroup.className = 'tape-group';
        [0, 1].forEach((bitIdx) => {
          const sw = document.createElement('button');
          sw.type = 'button';
          sw.className = 'bit-switch compact emerald' + (bits[bitIdx] ? ' on' : '');
          sw.textContent = String(bits[bitIdx]);
          sw.title = 'İşlem Kodu (Opcode) biti';
          sw.addEventListener('click', () => {
            stopAutoClock();
            d.program[rowIdx][bitIdx] = d.program[rowIdx][bitIdx] ? 0 : 1;
            if (d.halted) {
              d.halted = false;
              d.pc = 0;
            }
            Audio.playSwitch(d.program[rowIdx][bitIdx] === 1);
            api.refresh();
          });
          opGroup.appendChild(sw);
        });

        // Operand group (2 amber bits)
        const argGroup = document.createElement('div');
        argGroup.className = 'tape-group';
        [2, 3].forEach((bitIdx) => {
          const sw = document.createElement('button');
          sw.type = 'button';
          sw.className = 'bit-switch compact' + (bits[bitIdx] ? ' on' : '');
          sw.textContent = String(bits[bitIdx]);
          sw.title = 'Sembol Kodu (Veri) biti';
          sw.addEventListener('click', () => {
            stopAutoClock();
            d.program[rowIdx][bitIdx] = d.program[rowIdx][bitIdx] ? 0 : 1;
            if (d.halted) {
              d.halted = false;
              d.pc = 0;
            }
            Audio.playSwitch(d.program[rowIdx][bitIdx] === 1);
            api.refresh();
          });
          argGroup.appendChild(sw);
        });

        const meaning = document.createElement('div');
        meaning.className = 'tape-meaning';
        meaning.innerHTML = `<strong>${dec.name}</strong>`;

        row.appendChild(addr);
        row.appendChild(opGroup);
        row.appendChild(argGroup);
        row.appendChild(meaning);
        tape.appendChild(row);
      });

      panel.appendChild(tape);

      // ISA Cheat Sheet
      const isa = document.createElement('div');
      isa.className = 'isa-cheatsheet';
      isa.innerHTML = `
        <span class="isa-chip"><code style="color:var(--signal-emerald)">01</code> <code>01</code> = YAZ H</span>
        <span class="isa-chip"><code style="color:var(--signal-emerald)">01</code> <code>10</code> = YAZ i</span>
        <span class="isa-chip"><code style="color:var(--signal-emerald)">01</code> <code>11</code> = YAZ !</span>
        <span class="isa-chip"><code style="color:var(--signal-emerald)">10</code> <code>00</code> = TEMİZLE</span>
        <span class="isa-chip"><code style="color:var(--signal-emerald)">00</code> <code>00</code> = DUR</span>
      `;
      panel.appendChild(isa);

      container.appendChild(panel);
    },

    isComplete() {
      const d = State.data.step6;
      return d.everPrintedHi && d.slots[0] === '01' && d.slots[1] === '10' && d.halted;
    },

    getGuideStatus() {
      const d = State.data.step6;
      const line0Ok = d.program[0].join('') === '0101';
      const line1Ok = d.program[1].join('') === '0110';
      const line2Ok = d.program[2].join('') === '0000';
      const ranHi = d.everPrintedHi && d.slots[0] === '01' && d.slots[1] === '10' && d.halted;

      return {
        checklist: [
          {
            text: 'Satır 00 → 01 01 (YAZ "H") komutunu gir.',
            done: line0Ok,
          },
          {
            text: 'Satır 01 → 01 10 (YAZ "i") komutunu gir.',
            done: line1Ok,
          },
          {
            text: 'Satır 10 → 00 00 (DUR) olarak kalsın; "ÇALIŞTIR" veya "1 ADIM" ile makineyi koştur!',
            done: line2Ok && ranHi,
          },
        ],
        extraHtml: `
          <table class="code-table">
            <thead>
              <tr><th>Adres</th><th>İşlem</th><th>Veri</th><th>Anlamı</th></tr>
            </thead>
            <tbody>
              <tr class="${line0Ok ? 'row-done' : ''}">
                <td class="mono-cyan">00</td>
                <td style="color:var(--signal-emerald)">01</td>
                <td class="mono-hi">01</td>
                <td>YAZ "H"</td>
              </tr>
              <tr class="${line1Ok ? 'row-done' : ''}">
                <td class="mono-cyan">01</td>
                <td style="color:var(--signal-emerald)">01</td>
                <td class="mono-hi">10</td>
                <td>YAZ "i"</td>
              </tr>
              <tr class="${line2Ok ? 'row-done' : ''}">
                <td class="mono-cyan">10</td>
                <td style="color:var(--signal-emerald)">00</td>
                <td class="mono-hi">00</td>
                <td>DUR</td>
              </tr>
            </tbody>
          </table>
        `,
      };
    },
  };
})();
