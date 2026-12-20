(function () {
  window.SifirSim = window.SifirSim || {};
  window.SifirSim.StepModules = window.SifirSim.StepModules || {};

  const { Config, State, Audio, Screen } = window.SifirSim;
  const ROM = Config.DEFAULT_ROM;

  window.SifirSim.StepModules.step5 = {
    render(container, headerTools, api) {
      const d = State.data.step5;
      const currentCode = `${d.codeBits[0]}${d.codeBits[1]}`;
      const grid = Screen.buildGridFromSlots(d.slots, ROM);

      // Clear screen quick button
      const clearBtn = document.createElement('button');
      clearBtn.type = 'button';
      clearBtn.className = 'icon-btn ghost';
      clearBtn.textContent = 'Ekranı Temizle';
      clearBtn.addEventListener('click', () => {
        d.slots = ['00', '00'];
        Audio.playSwitch(false);
        api.refresh();
      });
      headerTools.appendChild(clearBtn);

      // 8x5 screen split into 2 character slots
      const screenEl = Screen.renderScreen({
        rows: 5,
        cols: 8,
        grid,
        activeSlot: d.slotBit,
        pulsedSlot: d.lastWrittenSlot,
        slotLabels: [
          `Kutu 0 (Sol): ${d.slots[0]} (${ROM[d.slots[0]].label})`,
          `Kutu 1 (Sağ): ${d.slots[1]} (${ROM[d.slots[1]].label})`,
        ],
        monitorLabel: 'EKRAN · 2 SEMBOL KUTUSU (4×5 + 4×5)',
      });
      container.appendChild(screenEl);

      if (d.lastWrittenSlot !== -1) d.lastWrittenSlot = -1;

      // Signal bridge
      const wireBridge = document.createElement('div');
      wireBridge.className = 'wire-bridge';
      wireBridge.innerHTML = `
        <svg class="wire-svg" viewBox="0 0 400 44" preserveAspectRatio="none">
          <path d="M 110 44 L 110 22 L ${d.slotBit === 0 ? 155 : 245} 22 L ${d.slotBit === 0 ? 155 : 245} 0" class="wire-path cyan" />
          <path d="M 275 44 L 275 22 L ${d.slotBit === 0 ? 175 : 265} 22 L ${d.slotBit === 0 ? 175 : 265} 0" class="wire-path ${currentCode !== '00' ? 'on' : ''}" />
        </svg>
      `;
      container.appendChild(wireBridge);

      // 3-Bit Sender Control Panel
      const panel = document.createElement('div');
      panel.className = 'control-panel';
      panel.innerHTML = `
        <div class="panel-header">
          <span class="panel-title">SADECE 3 BİT İLE HARF YAZDIR (1 KONUM + 2 KOD)</span>
          <span class="panel-status">Aktif Kod: <strong>${currentCode} → ${ROM[currentCode].label}</strong></span>
        </div>
      `;

      const busGrid = document.createElement('div');
      busGrid.className = 'bus-grid';

      // Position (1 bit)
      const posBox = document.createElement('div');
      posBox.className = 'bus-box cyan-accent';
      posBox.innerHTML = `
        <div class="bus-label cyan">
          <span>KONUM (1 BİT)</span>
          <span>${d.slotBit}</span>
        </div>
      `;

      const posSwitchWrap = document.createElement('div');
      posSwitchWrap.className = 'bus-switches';

      const posBtn = document.createElement('button');
      posBtn.type = 'button';
      posBtn.className = 'bit-switch cyan' + (d.slotBit ? ' on' : '');
      posBtn.style.minWidth = '112px';
      posBtn.innerHTML = `${d.slotBit}`;
      posBtn.addEventListener('click', () => {
        d.slotBit = d.slotBit ? 0 : 1;
        Audio.playSwitch(d.slotBit === 1);
        api.refresh();
      });
      posSwitchWrap.appendChild(posBtn);

      const posDecoded = document.createElement('div');
      posDecoded.className = 'bus-decoded';
      posDecoded.innerHTML = d.slotBit === 0 ? '<strong>0</strong> → Sol Kutu (1. Harf)' : '<strong>1</strong> → Sağ Kutu (2. Harf)';

      posBox.appendChild(posSwitchWrap);
      posBox.appendChild(posDecoded);

      // Symbol Code (2 bits)
      const codeBox = document.createElement('div');
      codeBox.className = 'bus-box amber-accent';
      codeBox.innerHTML = `
        <div class="bus-label amber">
          <span>SEMBOL KODU (2 BİT — KENDİ ALFABEMİZ)</span>
          <span>${currentCode}</span>
        </div>
      `;

      const codeSwitches = document.createElement('div');
      codeSwitches.className = 'bus-switches';
      d.codeBits.forEach((b, idx) => {
        const col = document.createElement('div');
        col.className = 'switch-col';

        const lbl = document.createElement('span');
        lbl.className = 'switch-label';
        lbl.textContent = idx === 0 ? 'Bit 1 (+2)' : 'Bit 0 (+1)';

        const sw = document.createElement('button');
        sw.type = 'button';
        sw.className = 'bit-switch' + (b ? ' on' : '');
        sw.textContent = String(b);
        sw.addEventListener('click', () => {
          d.codeBits[idx] = d.codeBits[idx] ? 0 : 1;
          d.selectedRom = `${d.codeBits[0]}${d.codeBits[1]}`;
          Audio.playSwitch(d.codeBits[idx] === 1);
          api.refresh();
        });

        col.appendChild(lbl);
        col.appendChild(sw);
        codeSwitches.appendChild(col);
      });

      const codeDecoded = document.createElement('div');
      codeDecoded.className = 'bus-decoded';
      codeDecoded.innerHTML = `ROM Çözücü: <strong>${currentCode}</strong> → <strong style="color:var(--light-amber)">"${ROM[currentCode].label}"</strong> kalıbını (20 piksel) otomatik kopyalar`;

      codeBox.appendChild(codeSwitches);
      codeBox.appendChild(codeDecoded);

      busGrid.appendChild(posBox);
      busGrid.appendChild(codeBox);
      panel.appendChild(busGrid);

      // Send Pulse Button
      const actionBar = document.createElement('div');
      actionBar.className = 'action-bar';

      const sendBtn = document.createElement('button');
      sendBtn.type = 'button';
      sendBtn.className = 'primary-btn';
      sendBtn.textContent = `⚡ ÇÖZ VE YAZDIR — ${d.slotBit === 0 ? 'Sol' : 'Sağ'} Kutuya ${currentCode} (${ROM[currentCode].label}) Gönder`;
      sendBtn.addEventListener('click', () => {
        d.slots[d.slotBit] = currentCode;
        d.pulsedRom = currentCode;
        d.lastWrittenSlot = d.slotBit;
        Audio.playPulse();
        api.refresh();
      });

      actionBar.appendChild(sendBtn);
      panel.appendChild(actionBar);

      // Font ROM Table
      const romTitle = document.createElement('div');
      romTitle.className = 'panel-title';
      romTitle.style.marginTop = '4px';
      romTitle.textContent = 'KALIP BELLEĞİ (FONT ROM) — HER KODUN İÇİNDEKİ 20 BİT';
      panel.appendChild(romTitle);

      const romGrid = document.createElement('div');
      romGrid.className = 'rom-grid';

      ['00', '01', '10', '11'].forEach((code) => {
        const entry = ROM[code];
        const card = document.createElement('div');
        card.className =
          'rom-card' +
          (currentCode === code ? ' active' : '') +
          (d.pulsedRom === code ? ' pulse' : '');
        card.title = `Kodu ${code} olarak seç`;
        card.addEventListener('click', () => {
          d.codeBits = [Number(code[0]), Number(code[1])];
          d.selectedRom = code;
          Audio.playSwitch(true);
          api.refresh();
        });

        const head = document.createElement('div');
        head.className = 'rom-card-head';
        head.innerHTML = `
          <span class="rom-code">${code}</span>
          <span class="rom-name">${entry.label}</span>
        `;

        card.appendChild(head);
        card.appendChild(Screen.renderMiniGlyph(entry.rows));
        romGrid.appendChild(card);
      });

      if (d.pulsedRom) d.pulsedRom = null;

      panel.appendChild(romGrid);

      // Show raw 20 bits of the currently selected ROM glyph
      const inspected = ROM[currentCode];
      const rawBitsStr = inspected.rows.map((r) => r.join('')).join(' · ');
      const romNote = document.createElement('p');
      romNote.className = 'inline-note';
      romNote.innerHTML = `
        <strong>Sihir Yok!</strong> ROM’daki <code>${currentCode} (${inspected.label})</code> kartının içi aslında sadece şu 20 bittir:
        <code style="color:var(--light-amber)">${rawBitsStr}</code>
      `;
      panel.appendChild(romNote);

      container.appendChild(panel);
    },

    isComplete() {
      const slots = State.data.step5.slots;
      return slots[0] === '01' && slots[1] === '10';
    },

    getGuideStatus() {
      const slots = State.data.step5.slots;
      return {
        checklist: [
          {
            text: 'Konum = 0 (Sol Kutu) ve Kod = 01 (H) seçip "Çöz ve Yazdır" düğmesine bas.',
            done: slots[0] === '01',
          },
          {
            text: 'Konum = 1 (Sağ Kutu) ve Kod = 10 (i) seçip "Çöz ve Yazdır" düğmesine bas.',
            done: slots[1] === '10',
          },
        ],
        extraHtml: `
          <div style="margin-top:8px; padding:10px 12px; border-radius:9px; background:#090c12; border:1px solid rgba(255,255,255,0.07); font-size:12px; color:var(--text-secondary); line-height:1.55;">
            <strong style="color:var(--text-primary)">Farkı Hisset:</strong><br/>
            • Adım 3’te "Hi" için <strong>40 bit</strong> girdik.<br/>
            • Adım 5’te "Hi" için sadece <strong>01</strong> ve <strong>10</strong> (4 bit!) gönderdik. İşte buna <em>Soyutlama</em> denir!
          </div>
        `,
      };
    },
  };
})();
