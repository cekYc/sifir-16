(function () {
  window.SifirSim = window.SifirSim || {};
  const { toBinary } = window.SifirSim.Config;

  function buildGridFromSlots(slots, rom) {
    const cols = slots.length * 4;
    const grid = Array.from({ length: 5 }, () => Array(cols).fill(0));
    slots.forEach((code, slotIdx) => {
      const glyph = rom[code] || rom['00'];
      for (let r = 0; r < 5; r++) {
        for (let c = 0; c < 4; c++) {
          grid[r][slotIdx * 4 + c] = glyph.rows[r][c];
        }
      }
    });
    return grid;
  }

  function renderScreen(opts) {
    const rows = opts.rows;
    const cols = opts.cols;
    const grid = opts.grid;
    const showHint = !!opts.showHint;
    const targetGrid = opts.targetGrid || null;
    const activeRow = typeof opts.activeRow === 'number' ? opts.activeRow : -1;
    const matchedRows = opts.matchedRows || [];
    const showRowLabels = !!opts.showRowLabels;
    const activeSlot = typeof opts.activeSlot === 'number' ? opts.activeSlot : -1;
    const slotLabels = opts.slotLabels || null;
    const pulsedRow = typeof opts.pulsedRow === 'number' ? opts.pulsedRow : -1;
    const pulsedSlot = typeof opts.pulsedSlot === 'number' ? opts.pulsedSlot : -1;
    const hoveredCell = opts.hoveredCell || null;

    let litCount = 0;
    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        if (grid[r][c]) litCount++;
      }
    }

    const wrapper = document.createElement('div');
    wrapper.className = 'screen-wrapper';

    const bezel = document.createElement('div');
    bezel.className = 'monitor-bezel' + (opts.wide ? ' wide' : '');

    // Top bezel metadata
    const meta = document.createElement('div');
    meta.className = 'monitor-top-meta';
    meta.innerHTML = `
      <span class="monitor-led">
        <span class="monitor-led-dot ${litCount > 0 ? 'lit' : ''}"></span>
        <span>${opts.monitorLabel || 'SİMSİYAH EKRAN'}</span>
      </span>
      <span>${cols}×${rows} PİKSEL · ${litCount}/${rows * cols} YANIK</span>
    `;
    bezel.appendChild(meta);

    // Pitch-black screen interior
    const screen = document.createElement('div');
    screen.className = 'black-screen';

    const innerStack = document.createElement('div');
    innerStack.style.display = 'flex';
    innerStack.style.flexDirection = 'column';
    innerStack.style.alignItems = 'center';
    innerStack.style.position = 'relative';
    innerStack.style.zIndex = '1';

    // Optional slot headers (Steps 5, 6, Sandbox)
    if (slotLabels && slotLabels.length > 0) {
      const headers = document.createElement('div');
      headers.className = `slot-headers slots-${slotLabels.length}`;
      slotLabels.forEach((lbl, idx) => {
        const pill = document.createElement('div');
        pill.className = 'slot-header-pill' + (activeSlot === idx ? ' active' : '');
        pill.textContent = lbl;
        headers.appendChild(pill);
      });
      innerStack.appendChild(headers);
    }

    const rowContainer = document.createElement('div');
    rowContainer.className = 'screen-with-rows';

    // Optional binary row labels (Step 4)
    if (showRowLabels) {
      const lblCol = document.createElement('div');
      lblCol.className = 'row-labels';
      for (let r = 0; r < rows; r++) {
        const item = document.createElement('div');
        const isMatched = matchedRows[r];
        item.className =
          'row-label-item' +
          (activeRow === r ? ' active' : '') +
          (isMatched ? ' matched' : '');
        item.textContent = `${toBinary(r, 3)}${isMatched ? ' ✓' : ''}`;
        lblCol.appendChild(item);
      }
      rowContainer.appendChild(lblCol);
    }

    const pixelGrid = document.createElement('div');
    pixelGrid.className = `pixel-grid cols-${cols}`;

    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        const cell = document.createElement('div');
        const isOn = !!grid[r][c];
        const cellClasses = ['pixel-cell'];
        if (isOn) cellClasses.push('on');
        if (opts.onPixelClick) cellClasses.push('clickable');

        if (showHint && targetGrid) {
          const want = !!targetGrid[r][c];
          if (want && !isOn) cellClasses.push('ghost-hint');
          if (!want && isOn) cellClasses.push('ghost-wrong');
        }

        if (activeRow === r) cellClasses.push('row-highlight');

        if (activeSlot >= 0) {
          const slotIdx = Math.floor(c / 4);
          if (slotIdx === activeSlot) cellClasses.push('slot-highlight');
        }

        if (pulsedRow === r) cellClasses.push('pulse-write');
        if (pulsedSlot >= 0 && Math.floor(c / 4) === pulsedSlot) {
          cellClasses.push('pulse-write');
        }

        if (hoveredCell && hoveredCell.r === r && hoveredCell.c === c) {
          cellClasses.push('hover-linked');
        }

        cell.className = cellClasses.join(' ');
        cell.dataset.r = String(r);
        cell.dataset.c = String(c);

        if (opts.onPixelClick) {
          cell.addEventListener('click', () => opts.onPixelClick(r, c));
        }

        pixelGrid.appendChild(cell);
      }
    }

    rowContainer.appendChild(pixelGrid);
    innerStack.appendChild(rowContainer);
    screen.appendChild(innerStack);
    bezel.appendChild(screen);
    wrapper.appendChild(bezel);
    return wrapper;
  }

  function renderMiniGlyph(rows, opts) {
    const editable = opts && opts.editable;
    const container = document.createElement('div');
    container.className = 'mini-glyph' + (editable ? ' editable' : '');
    for (let r = 0; r < 5; r++) {
      for (let c = 0; c < 4; c++) {
        const px = document.createElement('div');
        px.className = 'mini-px' + (rows[r][c] ? ' on' : '');
        if (editable && opts.onToggle) {
          px.addEventListener('click', (e) => {
            e.stopPropagation();
            opts.onToggle(r, c);
          });
        }
        container.appendChild(px);
      }
    }
    return container;
  }

  window.SifirSim.Screen = {
    renderScreen,
    renderMiniGlyph,
    buildGridFromSlots,
  };
})();
