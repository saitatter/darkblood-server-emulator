"""Embedded HTML/CSS/JS frontend for the Dark Blood GM Web Dashboard."""

DASHBOARD_HTML = """<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Dark Blood Server Emulator - GM Dashboard</title>
  <style>
    :root {
      --bg: #0f1013;
      --card-bg: #16181e;
      --card-border: #262934;
      --blood: #b31b1b;
      --blood-glow: rgba(179, 27, 27, 0.35);
      --gold: #d4af37;
      --text: #e1e3ea;
      --text-muted: #8c90a0;
      --online: #2ecc71;
      --offline: #e74c3c;
      --code-bg: #0a0b0e;
    }
    * { box-sizing: border-box; margin: 0; padding: 0; }
    body {
      background-color: var(--bg);
      color: var(--text);
      font-family: 'Segoe UI', -apple-system, BlinkMacSystemFont, Roboto, sans-serif;
      min-height: 100vh;
      display: flex;
      flex-direction: column;
    }
    header {
      background: linear-gradient(180deg, #1f0808 0%, #16181e 100%);
      border-bottom: 2px solid var(--blood);
      padding: 18px 32px;
      display: flex;
      justify-content: space-between;
      align-items: center;
      box-shadow: 0 4px 20px rgba(0,0,0,0.5);
    }
    .brand {
      display: flex;
      align-items: center;
      gap: 14px;
    }
    .brand h1 {
      font-size: 22px;
      font-weight: 700;
      letter-spacing: 1px;
      text-transform: uppercase;
      color: #fff;
    }
    .brand h1 span { color: var(--blood); }
    .nav-tabs {
      display: flex;
      gap: 8px;
    }
    .nav-btn {
      background: transparent;
      border: 1px solid var(--card-border);
      color: var(--text-muted);
      padding: 8px 18px;
      border-radius: 6px;
      cursor: pointer;
      font-weight: 600;
      font-size: 14px;
      transition: all 0.2s ease;
    }
    .nav-btn:hover {
      color: #fff;
      border-color: var(--blood);
    }
    .nav-btn.active {
      background: var(--blood);
      color: #fff;
      border-color: var(--blood);
      box-shadow: 0 0 12px var(--blood-glow);
    }
    main {
      flex: 1;
      padding: 28px 32px;
      max-width: 1400px;
      margin: 0 auto;
      width: 100%;
    }
    .tab-content { display: none; }
    .tab-content.active { display: block; }
    
    /* Grid cards */
    .grid-cards {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
      gap: 20px;
      margin-bottom: 28px;
    }
    .card {
      background: var(--card-bg);
      border: 1px solid var(--card-border);
      border-radius: 8px;
      padding: 20px;
      box-shadow: 0 4px 12px rgba(0,0,0,0.3);
    }
    .card h3 {
      font-size: 13px;
      text-transform: uppercase;
      letter-spacing: 0.8px;
      color: var(--text-muted);
      margin-bottom: 10px;
    }
    .card .value {
      font-size: 28px;
      font-weight: 700;
      color: #fff;
    }
    .badge {
      display: inline-block;
      padding: 4px 10px;
      border-radius: 4px;
      font-size: 12px;
      font-weight: 700;
      text-transform: uppercase;
    }
    .badge-online { background: rgba(46, 204, 113, 0.2); color: var(--online); border: 1px solid var(--online); }
    .badge-offline { background: rgba(231, 76, 60, 0.2); color: var(--offline); border: 1px solid var(--offline); }
    .badge-gold { background: rgba(212, 175, 55, 0.2); color: var(--gold); border: 1px solid var(--gold); }

    /* Tables */
    .table-container {
      background: var(--card-bg);
      border: 1px solid var(--card-border);
      border-radius: 8px;
      overflow: hidden;
    }
    table {
      width: 100%;
      border-collapse: collapse;
      font-size: 14px;
    }
    th {
      background: #121419;
      color: var(--text-muted);
      font-weight: 600;
      text-align: left;
      padding: 14px 16px;
      border-bottom: 1px solid var(--card-border);
    }
    td {
      padding: 14px 16px;
      border-bottom: 1px solid var(--card-border);
      color: var(--text);
    }
    tr:last-child td { border-bottom: none; }
    tr:hover td { background: rgba(255,255,255,0.02); }

    /* Buttons & Inputs */
    .btn {
      background: var(--blood);
      color: #fff;
      border: none;
      padding: 8px 14px;
      border-radius: 4px;
      cursor: pointer;
      font-weight: 600;
      font-size: 13px;
      transition: all 0.2s;
    }
    .btn:hover { background: #d02222; }
    .btn-secondary {
      background: #232733;
      border: 1px solid var(--card-border);
      color: var(--text);
    }
    .btn-secondary:hover { background: #2f3445; }
    .input-box {
      background: var(--code-bg);
      border: 1px solid var(--card-border);
      color: var(--text);
      padding: 8px 12px;
      border-radius: 4px;
      font-size: 14px;
      outline: none;
    }
    .input-box:focus { border-color: var(--blood); }

    /* Modal */
    .modal-overlay {
      display: none;
      position: fixed;
      top: 0; left: 0; right: 0; bottom: 0;
      background: rgba(0,0,0,0.75);
      backdrop-filter: blur(4px);
      justify-content: center;
      align-items: center;
      z-index: 1000;
    }
    .modal-overlay.open { display: flex; }
    .modal {
      background: var(--card-bg);
      border: 1px solid var(--blood);
      border-radius: 8px;
      width: 90%;
      max-width: 600px;
      padding: 24px;
      box-shadow: 0 10px 30px rgba(0,0,0,0.8);
    }
    .modal-header {
      display: flex;
      justify-content: space-between;
      align-items: center;
      margin-bottom: 20px;
      border-bottom: 1px solid var(--card-border);
      padding-bottom: 12px;
    }
    .modal-header h2 { font-size: 18px; color: #fff; }
    .close-btn {
      background: transparent;
      border: none;
      color: var(--text-muted);
      font-size: 20px;
      cursor: pointer;
    }
    .modal-body { margin-bottom: 20px; }
    .form-group {
      margin-bottom: 14px;
    }
    .form-group label {
      display: block;
      color: var(--text-muted);
      font-size: 13px;
      margin-bottom: 6px;
    }
    .form-group input { width: 100%; }
    .modal-footer {
      display: flex;
      justify-content: flex-end;
      gap: 10px;
    }
  </style>
</head>
<body>
  <header>
    <div class="brand">
      <h1>Dark <span>Blood</span> Server Emulator</h1>
      <span class="badge badge-gold">Admin Console</span>
    </div>
    <div class="nav-tabs">
      <button class="nav-btn active" onclick="switchTab('overview')">Overview</button>
      <button class="nav-btn" onclick="switchTab('characters')">Characters</button>
      <button class="nav-btn" onclick="switchTab('opcodes')">Opcode Directory</button>
      <button class="nav-btn" onclick="switchTab('diagnostics')">Diagnostics</button>
    </div>
  </header>

  <main>
    <!-- OVERVIEW TAB -->
    <div id="tab-overview" class="tab-content active">
      <div class="grid-cards">
        <div class="card">
          <h3>Game Server (TCP 9400)</h3>
          <div id="game-status" class="value"><span class="badge badge-offline">Checking...</span></div>
          <div id="game-latency" style="font-size: 13px; color: var(--text-muted); margin-top: 8px;">--</div>
        </div>
        <div class="card">
          <h3>Relay Server (TCP 9401)</h3>
          <div id="relay-status" class="value"><span class="badge badge-offline">Checking...</span></div>
          <div id="relay-latency" style="font-size: 13px; color: var(--text-muted); margin-top: 8px;">--</div>
        </div>
        <div class="card">
          <h3>Active Characters</h3>
          <div id="stat-chars" class="value">0</div>
          <div id="stat-accounts" style="font-size: 13px; color: var(--text-muted); margin-top: 8px;">Across 0 accounts</div>
        </div>
        <div class="card">
          <h3>Opcodes Implemented</h3>
          <div id="stat-opcodes" class="value">0</div>
          <div id="stat-opcodes-total" style="font-size: 13px; color: var(--text-muted); margin-top: 8px;">out of 0 discovered</div>
        </div>
      </div>

      <div class="card" style="margin-bottom: 24px;">
        <h3 style="margin-bottom: 16px;">Quick Actions & System Info</h3>
        <div style="display: flex; gap: 12px; flex-wrap: wrap;">
          <button class="btn btn-secondary" onclick="runProbe('game')">Probe Game Server</button>
          <button class="btn btn-secondary" onclick="runProbe('relay')">Probe Relay Server</button>
          <button class="btn btn-secondary" onclick="refreshData()">Refresh Telemetry</button>
        </div>
      </div>
    </div>

    <!-- CHARACTERS TAB -->
    <div id="tab-characters" class="tab-content">
      <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 16px;">
        <h2>Character Accounts</h2>
        <button class="btn" onclick="refreshCharacters()">Reload</button>
      </div>
      <div class="card" style="margin-bottom: 16px;">
        <h3 style="margin-top:0;">Cash Shop Balance (cheat)</h3>
        <div style="display:flex; gap:8px; align-items:center; flex-wrap:wrap;">
          <span>Account <b>OfflinePlayer</b>: <b id="cash-value">--</b> cash</span>
          <input type="number" id="cash-amount" class="input-box" value="10000" style="width:140px;">
          <button class="btn" onclick="changeCash('add')">Add</button>
          <button class="btn btn-secondary" onclick="changeCash('set')">Set</button>
          <button class="btn btn-secondary" onclick="changeCash('set', 0)">Reset</button>
        </div>
        <div style="font-size:13px; color:var(--text-muted); margin-top:8px;">
          The client asks for the balance (2369) when the cash shop opens; reopen it to see the new value.
        </div>
      </div>
      <div class="table-container">
        <table>
          <thead>
            <tr>
              <th>ID</th>
              <th>Account</th>
              <th>Name</th>
              <th>Class</th>
              <th>Level</th>
              <th>Tutorial</th>
              <th>Items</th>
              <th>Quests</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody id="char-table-body">
            <tr><td colspan="9" style="text-align:center;">Loading characters...</td></tr>
          </tbody>
        </table>
      </div>
    </div>

    <!-- OPCODES TAB -->
    <div id="tab-opcodes" class="tab-content">
      <div style="display: flex; gap: 12px; margin-bottom: 16px; align-items: center;">
        <input type="text" id="opcode-search" class="input-box" placeholder="Search opcode name, ID, or hex..." style="flex:1;" oninput="filterOpcodes()">
        <select id="domain-filter" class="input-box" onchange="filterOpcodes()">
          <option value="">All Domains</option>
          <option value="eEGS">Game Server (eEGS)</option>
          <option value="eERC">Relay Server (eERC)</option>
          <option value="eECN">Channel / Square (eECN)</option>
          <option value="eEDB">Database (eEDB)</option>
          <option value="eELG">Login (eELG)</option>
        </select>
        <label style="display:flex; align-items:center; gap:6px; font-size:13px; color:var(--text-muted); cursor:pointer;">
          <input type="checkbox" id="implemented-only" onchange="filterOpcodes()"> Implemented Only
        </label>
      </div>
      <div class="table-container" style="max-height: 600px; overflow-y: auto;">
        <table>
          <thead>
            <tr>
              <th>ID</th>
              <th>Hex</th>
              <th>Name</th>
              <th>Domain</th>
              <th>Status</th>
            </tr>
          </thead>
          <tbody id="opcodes-table-body">
            <tr><td colspan="5" style="text-align:center;">Loading opcodes...</td></tr>
          </tbody>
        </table>
      </div>
    </div>

    <!-- DIAGNOSTICS TAB -->
    <div id="tab-diagnostics" class="tab-content">
      <div class="card">
        <h3 style="margin-bottom: 16px;">Server Diagnostics & Connectivity</h3>
        <p style="color:var(--text-muted); margin-bottom: 20px;">
          Direct socket probe verification against Dark Blood Game and Relay instances.
        </p>
        <div id="probe-results" style="background:var(--code-bg); padding:16px; border-radius:6px; font-family:monospace; font-size:13px; border:1px solid var(--card-border);">
          Ready for diagnostic requests.
        </div>
      </div>
    </div>
  </main>

  <!-- EDIT CHARACTER MODAL -->
  <div id="edit-modal" class="modal-overlay">
    <div class="modal">
      <div class="modal-header">
        <h2>Edit Character Stats (GM Tool)</h2>
        <button class="close-btn" onclick="closeModal()">&times;</button>
      </div>
      <div class="modal-body">
        <input type="hidden" id="edit-char-id">
        <div class="form-group">
          <label>Character Name</label>
          <input type="text" id="edit-char-name" class="input-box">
        </div>
        <div class="form-group">
          <label>Level (1 - 60)</label>
          <input type="number" id="edit-char-level" class="input-box" min="1" max="60">
        </div>
        <div class="form-group">
          <label style="display:flex; align-items:center; gap:8px;">
            <input type="checkbox" id="edit-char-tutorial"> Tutorial Cleared
          </label>
        </div>
      </div>
      <div class="modal-footer">
        <button class="btn btn-secondary" onclick="closeModal()">Cancel</button>
        <button class="btn" onclick="saveCharacter()">Save Changes</button>
      </div>
    </div>
  </div>

  <script>
    function switchTab(name) {
      document.querySelectorAll('.tab-content').forEach(el => el.classList.remove('active'));
      document.querySelectorAll('.nav-btn').forEach(el => el.classList.remove('active'));
      document.getElementById('tab-' + name).classList.add('active');
      event.target.classList.add('active');
      if (name === 'characters') refreshCharacters();
      if (name === 'opcodes') filterOpcodes();
    }

    async function refreshData() {
      try {
        const res = await fetch('/api/status');
        const data = await res.json();
        
        // Servers
        const gs = data.servers.game;
        document.getElementById('game-status').innerHTML = gs.status === 'ONLINE'
          ? '<span class="badge badge-online">ONLINE</span>'
          : '<span class="badge badge-offline">OFFLINE</span>';
        document.getElementById('game-latency').innerText = gs.latency_ms ? gs.latency_ms + ' ms latency' : 'Port 9400 unreachable';

        const rs = data.servers.relay;
        document.getElementById('relay-status').innerHTML = rs.status === 'ONLINE'
          ? '<span class="badge badge-online">ONLINE</span>'
          : '<span class="badge badge-offline">OFFLINE</span>';
        document.getElementById('relay-latency').innerText = rs.latency_ms ? rs.latency_ms + ' ms latency' : 'Port 9401 unreachable';

        // Stats
        document.getElementById('stat-chars').innerText = data.database.total_characters;
        document.getElementById('stat-accounts').innerText = 'Across ' + data.database.total_accounts + ' accounts';

        document.getElementById('stat-opcodes').innerText = data.opcodes.implemented;
        document.getElementById('stat-opcodes-total').innerText = 'out of ' + data.opcodes.total_discovered + ' discovered';
      } catch (err) {
        console.error('Failed to load status:', err);
      }
    }

    async function refreshCash() {
      try {
        const res = await fetch('/api/account/cash');
        const data = await res.json();
        document.getElementById('cash-value').textContent = data.cash.toLocaleString();
      } catch (err) {
        console.error('Failed to load cash:', err);
      }
    }

    async function changeCash(mode, fixed) {
      const amount = fixed !== undefined ? fixed : parseInt(document.getElementById('cash-amount').value, 10);
      if (isNaN(amount)) return;
      const res = await fetch('/api/account/cash', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ account: 'OfflinePlayer', [mode]: amount })
      });
      const data = await res.json();
      if (data.success) document.getElementById('cash-value').textContent = data.cash.toLocaleString();
    }

    async function refreshCharacters() {
      refreshCash();
      try {
        const res = await fetch('/api/characters');
        const chars = await res.json();
        const tbody = document.getElementById('char-table-body');
        if (!chars.length) {
          tbody.innerHTML = '<tr><td colspan="9" style="text-align:center;">No characters found.</td></tr>';
          return;
        }
        tbody.innerHTML = chars.map(c => `
          <tr>
            <td><strong>#${c.id}</strong></td>
            <td>${c.account}</td>
            <td style="color:#fff; font-weight:600;">${c.name}</td>
            <td><span class="badge badge-gold">${c.class_name}</span></td>
            <td><strong>Lv. ${c.level}</strong></td>
            <td>${c.tutorial_cleared ? '✅ Cleared' : '⏳ Pending'}</td>
            <td>${c.item_count} items</td>
            <td>${c.quests_active} active / ${c.quests_done} done</td>
            <td>
              <button class="btn btn-secondary" style="padding:4px 8px; font-size:12px;" onclick="openEditModal(${c.id}, '${c.name}', ${c.level}, ${c.tutorial_cleared})">Edit</button>
              <button class="btn" style="padding:4px 8px; font-size:12px; background:#8a1b1b;" onclick="deleteChar(${c.id})">Delete</button>
            </td>
          </tr>
        `).join('');
      } catch (err) {
        console.error('Failed to load characters:', err);
      }
    }

    function openEditModal(id, name, level, tutorial) {
      document.getElementById('edit-char-id').value = id;
      document.getElementById('edit-char-name').value = name;
      document.getElementById('edit-char-level').value = level;
      document.getElementById('edit-char-tutorial').checked = tutorial;
      document.getElementById('edit-modal').classList.add('open');
    }

    function closeModal() {
      document.getElementById('edit-modal').classList.remove('open');
    }

    async function saveCharacter() {
      const id = document.getElementById('edit-char-id').value;
      const name = document.getElementById('edit-char-name').value;
      const level = parseInt(document.getElementById('edit-char-level').value, 10);
      const tutorial = document.getElementById('edit-char-tutorial').checked;

      await fetch(`/api/character/${id}/modify`, {
        method: 'POST',
        headers: {'Content-Type': 'application/json'},
        body: JSON.stringify({name: name, level: level, tutorial_cleared: tutorial})
      });
      closeModal();
      refreshCharacters();
      refreshData();
    }

    async function deleteChar(id) {
      if (!confirm('Are you sure you want to delete character #' + id + '?')) return;
      await fetch(`/api/character/${id}`, { method: 'DELETE' });
      refreshCharacters();
      refreshData();
    }

    async function filterOpcodes() {
      const q = document.getElementById('opcode-search').value;
      const domain = document.getElementById('domain-filter').value;
      const impl = document.getElementById('implemented-only').checked;

      const params = new URLSearchParams();
      if (q) params.set('q', q);
      if (domain) params.set('domain', domain);
      if (impl) params.set('implemented', 'true');

      const res = await fetch('/api/opcodes?' + params.toString());
      const list = await res.json();
      const tbody = document.getElementById('opcodes-table-body');
      tbody.innerHTML = list.map(op => `
        <tr>
          <td><strong>${op.id}</strong></td>
          <td style="font-family:monospace; color:var(--text-muted);">${op.hex}</td>
          <td style="color:#fff; font-family:monospace;">${op.name}</td>
          <td><span class="badge badge-gold">${op.domain}</span></td>
          <td>${op.implemented ? '<span class="badge badge-online">Implemented</span>' : '<span class="badge badge-offline">Pending</span>'}</td>
        </tr>
      `).join('');
    }

    async function runProbe(target) {
      const el = document.getElementById('probe-results');
      el.innerText = `Connecting to ${target} server (127.0.0.1:${target === 'game' ? 9400 : 9401})...`;
      const res = await fetch('/api/test_probe', {
        method: 'POST',
        headers: {'Content-Type': 'application/json'},
        body: JSON.stringify({target: target})
      });
      const data = await res.json();
      el.innerText = JSON.stringify(data, null, 2);
      refreshData();
    }

    // Auto-refresh telemetry every 4 seconds
    refreshData();
    setInterval(refreshData, 4000);
  </script>
</body>
</html>
"""

