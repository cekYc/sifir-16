(function () {
  window.SifirSim = window.SifirSim || {};
  window.SifirSim.StepModules = window.SifirSim.StepModules || {};

  const { Config, State, Audio, Screen } = window.SifirSim;
  const TARGET_ROW = Config.TARGET_HI_ROWS[0]; // [1,0,1,0,0,1,0,0]

  window.SifirSim.StepModules.step2 = {
    render(container, headerTools, api) {
      const d = State.data.step2;

      // Hint toggle in header
      const hintBtn = document.createElement('button');
      hintBtn.type = 'button';
      hintBtn.className = 'icon-btn' + (d.showHint ? ' active' : '');
      hintBtn.textContent = d.showHint ? '◈ Hedef İpucu Açık' : '◇ Hedef İpucunu Göster';
      hintBtn.addEventListener('click', () => {
        d.showHint = !d.showHint;
        api.refresh();
      });
      headerTools.appendChild(hintBtn);

      // 8x1 Pitch-black screen
      const screenEl = Screen.renderScreen({
        rows: 1,
        cols: 8,
        grid: [d.bits],
        showHint: d.showHint,
        targetGrid: [TARGET_ROW],
        monitorLabel: 'SİMSİYAH EKRAN · 1 SATIR (8 PİKSEL)',
      });
      container.appendChild(screenEl);

      // 8 parallel animated SVG wires
      const wireBridge = document.createElement('div');
      wireBridge.className = 'wire-bridge';
      const wireLines = d.bits
        .map((b, i) => {
          const xTop = 104 + i * 27.4;
          const xBot = 46 + i * 44;
          return `<path d="M ${xBot} 54 C ${xBot} 28, ${xTop} 26, ${xTop} 0" class="wire-path ${b ? 'on' : ''}" />`;
        })
        .join('');
      wireBridge.innerHTML = `
        <svg class="wire-svg" viewBox="0 0 400 54" preserveAspectRatio="none">
          ${wireLines}
        </svg>
      `;
      container.appendChild(wireBridge);

      // 8-bit switch panel
      const panel = document.createElement('div');
      panel.className = 'control-panel';

      const currentStr = d.bits.join('');
      const matchCount = d.bits.reduce((acc, b, i) => acc + (b === TARGET_ROW[i] ? 1 : 0), 0);

      panel.innerHTML = `
        <div class="panel-header">
          <span class="panel-title">8 ADET ANAHTAR (1 BAYT = 8 BİT)</span>
          <span class="panel-status">Anlık Bayt: <strong>${currentStr.slice(0, 4)} ${currentStr.slice(4)}</strong> · Eşleşme ${matchCount}/8</span>
        </div>
      `;

      const row = document.createElement('div');
      row.className = 'switch-row-8';

      d.bits.forEach((b, idx) => {
        const col = document.createElement('div');
        col.className = 'switch-col';

        const lbl = document.createElement('span');
        lbl.className = 'switch-label';
        lbl.textContent = `B${idx}`;

        const sw = document.createElement('button');
        sw.type = 'button';
        sw.className = 'bit-switch' + (b ? ' on' : '');
        sw.textContent = String(b);
        sw.setAttribute('aria-label', `Bit ${idx}: ${b}`);
        sw.addEventListener('click', () => {
          d.bits[idx] = d.bits[idx] ? 0 : 1;
          Audio.playSwitch(d.bits[idx] === 1);
          api.refresh();
        });

        const targetBadge = document.createElement('span');
        const matches = b === TARGET_ROW[idx];
        targetBadge.className = 'switch-target-dot' + (matches ? ' match' : '');
        targetBadge.textContent = `→${TARGET_ROW[idx]}`;
        targetBadge.title = `Hedef bit: ${TARGET_ROW[idx]}`;

        col.appendChild(lbl);
        col.appendChild(sw);
        col.appendChild(targetBadge);
        row.appendChild(col);
      });

      panel.appendChild(row);
      container.appendChild(panel);
    },

    isComplete() {
      return Config.rowMatches(State.data.step2.bits, TARGET_ROW);
    },

    getGuideStatus() {
      const d = State.data.step2;
      const anyLit = d.bits.some((b) => b === 1);
      const matched = Config.rowMatches(d.bits, TARGET_ROW);
      return {
        checklist: [
          {
            text: 'Anahtarları çevirip birden fazla pikseli aynı anda yak.',
            done: anyLit,
          },
          {
            text: '8 biti 1010 0100 desenine getir ("Hi" yazısının en üst kesiti!).',
            done: matched,
          },
        ],
        extraHtml: `
          <div style="margin-top:8px; padding:9px 11px; border-radius:9px; background:#090c12; border:1px solid rgba(255,255,255,0.07); font-family:var(--font-mono); font-size:12px;">
            <div style="color:var(--text-muted); font-size:10.5px; margin-bottom:4px;">HEDEF 1. SATIR (8 BİT = 1 BAYT)</div>
            <div style="color:var(--light-amber); letter-spacing:0.14em; font-weight:700;">1 0 1 0 &nbsp; 0 1 0 0</div>
            <div style="color:var(--text-secondary); font-family:var(--font-sans); font-size:11.5px; margin-top:5px;">
              Soldaki <strong>1 0 1</strong> → "H" harfinin üst uçları · Sağdaki <strong>1</strong> → "i" harfinin noktası.
            </div>
          </div>
        `,
      };
    },
  };
})();
