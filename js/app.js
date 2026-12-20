(function () {
  window.SifirSim = window.SifirSim || {};
  const { Config, State, Audio, Screen, StepModules } = window.SifirSim;

  const els = {
    stepperList: document.getElementById('stepper-list'),
    stepEyebrow: document.getElementById('step-eyebrow'),
    stepTitle: document.getElementById('step-title'),
    stageHeaderTools: document.getElementById('stage-header-tools'),
    stageContent: document.getElementById('stage-content'),
    guideUniverse: document.getElementById('guide-universe'),
    guideWhy: document.getElementById('guide-why'),
    guideChecklist: document.getElementById('guide-checklist'),
    guideExtra: document.getElementById('guide-extra'),
    inventionCard: document.getElementById('invention-card'),
    inventionTitle: document.getElementById('invention-title'),
    inventionDesc: document.getElementById('invention-desc'),
    btnNextStep: document.getElementById('btn-next-step'),
    btnTower: document.getElementById('btn-tower'),
    towerCount: document.getElementById('tower-count'),
    btnRoadmap: document.getElementById('btn-roadmap'),
    btnSound: document.getElementById('btn-sound'),
    soundIcon: document.getElementById('sound-icon'),
    soundLabel: document.getElementById('sound-label'),
    btnResetStep: document.getElementById('btn-reset-step'),
    modalTower: document.getElementById('modal-tower'),
    towerLayers: document.getElementById('tower-layers'),
    modalRoadmap: document.getElementById('modal-roadmap'),
    roadmapList: document.getElementById('roadmap-list'),
    modalVictory: document.getElementById('modal-victory'),
    victoryPreview: document.getElementById('victory-screen-preview'),
    victorySummary: document.getElementById('victory-summary'),
    btnGoSandbox: document.getElementById('btn-go-sandbox'),
  };

  function getStepMeta(stepId) {
    return Config.STEPS.find((s) => s.id === stepId) || Config.STEPS[0];
  }

  function getNextStepId(stepId) {
    const idx = Config.STEPS.findIndex((s) => s.id === stepId);
    if (idx >= 0 && idx < Config.STEPS.length - 1) {
      return Config.STEPS[idx + 1].id;
    }
    return null;
  }

  function updateSoundButton() {
    els.btnSound.setAttribute('aria-pressed', String(State.soundEnabled));
    els.soundIcon.textContent = State.soundEnabled ? '♪' : '×';
    els.soundLabel.textContent = State.soundEnabled ? 'Ses Açık' : 'Ses Kapalı';
  }

  function renderStepper() {
    els.stepperList.innerHTML = '';
    Config.STEPS.forEach((step) => {
      const btn = document.createElement('button');
      btn.type = 'button';
      const isActive = step.id === State.currentStepId;
      const isDone = State.completedSteps.has(step.id);
      const isSandbox = step.id === 'sandbox';

      btn.className =
        'step-tab' +
        (isActive ? ' active' : '') +
        (isDone ? ' completed' : '') +
        (isSandbox ? ' sandbox-tab' : '');

      btn.innerHTML = `
        <span class="step-num">${isDone && !isActive ? '✓' : step.shortNum}</span>
        <span>${step.tabTitle}</span>
      `;
      btn.addEventListener('click', () => goToStep(step.id));
      els.stepperList.appendChild(btn);
    });

    els.towerCount.textContent = `${State.completedSteps.size}/6`;
  }

  function renderTowerModal() {
    els.towerLayers.innerHTML = '';
    const storySteps = Config.STEPS.filter((s) => s.invention);
    storySteps.forEach((step, idx) => {
      const unlocked = State.completedSteps.has(step.id);
      const item = document.createElement('div');
      item.className = 'tower-layer ' + (unlocked ? 'unlocked' : 'locked');
      item.innerHTML = `
        <div class="layer-num">${unlocked ? '✓' : idx + 1}</div>
        <div class="layer-info">
          <h4>${step.invention.layerName}</h4>
          <p>${unlocked ? step.invention.desc : 'Henüz icat edilmedi — Adım ' + (idx + 1) + ' tamamlandığında açılacak.'}</p>
        </div>
      `;
      els.towerLayers.appendChild(item);
    });

    const footer = document.createElement('div');
    footer.style.marginTop = '12px';
    footer.style.display = 'flex';
    footer.style.justifyContent = 'flex-end';

    const clearAll = document.createElement('button');
    clearAll.type = 'button';
    clearAll.className = 'icon-btn ghost';
    clearAll.textContent = 'Tüm İlerlemeyi Sıfırla';
    clearAll.addEventListener('click', () => {
      const currentMod = StepModules[State.currentStepId];
      if (currentMod && currentMod.cleanup) currentMod.cleanup();
      State.completedSteps.clear();
      State.victoryShown = false;
      Config.STEPS.forEach((s) => State.resetStep(s.id));
      State.save();
      closeModal('modal-tower');
      goToStep('step1');
    });
    footer.appendChild(clearAll);
    els.towerLayers.appendChild(footer);
  }

  function renderRoadmapModal() {
    els.roadmapList.innerHTML = '';
    Config.ROADMAP.forEach((item) => {
      const card = document.createElement('div');
      card.className = 'roadmap-item ' + item.status;
      card.innerHTML = `
        <div class="layer-num">${item.num.replace('Hedef ', 'H')}</div>
        <div class="layer-info">
          <span class="roadmap-tag">${item.tag}</span>
          <h4>${item.num}: ${item.title}</h4>
          <p>${item.desc}</p>
        </div>
      `;
      els.roadmapList.appendChild(card);
    });
  }

  function openVictoryModal() {
    els.victoryPreview.innerHTML = '';
    const previewScreen = Screen.renderScreen({
      rows: 5,
      cols: 8,
      grid: Config.TARGET_HI_ROWS,
      monitorLabel: 'HEDEF 1 · SİMSİYAH EKRANDA "Hi"',
    });
    els.victoryPreview.appendChild(previewScreen);

    els.victorySummary.innerHTML = '';
    Config.STEPS.filter((s) => s.invention).forEach((s, idx) => {
      const row = document.createElement('div');
      row.className = 'tower-layer unlocked';
      row.innerHTML = `
        <div class="layer-num">${idx + 1}</div>
        <div class="layer-info">
          <h4>${s.invention.title}</h4>
          <p>${s.invention.layerName}</p>
        </div>
      `;
      els.victorySummary.appendChild(row);
    });

    openModal('modal-victory');
  }

  function openModal(id) {
    const el = document.getElementById(id);
    if (el) el.classList.remove('hidden');
  }

  function closeModal(id) {
    const el = document.getElementById(id);
    if (el) el.classList.add('hidden');
  }

  function goToStep(stepId) {
    const prevMod = StepModules[State.currentStepId];
    if (prevMod && prevMod.cleanup) {
      prevMod.cleanup();
    }
    State.currentStepId = stepId;
    renderAll();
  }

  const api = {
    refresh() {
      renderAll();
    },
    goToStep,
  };

  function renderAll() {
    const stepId = State.currentStepId;
    const meta = getStepMeta(stepId);
    const mod = StepModules[stepId];

    // Check completion BEFORE rendering stepper so badges update immediately
    let newlyCompleted = false;
    const currentlyComplete = mod && typeof mod.isComplete === 'function' ? mod.isComplete() : false;
    if (currentlyComplete) {
      newlyCompleted = State.markCompleted(stepId);
    }

    renderStepper();

    // Stage Header
    els.stepEyebrow.textContent = meta.eyebrow;
    els.stepTitle.textContent = meta.title;
    els.stageHeaderTools.innerHTML = '';
    els.stageContent.innerHTML = '';

    // Render Step Stage
    if (mod && mod.render) {
      mod.render(els.stageContent, els.stageHeaderTools, api);
    }

    // Render Right Guide Panel
    els.guideUniverse.textContent = meta.universe;
    els.guideWhy.textContent = meta.why;

    const guideStatus = mod && mod.getGuideStatus ? mod.getGuideStatus() : { checklist: [], extraHtml: '' };
    els.guideChecklist.innerHTML = '';
    guideStatus.checklist.forEach((item) => {
      const li = document.createElement('li');
      li.className = item.done ? 'done' : '';
      li.innerHTML = `
        <span class="check-box">${item.done ? '✓' : ''}</span>
        <span>${item.text}</span>
      `;
      els.guideChecklist.appendChild(li);
    });
    els.guideExtra.innerHTML = guideStatus.extraHtml || '';

    // Invention Unlocked Card
    const showInvention = meta.invention && (currentlyComplete || State.completedSteps.has(stepId));
    if (showInvention) {
      els.inventionCard.classList.remove('hidden');
      els.inventionTitle.textContent = meta.invention.title;
      els.inventionDesc.textContent = meta.invention.desc;
      const nextId = getNextStepId(stepId);
      if (nextId === 'sandbox') {
        els.btnNextStep.textContent = '★ Serbest Laboratuvara Geç →';
      } else if (nextId) {
        const nextMeta = getStepMeta(nextId);
        els.btnNextStep.textContent = `Adım ${nextMeta.shortNum}: ${nextMeta.tabTitle} →`;
      }
    } else {
      els.inventionCard.classList.add('hidden');
    }

    // Play audio & trigger celebration on first-time completion
    if (newlyCompleted) {
      if (stepId === 'step6') {
        Audio.playVictory();
        if (!State.victoryShown) {
          State.victoryShown = true;
          State.save();
          setTimeout(() => {
            if (State.currentStepId === 'step6') {
              openVictoryModal();
            }
          }, 520);
        }
      } else {
        Audio.playSuccess();
      }
    }
  }

  function bindGlobalEvents() {
    els.btnNextStep.addEventListener('click', () => {
      const nextId = getNextStepId(State.currentStepId);
      if (nextId) {
        Audio.playSwitch(true);
        goToStep(nextId);
      }
    });

    els.btnTower.addEventListener('click', () => {
      renderTowerModal();
      openModal('modal-tower');
    });

    els.btnRoadmap.addEventListener('click', () => {
      renderRoadmapModal();
      openModal('modal-roadmap');
    });

    els.btnSound.addEventListener('click', () => {
      State.soundEnabled = !State.soundEnabled;
      State.save();
      updateSoundButton();
      if (State.soundEnabled) Audio.playSwitch(true);
    });

    els.btnResetStep.addEventListener('click', () => {
      const mod = StepModules[State.currentStepId];
      if (mod && mod.cleanup) mod.cleanup();
      State.resetStep(State.currentStepId);
      Audio.playSwitch(false);
      renderAll();
    });

    els.btnGoSandbox.addEventListener('click', () => {
      closeModal('modal-victory');
      goToStep('sandbox');
    });

    document.querySelectorAll('[data-close-modal]').forEach((el) => {
      el.addEventListener('click', () => {
        closeModal(el.getAttribute('data-close-modal'));
      });
    });

    window.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') {
        ['modal-tower', 'modal-roadmap', 'modal-victory'].forEach(closeModal);
      }
    });
  }

  function init() {
    State.load();
    updateSoundButton();
    bindGlobalEvents();
    renderAll();
  }

  init();
})();
