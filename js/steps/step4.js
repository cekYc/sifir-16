(function () {
  window.SifirSim = window.SifirSim || {};
  window.SifirSim.StepModules = window.SifirSim.StepModules || {};

  const { Config, State, Audio, Screen } = window.SifirSim;
  const TARGET = Config.TARGET_HI_ROWS;

  function decodeAddr(bits) {
    return bits[0] * 4 + bits[1] * 2 + bits[2] * 1;
  }

  window.SifirSim.StepModules.step4 = {
    render(container, headerTools, api) {
      const d = State.data.step4;
      const addr = decodeAddr(d.addrBits);
      const validAddr = addr >= 0 && addr <= 4;
      const matchedRows = TARGET.map((tRow, r) => Config.rowMatches(d.ram[r], tRow));

      // Header tools
      const hintBtn = document.createElement('button');
      hintBtn.type = 'button';
      hintBtn.className = 'icon-btn' + (d.showHint ? ' active' : '');
      hintBtn.textContent = d.showHint ? '◈ Hedef İpucu Açık' : '◇ Hedef İpucunu Göster';
      hintBtn.addEventListener('click', () => {
        d.showHint = !d.showHint;
        api.refresh();
      });
      headerTools.appendChild(hintBtn);

      // 8x5 Screen with binary row labels & active row highlight
      const screenEl = Screen.renderScreen({
        rows: 5,
        cols: 8,
        grid: d.ram,
        showHint: d.showHint,
        targetGrid: TARGET,
        showRowLabels: true,
        activeRow: validAddr ? addr : -1,
        matchedRows,
        pulsedRow: d.lastWrittenRow,
        monitorLabel: 'EKRAN BELLEĞİ (RAM) · 5 ADRESLİ SATIR',
      });
      container.appendChild(screenEl);

      // Clear pulse after render
      if (d.lastWrittenRow !== -1) {
        d.lastWrittenRow = -1;
      }

      // Signal Bus Bridge SVG
      const wireBridge = document.createElement('div');
      wireBridge.className = 'wire-bridge';
      wireBridge.innerHTML = `
        <svg class="wire-svg" viewBox="0 0 400 48" preserveAspectRatio="none">
          <path d="M 95 48 L 95 24 L 160 24 L 160 0" class="wire-path ${validAddr ? 'cyan' : ''}" />
          <path d="M 285 48 L 285 24 L 240 24 L 240 0" class="wire-path ${d.dataBits.some(Boolean) ? 'on' : ''}" />
        </svg>
      `;
      container.appendChild(wireBridge);

      // Control Panel: 3-bit Address Bus + 8-bit Data Bus + WRITE pulse
      const panel = document.createElement('div');
      panel.className = 'control-panel';
      panel.innerHTML = `
        <div class="panel-header">
          <span class="panel-title">40 KABLO YERİNE SADECE 11 KABLO (3 ADRES + 8 VERİ)</span>
          <span class="panel-status">Toplam Yazma: <strong>${d.writesCount}</strong></span>
        </div>
      `;

      const busGrid = document.createElement('div');
      busGrid.className = 'bus-grid';

      // --- Address Bus Box (3 bits) ---
      const addrBox = document.createElement('div');
      addrBox.className = 'bus-box cyan-accent';
      addrBox.innerHTML = `
        <div class="bus-label cyan">
          <span>ADRES YOLU (3 BİT)</span>
          <span>${d.addrBits.join('')}</span>
        </div>
      `;

      const addrSwitches = document.createElement('div');
      addrSwitches.className = 'bus-switches';
      const placeValues = [4, 2, 1];
      d.addrBits.forEach((b, i) => {
        const col = document.createElement('div');
        col.className = 'switch-col';

        const lbl = document.createElement('span');
        lbl.className = 'switch-label';
        lbl.textContent = `+${placeValues[i]}`;

        const sw = document.createElement('button');
        sw.type = 'button';
        sw.className = 'bit-switch cyan' + (b ? ' on' : '');
        sw.textContent = String(b);
        sw.addEventListener('click', () => {
          d.addrBits[i] = d.addrBits[i] ? 0 : 1;
          Audio.playSwitch(d.addrBits[i] === 1);
          api.refresh();
        });

        col.appendChild(lbl);
        col.appendChild(sw);
        addrSwitches.appendChild(col);
      });

      const addrCalcParts = placeValues.map((pv, i) => (d.addrBits[i] ? pv : 0));
      const addrDecoded = document.createElement('div');
      addrDecoded.className = 'bus-decoded' + (validAddr ? '' : ' error');
      if (validAddr) {
        addrDecoded.innerHTML = `${addrCalcParts.join(' + ')} = <strong>Satır ${addr}</strong> seçili`;
      } else {
        addrDecoded.innerHTML = `${addrCalcParts.join(' + ')} = <strong>${addr}</strong> (Ekran 0–4 arası!)`;
      }

      addrBox.appendChild(addrSwitches);
      addrBox.appendChild(addrDecoded);

      // --- Data Bus Box (8 bits) ---
      const dataBox = document.createElement('div');
      dataBox.className = 'bus-box amber-accent';
      const dataStr = d.dataBits.join('');
      dataBox.innerHTML = `
        <div class="bus-label amber">
          <span>VERİ YOLU (8 BİT = 1 SATIR)</span>
          <span>${dataStr.slice(0, 4)} ${dataStr.slice(4)}</span>
        </div>
      `;

      const dataSwitches = document.createElement('div');
      dataSwitches.className = 'bus-switches';
      d.dataBits.forEach((b, i) => {
        const col = document.createElement('div');
        col.className = 'switch-col';

        const lbl = document.createElement('span');
        lbl.className = 'switch-label';
        lbl.textContent = `D${i}`;

        const sw = document.createElement('button');
        sw.type = 'button';
        sw.className = 'bit-switch compact' + (b ? ' on' : '');
        sw.textContent = String(b);
        sw.addEventListener('click', () => {
          d.dataBits[i] = d.dataBits[i] ? 0 : 1;
          Audio.playSwitch(d.dataBits[i] === 1);
          api.refresh();
        });

        col.appendChild(lbl);
        col.appendChild(sw);
        dataSwitches.appendChild(col);
      });

      const dataHint = document.createElement('div');
      dataHint.className = 'bus-decoded';
      if (validAddr) {
        const targetStr = TARGET[addr].join('');
        const willMatch = Config.rowMatches(d.dataBits, TARGET[addr]);
        dataHint.innerHTML = willMatch
          ? `<span style="color:var(--signal-emerald)">✓ Hazır! Bu veri <strong>Satır ${addr}</strong> hedefiyle birebir eşleşiyor.</span>`
          : `Satır ${addr} hedefi: <strong style="color:var(--light-amber)">${targetStr.slice(0, 4)} ${targetStr.slice(4)}</strong>`;
      } else {
        dataHint.textContent = 'Önce 000 ile 100 arasında geçerli bir satır adresi seç.';
      }

      dataBox.appendChild(dataSwitches);
      dataBox.appendChild(dataHint);

      busGrid.appendChild(addrBox);
      busGrid.appendChild(dataBox);
      panel.appendChild(busGrid);

      // Action Bar (Write Pulse + Clear Data)
      const actionBar = document.createElement('div');
      actionBar.className = 'action-bar';

      const writeBtn = document.createElement('button');
      writeBtn.type = 'button';
      writeBtn.className = 'primary-btn';
      writeBtn.disabled = !validAddr;
      writeBtn.textContent = validAddr
        ? `⚡ YAZ — Satır ${addr} (${d.addrBits.join('')}) Belleğine Kilitle`
        : 'Geçersiz Adres (000–100 seç)';
      writeBtn.addEventListener('click', () => {
        if (!validAddr) return;
        d.ram[addr] = d.dataBits.slice();
        d.lastWrittenRow = addr;
        d.writesCount++;
        Audio.playPulse();
        api.refresh();
      });

      const clearDataBtn = document.createElement('button');
      clearDataBtn.type = 'button';
      clearDataBtn.className = 'icon-btn ghost';
      clearDataBtn.textContent = 'Veri Yolunu Sıfırla (0000 0000)';
      clearDataBtn.addEventListener('click', () => {
        d.dataBits = [0, 0, 0, 0, 0, 0, 0, 0];
        Audio.playSwitch(false);
        api.refresh();
      });

      actionBar.appendChild(writeBtn);
      actionBar.appendChild(clearDataBtn);
      panel.appendChild(actionBar);

      // RAM Inspector Table
      const ramHeader = document.createElement('div');
      ramHeader.className = 'panel-title';
      ramHeader.style.marginTop = '4px';
      ramHeader.textContent = 'SATIR BELLEĞİ (RAM) — KİLİTLENMİŞ VERİLER';
      panel.appendChild(ramHeader);

      const ramTable = document.createElement('div');
      ramTable.className = 'ram-table';
      for (let r = 0; r < 5; r++) {
        const rowDiv = document.createElement('div');
        rowDiv.className =
          'ram-row' +
          (addr === r ? ' selected' : '') +
          (matchedRows[r] ? ' matched' : '');

        const bitsHtml = d.ram[r]
          .map((b, idx) => `${idx === 4 ? '&nbsp;' : ''}<span class="${b ? 'bit-1' : 'bit-0'}">${b}</span>`)
          .join('');

        rowDiv.innerHTML = `
          <span class="ram-addr">${Config.toBinary(r, 3)} <span style="color:var(--text-muted);font-weight:400;">(Satır ${r})</span></span>
          <span class="ram-bits">${bitsHtml}</span>
          <span>${matchedRows[r] ? '<span style="color:var(--signal-emerald)">✓ Tamam</span>' : '<span style="color:var(--text-muted)">Bekliyor</span>'}</span>
        `;
        ramTable.appendChild(rowDiv);
      }
      panel.appendChild(ramTable);

      container.appendChild(panel);
    },

    isComplete() {
      return Config.gridMatches(State.data.step4.ram, TARGET);
    },

    getGuideStatus() {
      const d = State.data.step4;
      const matchedRows = TARGET.map((tRow, r) => Config.rowMatches(d.ram[r], tRow));
      const matchedCount = matchedRows.filter(Boolean).length;

      const rowsHtml = TARGET.map((row, r) => {
        const str = row.join('');
        const ok = matchedRows[r];
        return `
          <tr class="${ok ? 'row-done' : ''}">
            <td class="mono-cyan">${Config.toBinary(r, 3)}</td>
            <td class="mono-hi">${str.slice(0, 4)} ${str.slice(4)}</td>
            <td>${ok ? '<span style="color:var(--signal-emerald)">✓</span>' : '○'}</td>
          </tr>
        `;
      }).join('');

      return {
        checklist: [
          {
            text: '3 bitlik Adres Yolu ile bir satır seç ve 8 bitlik Veri Yolu ile ilk satırı belleğe kilitle.',
            done: d.writesCount > 0,
          },
          {
            text: `5 satırın tamamını tek tek adresleyip belleğe yazarak "Hi" oluştur (${matchedCount}/5).`,
            done: matchedCount === 5,
          },
        ],
        extraHtml: `
          <table class="code-table">
            <thead>
              <tr><th>Adres</th><th>Veri (8 Bit)</th><th>RAM</th></tr>
            </thead>
            <tbody>${rowsHtml}</tbody>
          </table>
          <p class="inline-note" style="margin-top:8px;">
            <strong>Küçük Sır:</strong> <code>000</code> (Satır 0) ve <code>011</code> (Satır 3) tıpatıp aynı veriye (<code>1010 0100</code>) sahip! Veri anahtarlarını bozmadan sadece adresi değiştirip tekrar YAZ diyebilirsin.
          </p>
        `,
      };
    },
  };
})();
