(function () {
  window.SifirSim = window.SifirSim || {};
  window.SifirSim.StepModules = window.SifirSim.StepModules || {};

  const { Config, State, Audio, Screen } = window.SifirSim;
  const TARGET = Config.TARGET_HI_ROWS;

  let isDragging = false;
  let dragValue = 1;
  window.addEventListener('mouseup', () => {
    isDragging = false;
  });

  window.SifirSim.StepModules.step3 = {
    render(container, headerTools, api) {
      const d = State.data.step3;
      const matchedRows = TARGET.map((tRow, r) => Config.rowMatches(d.grid[r], tRow));
      const matchedCount = matchedRows.filter(Boolean).length;

      // Header tools: hint toggle + clear all
      const hintBtn = document.createElement('button');
      hintBtn.type = 'button';
      hintBtn.className = 'icon-btn' + (d.showHint ? ' active' : '');
      hintBtn.textContent = d.showHint ? '◈ Ekranda Hedef İpucu Açık' : '◇ Ekranda Hedef İpucunu Göster';
      hintBtn.addEventListener('click', () => {
        d.showHint = !d.showHint;
        api.refresh();
      });

      const clearBtn = document.createElement('button');
      clearBtn.type = 'button';
      clearBtn.className = 'icon-btn ghost';
      clearBtn.textContent = 'Hepsini 0 Yap';
      clearBtn.addEventListener('click', () => {
        d.grid = Config.createEmptyGrid(5, 8);
        Audio.playSwitch(false);
        api.refresh();
      });

      headerTools.appendChild(hintBtn);
      headerTools.appendChild(clearBtn);

      // 8x5 Pitch-black screen
      const screenEl = Screen.renderScreen({
        rows: 5,
        cols: 8,
        grid: d.grid,
        showHint: d.showHint,
        targetGrid: TARGET,
        monitorLabel: 'SİMSİYAH EKRAN · 8×5 PİKSEL MATRİSİ (40 BİT)',
        onPixelClick(r, c) {
          d.grid[r][c] = d.grid[r][c] ? 0 : 1;
          Audio.playSwitch(d.grid[r][c] === 1);
          api.refresh();
        },
      });
      container.appendChild(screenEl);

      // 40-bit switch matrix
      const panel = document.createElement('div');
      panel.className = 'control-panel';
      panel.innerHTML = `
        <div class="panel-header">
          <span class="panel-title">40 ADET HAM 0/1 ANAHTARI (5 SATIR × 8 BİT)</span>
          <span class="panel-status">Doğru Satır: <strong>${matchedCount} / 5</strong></span>
        </div>
      `;

      const matrix = document.createElement('div');
      matrix.className = 'matrix-panel';

      const highlightScreenCell = (r, c, on) => {
        const cell = screenEl.querySelector(`.pixel-cell[data-r="${r}"][data-c="${c}"]`);
        if (cell) cell.classList.toggle('hover-linked', on);
      };

      for (let r = 0; r < 5; r++) {
        const rowEl = document.createElement('div');
        rowEl.className = 'matrix-row';

        const lbl = document.createElement('span');
        lbl.className = 'matrix-row-label';
        lbl.textContent = `Satır ${r}`;

        const bitsWrap = document.createElement('div');
        bitsWrap.className = 'matrix-row-bits';

        for (let c = 0; c < 8; c++) {
          const val = d.grid[r][c];
          const sw = document.createElement('button');
          sw.type = 'button';
          sw.className = 'bit-switch compact' + (val ? ' on' : '');
          sw.textContent = String(val);
          sw.setAttribute('aria-label', `Satır ${r} Sütun ${c}: ${val}`);

          sw.addEventListener('mousedown', (e) => {
            e.preventDefault();
            dragValue = d.grid[r][c] ? 0 : 1;
            isDragging = true;
            d.grid[r][c] = dragValue;
            Audio.playSwitch(dragValue === 1);
            api.refresh();
          });

          sw.addEventListener('mouseenter', () => {
            highlightScreenCell(r, c, true);
            if (isDragging && d.grid[r][c] !== dragValue) {
              d.grid[r][c] = dragValue;
              Audio.playSwitch(dragValue === 1);
              api.refresh();
            }
          });

          sw.addEventListener('mouseleave', () => {
            highlightScreenCell(r, c, false);
          });

          // Keyboard support (Enter / Space)
          sw.addEventListener('keydown', (e) => {
            if (e.key === ' ' || e.key === 'Enter') {
              e.preventDefault();
              d.grid[r][c] = d.grid[r][c] ? 0 : 1;
              Audio.playSwitch(d.grid[r][c] === 1);
              api.refresh();
            }
          });

          bitsWrap.appendChild(sw);
        }

        const st = document.createElement('span');
        st.className = 'matrix-row-status' + (matchedRows[r] ? ' ok' : '');
        st.textContent = matchedRows[r] ? '✓' : '·';

        rowEl.appendChild(lbl);
        rowEl.appendChild(bitsWrap);
        rowEl.appendChild(st);
        matrix.appendChild(rowEl);
      }

      const tip = document.createElement('p');
      tip.className = 'inline-note';
      tip.style.textAlign = 'center';
      tip.textContent = 'İpucu: Anahtarlara tek tek tıklayabilir veya basılı tutup sürükleyerek hızlıca 0/1 değiştirebilirsin.';

      panel.appendChild(matrix);
      panel.appendChild(tip);
      container.appendChild(panel);
    },

    isComplete() {
      return Config.gridMatches(State.data.step3.grid, TARGET);
    },

    getGuideStatus() {
      const d = State.data.step3;
      const matchedRows = TARGET.map((tRow, r) => Config.rowMatches(d.grid[r], tRow));
      const matchedCount = matchedRows.filter(Boolean).length;

      const tableRows = TARGET.map((row, r) => {
        const str = row.join('');
        const ok = matchedRows[r];
        return `
          <tr class="${ok ? 'row-done' : ''}">
            <td>Satır ${r}</td>
            <td class="mono-hi">${str.slice(0, 4)} ${str.slice(4)}</td>
            <td>${ok ? '<span style="color:var(--signal-emerald)">✓</span>' : '○'}</td>
          </tr>
        `;
      }).join('');

      return {
        checklist: [
          {
            text: `40 bitlik 0/1 anahtarlarını ayarlayarak simsiyah ekranda "Hi" oluştur (${matchedCount}/5 satır tamam).`,
            done: matchedCount === 5,
          },
        ],
        extraHtml: `
          <table class="code-table">
            <thead>
              <tr><th>Satır</th><th>Hedef 8 Bit (H | i)</th><th>Durum</th></tr>
            </thead>
            <tbody>${tableRows}</tbody>
          </table>
        `,
      };
    },
  };
})();
