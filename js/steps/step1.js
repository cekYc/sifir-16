(function () {
  window.SifirSim = window.SifirSim || {};
  window.SifirSim.StepModules = window.SifirSim.StepModules || {};

  const { State, Audio, Screen } = window.SifirSim;

  window.SifirSim.StepModules.step1 = {
    render(container, headerTools, api) {
      const d = State.data.step1;
      const isOn = d.bit === 1;

      // 1x1 Pitch-black screen
      const screenEl = Screen.renderScreen({
        rows: 1,
        cols: 1,
        grid: [[d.bit]],
        monitorLabel: 'SİMSİYAH EKRAN · 1 PİKSEL',
      });
      container.appendChild(screenEl);

      // Animated single wire SVG
      const wireBridge = document.createElement('div');
      wireBridge.className = 'wire-bridge';
      wireBridge.innerHTML = `
        <svg class="wire-svg" viewBox="0 0 200 54" preserveAspectRatio="none">
          <line x1="100" y1="0" x2="100" y2="54" class="wire-path ${isOn ? 'on' : ''}" />
          ${
            isOn
              ? '<circle cx="100" cy="27" r="4" fill="#fff6dc"><animate attributeName="cy" from="50" to="4" dur="0.7s" repeatCount="indefinite" /></circle>'
              : ''
          }
        </svg>
      `;
      container.appendChild(wireBridge);

      // Single tactile switch deck
      const panel = document.createElement('div');
      panel.className = 'control-panel';
      panel.innerHTML = `
        <div class="panel-header">
          <span class="panel-title">ELEKTRİK ANAHTARI (1 BİT)</span>
          <span class="panel-status">Durum: <strong>${isOn ? '1 (AKIM VAR — IŞIK)' : '0 (AKIM YOK — KARANLIK)'}</strong></span>
        </div>
      `;

      const center = document.createElement('div');
      center.style.display = 'flex';
      center.style.flexDirection = 'column';
      center.style.alignItems = 'center';
      center.style.gap = '10px';
      center.style.padding = '8px 0';

      const sw = document.createElement('button');
      sw.type = 'button';
      sw.className = 'bit-switch giant' + (isOn ? ' on' : '');
      sw.setAttribute('aria-pressed', String(isOn));
      sw.innerHTML = `
        <span>${d.bit}</span>
        <span class="switch-sub">${isOn ? 'ELEKTRİK VAR' : 'ELEKTRİK YOK'}</span>
      `;
      sw.addEventListener('click', () => {
        d.bit = d.bit ? 0 : 1;
        if (d.bit === 1) d.everLit = true;
        Audio.playSwitch(d.bit === 1);
        api.refresh();
      });

      const note = document.createElement('p');
      note.className = 'inline-note';
      note.textContent = 'Anahtara tıkla: 0 elektriği keser, 1 elektriği ekrandaki tek noktaya iletir.';

      center.appendChild(sw);
      center.appendChild(note);
      panel.appendChild(center);
      container.appendChild(panel);
    },

    isComplete() {
      return State.data.step1.bit === 1 || State.data.step1.everLit;
    },

    getGuideStatus() {
      const d = State.data.step1;
      return {
        checklist: [
          {
            text: 'Anahtarı 0 konumundan 1 konumuna çevir ve simsiyah ekrandaki ilk pikseli yak.',
            done: d.everLit || d.bit === 1,
          },
        ],
        extraHtml: `
          <p class="inline-note" style="margin-top:8px;">
            <strong>Unutma:</strong> Şu an ekranda gördüğün şey bir "harf" ya da "sayı" değil — sadece kablodan geçen elektriğin yaktığı tek bir ışık noktası.
          </p>
        `,
      };
    },
  };
})();
