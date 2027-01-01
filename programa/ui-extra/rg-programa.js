/*
  Chiptune Player (programa) — Copyright (C) 2026 Luc Niemann — SPDX-License-Identifier: GPL-3.0-or-later
  Downloads dentro do programa: o que o site baixaria pelo navegador (áudio convertido, arquivo com tags,
  durações, playlists .m3u) é gravado pelo programa. No PC a pessoa escolhe onde (janela "Salvar como");
  no celular vai para a pasta Download/Chiptune Player.
*/
(function () {
  var T = null;
  try { T = (window.top && window.top.__TAURI__) || window.__TAURI__; } catch (e) { T = window.__TAURI__; }   // a da janela principal (no Windows o iframe também tem uma, mas os avisos só chegam na principal)
  if (!T || !T.core) return;
  function aviso(txt, erro) {
    var d = document.createElement('div');
    d.textContent = txt;
    d.style.cssText = 'position:fixed;left:50%;bottom:24px;transform:translateX(-50%);z-index:2147483647;max-width:90vw;' +
      'background:' + (erro ? '#3a0d0d' : '#0d2a12') + ';color:#d8ffd8;border:1px solid ' + (erro ? '#a33' : '#2f8f3f') + ';' +
      'border-radius:8px;padding:10px 16px;font:13px/1.35 sans-serif;box-shadow:0 4px 18px rgba(0,0,0,.6);word-break:break-all';
    (document.body || document.documentElement).appendChild(d);
    setTimeout(function () { d.remove(); }, erro ? 7000 : 5000);
  }
  var pt = !/^en/i.test((window.rgI18n && rgI18n.lang) || navigator.language || 'pt');
  var ANDROID = /Android/i.test(navigator.userAgent);
  // PC: janela "Salvar como" do sistema, abrindo na última pasta usada (na 1ª vez, Downloads/Chiptune Player).
  // Celular: grava direto em Download/Chiptune Player. Devolve o caminho escolhido, '' (padrão) ou null (cancelou)
  function ondeSalvar(nome) {
    if (ANDROID) return Promise.resolve('');
    var ult = null; try { ult = localStorage.getItem('rgPastaSalvar'); } catch (e) {}
    return (ult ? Promise.resolve(ult) : T.core.invoke('pasta_salvar')).then(function (dir) {
      var s = /\\/.test(dir) && !/\//.test(dir) ? '\\' : '/';
      var ext = (/\.([A-Za-z0-9]{1,8})$/.exec(nome || '') || [])[1];
      var op = { title: pt ? 'Salvar como' : 'Save as', defaultPath: dir.replace(/[\\/]+$/, '') + s + nome };
      if (ext) op.filters = [{ name: ext.toUpperCase(), extensions: [ext] }, { name: pt ? 'Todos os arquivos' : 'All files', extensions: ['*'] }];
      return T.core.invoke('plugin:dialog|save', { options: op });
    }).then(function (c) {
      if (!c) return null;
      try { localStorage.setItem('rgPastaSalvar', String(c).replace(/[\\/][^\\/]*$/, '')); } catch (e) {}
      return c;
    }, function () { return ''; });   // janela indisponível: salva na pasta padrão
  }
  function salvar(href, nome) {
    nome = nome || 'arquivo';
    // os bytes primeiro: o site libera o link do arquivo (blob:) logo depois do clique, e a janela espera a pessoa
    return fetch(href).then(function (r) { return r.arrayBuffer(); }).then(function (b) {
      return ondeSalvar(nome).then(function (onde) {
        if (onde === null) return;
        var h = { 'rg-nome': encodeURIComponent(nome) };
        if (onde) h['rg-caminho'] = encodeURIComponent(onde);
        return T.core.invoke('salvar_arquivo', new Uint8Array(b), { headers: h }).then(function (c) { aviso((pt ? 'Salvo em ' : 'Saved to ') + c); });
      });
    }).catch(function (e) { if (ANDROID && window.rgAndroidPede) window.rgAndroidPede('acesso_arquivos'); aviso((pt ? 'Não deu para salvar: ' : 'Could not save: ') + e, true); });
  }
  function eDownload(a) { return a && a.download && /^(blob:|data:)/.test(a.href || ''); }
  var clique = HTMLAnchorElement.prototype.click;
  HTMLAnchorElement.prototype.click = function () {
    if (eDownload(this)) { salvar(this.href, this.download); return; }
    return clique.apply(this, arguments);
  };
  document.addEventListener('click', function (e) {
    var a = e.target && e.target.closest && e.target.closest('a[download]');
    if (eDownload(a)) { e.preventDefault(); e.stopPropagation(); salvar(a.href, a.download); }
  }, true);
})();

/*
  Pastas e arquivos do computador/celular: o seletor de pastas do Chrome (showDirectoryPicker) não existe no
  Linux nem no Android, então o programa faz o mesmo papel — o Chiptune Player lê pastas inteiras de música.
  No PC abre a janela de pastas do sistema; no celular, uma lista de pastas aqui mesmo.
*/
(function () {
  if (window !== window.top) return;
  var T = window.__TAURI__;
  if (!T || !T.core) return;
  var inv = T.core.invoke, ANDROID = /Android/i.test(navigator.userAgent);
  var pt = !/^en/i.test((window.rgI18n && rgI18n.lang) || navigator.language || 'pt');
  function L(a, b) { return pt ? a : b; }
  var SEP = /^[A-Za-z]:\\/.test('') ? '\\' : '/';
  function junta(c, n) { var s = /\\/.test(c) && !/\//.test(c) ? '\\' : '/'; return c.replace(/[\\/]+$/, '') + s + n; }
  function ok() { return Promise.resolve('granted'); }
  // os métodos ficam no protótipo: o Chiptune Player guarda a pasta no IndexedDB (só os dados viajam: tipo,
  // nome e caminho) e, ao abrir o programa de novo, rgHandleDe devolve a pasta pronta para usar
  // Android, versão da Play Store: as pastas e os arquivos são os que a pessoa escolhe no seletor do próprio Android
  // (sem a permissão de "todos os arquivos"). A ponte é window.RgSaf (Arquivos.kt); o "caminho" é "saf:pasta|documento".
  // No APK do site as pastas seguem pela lista daqui; "Abrir arquivo" usa o seletor do Android nas duas versões.
  var PONTE = ANDROID && window.RgSaf || null, SAF = window.RG_LOJA && PONTE || null, safEspera = null;
  function eSaf(c) { return String(c).indexOf('saf:') === 0; }
  function falta(m) { var e = new Error(m); e.name = 'NotFoundError'; return e; }
  function safListar(c) {
    return new Promise(function (sim, nao) { setTimeout(function () {
      var r = null; try { r = JSON.parse(PONTE.listar(c)); } catch (e) {}
      if (r) sim(r); else nao(falta(L('A pasta não está mais acessível: abra ela de novo.', 'The folder is no longer accessible: open it again.')));
    }, 0); });
  }
  function safAcha(c, n, dir) { return safListar(c).then(function (r) { for (var i = 0; i < r.length; i++) if (r[i].n === n && !!r[i].d === dir) return r[i]; throw falta(n); }); }
  function safLer(c) {
    return new Promise(function (sim, nao) { setTimeout(function () {
      var s = ''; try { s = PONTE.ler(c); } catch (e) {}
      if (!s) return nao(falta(L('O arquivo não está mais acessível: abra a pasta de novo.', 'The file is no longer accessible: open the folder again.')));
      var b = atob(s.slice(1)), u = new Uint8Array(b.length); for (var i = 0; i < b.length; i++) u[i] = b.charCodeAt(i); sim(u);
    }, 0); });
  }
  function safPede(soPasta) {
    if (safEspera) { safEspera.nao(aborta()); safEspera = null; }
    return new Promise(function (sim, nao) { safEspera = { sim: sim, nao: nao }; if (soPasta) PONTE.escolherPasta(); else PONTE.escolherArquivos(); });
  }
  window.rgSafEscolhido = function (r) { var e = safEspera; safEspera = null; if (e) { if (r === 'sem') { var x = new Error('sem seletor'); x.name = 'SemSeletor'; e.nao(x); } else if (r && r.length) e.sim(r); else e.nao(aborta()); } };
  function Arq(c, nome) { this.kind = 'file'; this.name = nome; this.rgCaminho = c; }
  Arq.prototype.queryPermission = ok; Arq.prototype.requestPermission = ok;
  Arq.prototype.getFile = function () { var nome = this.name; if (eSaf(this.rgCaminho)) return safLer(this.rgCaminho).then(function (b) { return new File([b], nome); }); return inv('ler_arquivo', { caminho: this.rgCaminho }).then(function (b) { return new File([b instanceof ArrayBuffer ? b : new Uint8Array(b)], nome); }); };
  function Pasta(c, nome) { this.kind = 'directory'; this.name = nome; this.rgCaminho = c; }
  Pasta.prototype.queryPermission = ok; Pasta.prototype.requestPermission = ok;
  Pasta.prototype.values = function () {
    var c = this.rgCaminho, lst = null, i = 0;
    var p = eSaf(c) ? safListar(c).then(function (r) { lst = r.map(function (x) { return x.d ? pasta(x.c, x.n) : arq(x.c, x.n); }); }) : inv('listar_pasta', { caminho: c }).then(function (r) {
      lst = r.dirs.map(function (d) { return pasta(junta(c, d), d); }).concat(r.arqs.map(function (a) { return arq(junta(c, a.n), a.n); }));
    });
    var it = { next: function () { return p.then(function () { return i < lst.length ? { done: false, value: lst[i++] } : { done: true, value: undefined }; }); } };
    if (typeof Symbol !== 'undefined' && Symbol.asyncIterator) it[Symbol.asyncIterator] = function () { return it; };
    return it;
  };
  Pasta.prototype.entries = function () { var v = this.values(); return { next: function () { return v.next().then(function (r) { return r.done ? r : { done: false, value: [r.value.name, r.value] }; }); } }; };
  Pasta.prototype.getDirectoryHandle = function (n) { if (eSaf(this.rgCaminho)) return safAcha(this.rgCaminho, n, true).then(function (x) { return pasta(x.c, x.n); }); return Promise.resolve(pasta(junta(this.rgCaminho, n), n)); };
  Pasta.prototype.getFileHandle = function (n) { if (eSaf(this.rgCaminho)) return safAcha(this.rgCaminho, n, false).then(function (x) { return arq(x.c, x.n); }); return Promise.resolve(arq(junta(this.rgCaminho, n), n)); };
  function arq(c, nome) { return new Arq(c, nome); }
  function pasta(c, nome) { return new Pasta(c, nome); }
  function nomeDe(c) { return String(c).replace(/[\\/]+$/, '').split(/[\\/]/).pop() || c; }
  window.rgHandleDe = function (h) { return h.kind === 'directory' ? pasta(h.rgCaminho, h.name) : arq(h.rgCaminho, h.name); };

  // ── escolher (PC: janela do sistema; celular: lista aqui) ──
  function dialogo(op) { return inv('plugin:dialog|open', { options: op }); }
  function aborta() { var e = new Error('cancelado'); e.name = 'AbortError'; return e; }
  // com o joystick em uso (Batocera, Raspberry Pi): a lista daqui no lugar da janela do sistema
  function joy() { return window.rgJoyEm && Date.now() - window.rgJoyEm < 3000; }
  window.showDirectoryPicker = function () {
    if (!ANDROID && !joy()) return dialogo({ directory: true, multiple: false, title: L('Pasta de músicas', 'Music folder') }).then(function (c) {
      if (!c) throw aborta(); return pasta(c, nomeDe(c));
    });
    if (SAF) return safPede(true).then(function (r) { return pasta(r[0].c, r[0].n); });
    return escolher(true).then(function (c) { return pasta(c, nomeDe(c)); });
  };
  window.showOpenFilePicker = function (o) {
    if (!ANDROID && !joy()) return dialogo({ multiple: !(o && o.multiple === false), directory: false, title: L('Músicas', 'Music') }).then(function (cs) {
      if (!cs || (Array.isArray(cs) && !cs.length)) throw aborta();
      return (Array.isArray(cs) ? cs : [cs]).map(function (c) { return arq(c, nomeDe(c)); });
    });
    function lista() { return escolher(false).then(function (cs) { return cs.map(function (c) { return arq(c, nomeDe(c)); }); }); }
    if (!PONTE) return lista();
    // aparelho sem o seletor do Android (algumas TVs): a lista daqui
    return safPede(false).then(function (r) { return r.map(function (x) { return arq(x.c, x.n); }); }, function (e) { if (e && e.name === 'SemSeletor' && !SAF) return lista(); throw e; });
  };

  // lista de pastas do celular: toque numa pasta para entrar; "Usar esta pasta" (ou marque arquivos e "Abrir")
  function escolher(soPasta) {
    return new Promise(function (resolve, reject) {
      var ov = document.createElement('div'); ov.id = 'rg-escolher';
      ov.style.cssText = 'position:fixed;inset:0;z-index:2147483600;background:#050a05;color:#c8f5c8;display:flex;flex-direction:column;font:15px/1.3 sans-serif';
      ov.innerHTML = '<div style="display:flex;gap:8px;align-items:center;padding:10px;border-bottom:1px solid #1f3a1f">' +
        '<button data-a="sobe" style="background:#0d1f0d;color:#9f9;border:1px solid #2a5a2a;border-radius:6px;padding:8px 12px">&#8593;</button>' +
        '<div data-c style="flex:1;font-size:12px;color:#7fbf7f;word-break:break-all"></div>' +
        '<button data-a="x" style="background:none;color:#9f9;border:none;font-size:22px;padding:4px 10px">&#10005;</button></div>' +
        '<div data-l style="flex:1;overflow:auto"></div>' +
        '<div style="display:flex;gap:8px;padding:10px;border-top:1px solid #1f3a1f"><button data-a="ok" style="flex:1;background:#123f12;color:#cfc;border:1px solid #3a8a3a;border-radius:8px;padding:12px;font-weight:700"></button></div>';
      document.body.appendChild(ov);
      var cur = null, marcados = {}, iniciais = [];
      var bOk = ov.querySelector('[data-a=ok]');
      function rotulo() { var n = Object.keys(marcados).length; bOk.textContent = n ? L('Abrir ' + n + ' arquivo(s)', 'Open ' + n + ' file(s)') : !soPasta ? L('Escolha um arquivo', 'Choose a file') : cur ? L('Usar esta pasta', 'Use this folder') : L('Escolha uma pasta', 'Choose a folder'); bOk.disabled = !n && (!soPasta || !cur); bOk.style.opacity = bOk.disabled ? 0.5 : 1; }
      function item(txt, ico, fn, on) {
        var d = document.createElement('div'); d.style.cssText = 'padding:14px 16px;border-bottom:1px solid #0f1f0f;display:flex;gap:10px;align-items:center;cursor:pointer' + (on ? ';background:#123012' : '');
        d.innerHTML = '<span style="width:22px;text-align:center">' + ico + '</span><span style="flex:1;word-break:break-all"></span>'; d.lastChild.textContent = txt; d.onclick = fn; return d;
      }
      function abre(c) {
        var l = ov.querySelector('[data-l]'); l.innerHTML = '<div style="padding:16px;color:#6a6">' + L('Lendo...', 'Reading...') + '</div>';
        if (c == null) {
          cur = null; ov.querySelector('[data-c]').textContent = soPasta ? L('Escolha onde estão as músicas', 'Choose where your music is') : L('Entre na pasta e toque no arquivo', 'Go into the folder and tap the file'); l.innerHTML = '';
          iniciais.forEach(function (p) { l.appendChild(item(p, '&#128193;', function () { abre(p); })); }); rotulo(); return;
        }
        inv('listar_pasta', { caminho: c }).then(function (r) {
          cur = c; marcados = {}; ov.querySelector('[data-c]').textContent = c; l.innerHTML = '';
          r.dirs.forEach(function (d) { l.appendChild(item(d, '&#128193;', function () { abre(junta(c, d)); })); });
          if (!soPasta) r.arqs.forEach(function (a) {
            var k = junta(c, a.n), el = item(a.n, '&#9835;', function () { if (marcados[k]) delete marcados[k]; else marcados[k] = 1; el.style.background = marcados[k] ? '#123012' : ''; rotulo(); });
            l.appendChild(el);
          });
          else if (r.arqs.length) { var x = document.createElement('div'); x.style.cssText = 'padding:12px 16px;color:#6a6;font-size:13px'; x.textContent = r.arqs.length + L(' arquivo(s) nesta pasta', ' file(s) in this folder'); l.appendChild(x); }
          rotulo();
        }, function (e) {
          l.innerHTML = '';
          var m = document.createElement('div'); m.style.cssText = 'padding:16px;line-height:1.5';
          if (!ANDROID) { m.textContent = L('Não deu para ler esta pasta: ', 'Could not read this folder: ') + e; l.appendChild(m); return; }
          m.textContent = L('O Android não deixou ler esta pasta. Toque em "Liberar acesso", ative "Permitir acesso para gerenciar todos os arquivos" para o Chiptune Player e volte aqui.',
            'Android did not allow reading this folder. Tap "Allow access", turn on "Allow access to manage all files" for Chiptune Player and come back.');
          var b = document.createElement('button'); b.textContent = L('Liberar acesso', 'Allow access');
          b.style.cssText = 'display:block;margin:14px 0;background:#123f12;color:#cfc;border:1px solid #3a8a3a;border-radius:8px;padding:12px 18px';
          b.onclick = function () { window.rgAndroidPede('acesso_arquivos'); };
          m.appendChild(b); l.appendChild(m);
          var t = setInterval(function () { if (!ov.parentNode) return clearInterval(t); if (document.visibilityState === 'visible') inv('listar_pasta', { caminho: c }).then(function () { clearInterval(t); abre(c); }, function () {}); }, 2000);
        });
      }
      ov.addEventListener('click', function (e) {
        var b = e.target.closest('button'); if (!b) return; var a = b.getAttribute('data-a');
        if (a === 'x') { ov.remove(); reject(aborta()); }
        else if (a === 'sobe') { if (!cur || iniciais.indexOf(cur) >= 0) abre(null); else abre(cur.replace(/[\\/][^\\/]+[\\/]?$/, '') || '/'); }
        else if (a === 'ok') { var ks = Object.keys(marcados); if (!soPasta && ks.length) { ov.remove(); resolve(ks); } else if (cur && soPasta) { ov.remove(); resolve(cur); } else if (cur && !soPasta) { /* nada marcado: entra como pasta não vale aqui */ } }
      });
      inv('pastas_iniciais').then(function (v) { iniciais = v || []; abre(null); });
    });
  }

  // pedidos ao Android (o programa do Android lê esta fila: abrir a tela de permissão, aviso de música)
  var fila = [];
  window.rgAndroidPede = function (p) { fila.push(p); };
  window.rgAndroidFila = function () { var r = { pedidos: fila.splice(0), midia: window.rgMidiaEstado || null, pos: null }; try { r.pos = window.rgMidiaPos ? window.rgMidiaPos() : null; } catch (e) {} return JSON.stringify(r); };
})();

/* Diário: erros da interface vão para o diário do programa; 5 toques no número da versão (canto de baixo) mostram tudo */
(function () {
  var T = null;
  try { T = (window.top && window.top.__TAURI__) || window.__TAURI__; } catch (e) { T = window.__TAURI__; }
  if (!T || !T.core) return;
  function log(m) { try { T.core.invoke('rg_log', { msg: String(m).slice(0, 600) }); } catch (e) {} }
  var onde = window === window.top ? 'tela' : 'conversor';
  window.addEventListener('error', function (e) { log('[' + onde + '] erro: ' + (e.message || e) + (e.filename ? ' (' + String(e.filename).split('/').pop() + ':' + e.lineno + ')' : '')); });
  window.addEventListener('unhandledrejection', function (e) { log('[' + onde + '] erro: ' + (e.reason && (e.reason.message || e.reason))); });
  ['error', 'warn'].forEach(function (k) { var o = console[k]; console[k] = function () { try { log('[' + onde + '] ' + k + ': ' + Array.prototype.map.call(arguments, function (a) { return a && a.message || String(a); }).join(' ')); } catch (e) {} return o.apply(console, arguments); }; });
  if (window !== window.top) return;
  var toques = 0, tempo = 0;
  document.addEventListener('click', function (e) {
    var v = document.getElementById('rg-versao'); if (!v) return;
    var r = v.getBoundingClientRect();
    if (e.clientX < r.left - 20 || e.clientY < r.top - 20) return;
    var agora = Date.now(); toques = agora - tempo < 1500 ? toques + 1 : 1; tempo = agora;
    if (toques < 5) return; toques = 0;
    T.core.invoke('diario').then(function (txt) {
      var ov = document.createElement('div');
      ov.style.cssText = 'position:fixed;inset:0;z-index:2147483647;background:#020602;color:#9f9;display:flex;flex-direction:column;font:11px/1.4 monospace';
      ov.innerHTML = '<div style="display:flex;gap:8px;padding:8px;border-bottom:1px solid #1f3a1f"><b style="flex:1;padding:6px">Diário do Chiptune Player</b>' +
        '<button data-a="c" style="background:#123f12;color:#cfc;border:1px solid #3a8a3a;border-radius:6px;padding:6px 12px">Copiar</button>' +
        '<button data-a="x" style="background:none;color:#9f9;border:1px solid #2a5a2a;border-radius:6px;padding:6px 12px">Fechar</button></div><pre style="flex:1;overflow:auto;margin:0;padding:8px;white-space:pre-wrap;word-break:break-all"></pre>';
      ov.querySelector('pre').textContent = (navigator.userAgent + '\n' + (document.getElementById('rg-versao') || {}).textContent + '\n\n' + (txt || '(vazio)'));
      ov.addEventListener('click', function (ev) {
        var b = ev.target.closest('button'); if (!b) return;
        if (b.getAttribute('data-a') === 'x') ov.remove();
        else { var t = ov.querySelector('pre').textContent; (navigator.clipboard ? navigator.clipboard.writeText(t) : Promise.reject()).then(function () { b.textContent = 'Copiado!'; }, function () { var s = document.createRange(); s.selectNodeContents(ov.querySelector('pre')); var g = getSelection(); g.removeAllRanges(); g.addRange(s); }); }
      });
      document.body.appendChild(ov);
    });
  }, true);
})();

/*
  Android (celular com teclado, TV com controle remoto): as setas andam pela tela. O botão mais perto na
  direção da seta ganha o destaque verde e o OK (Enter) aperta. Antes as setas iam para os atalhos do player
  (↑↓ volume, ←→ avançar a música) e o controle da TV ficava preso no volume.
*/
(function () {
  var ANDROID = /Android/i.test(navigator.userAgent), PC = !ANDROID && window.__TAURI__ && window.__TAURI__.event;
  if (window !== window.top || !(ANDROID || PC)) return;
  if (ANDROID) window.rgSetasNavegam = true;   // no PC as setas do teclado seguem nos atalhos do player: quem anda é o joystick
  var st = document.createElement('style');
  st.textContent = '.rg-dpad{outline:2px solid #39ff14!important;outline-offset:2px;box-shadow:0 0 10px rgba(57,255,20,.65)!important;border-radius:3px}';
  (document.head || document.documentElement).appendChild(st);
  var atual = null;
  function texto(el) { var t = el && el.tagName; return t === 'INPUT' && !/^(button|checkbox|radio|range|submit)$/i.test(el.type || 'text') || t === 'TEXTAREA' || t === 'SELECT' || (el && el.isContentEditable); }
  function visivel(r) { return r.width > 2 && r.height > 2; }
  function naTela(r) { return r.bottom > 0 && r.right > 0 && r.top < innerHeight && r.left < innerWidth; }
  // o que dá para apertar: botões, links, campos e tudo com a mãozinha do mouse (itens da lista, canais, abas)
  function alvos() {
    // em tela cheia, só o que está nela; na janela expandida vale também o que está fora da tela (rola até lá);
    // menu ou janelinha aberta por cima (MAIS, timer...): o que ela cobre não conta
    var ex = document.querySelector('#rexp.open'), ch = document.querySelector('#rexp.visfull .rexp-vis,#rexp.scfull .rexp-sc');
    var meio = document.elementFromPoint(innerWidth / 2, innerHeight / 2), modal = !!(ex && meio && !ex.contains(meio));
    var out = [], els = (ch && !modal ? ch : document.body).querySelectorAll('*');
    for (var i = 0; i < els.length; i++) {
      var el = els[i], tg = el.tagName;
      if (tg === 'CANVAS' || tg === 'svg' || tg === 'path' || tg === 'SCRIPT' || tg === 'STYLE' || el.closest('svg')) continue;
      var ok = tg === 'BUTTON' || tg === 'INPUT' || tg === 'SELECT' || tg === 'TEXTAREA' || (tg === 'A' && el.href);
      var cs = null;
      if (!ok) { cs = getComputedStyle(el); if (cs.cursor !== 'pointer') continue; var p = el.parentElement; if (p && getComputedStyle(p).cursor === 'pointer') continue; }
      if (el.disabled || el.classList.contains('rvol-segs')) continue;   // a régua do volume não (o OK nela zerava o volume): o controle da TV tem os botões de volume
      var r = el.getBoundingClientRect(); if (!visivel(r)) continue;
      cs = cs || getComputedStyle(el); if (cs.visibility === 'hidden' || +cs.opacity === 0 || cs.pointerEvents === 'none') continue;
      // só o que está por cima (o player pequeno fica atrás da janela expandida)
      if (naTela(r)) {
        var px = Math.min(innerWidth - 1, Math.max(0, r.left + r.width / 2)), py = Math.min(innerHeight - 1, Math.max(0, r.top + r.height / 2));
        var hit = document.elementFromPoint(px, py); if (!hit || (!(el === hit || el.contains(hit)) && !hit.closest('#rg-versao'))) continue;
      } else if (!ex || modal || ch || !ex.contains(el)) continue;
      out.push({ el: el, r: r });
    }
    // menu ou janelinha aberta (fora da janela expandida): as setas ficam só nela
    if (ex) { var m = out.filter(function (c) { return !ex.contains(c.el) && !c.el.closest('#rg-versao'); }); if (m.length) return m; }
    return out;
  }
  function marca(el) {
    if (atual && atual !== el) atual.classList.remove('rg-dpad');
    atual = el; if (!el) return;
    el.classList.add('rg-dpad');
    if (el.tabIndex < 0 && !el.hasAttribute('tabindex')) el.setAttribute('tabindex', '-1');
    try { el.focus({ preventScroll: true }); } catch (e) {}
    try { el.scrollIntoView({ block: 'center', inline: 'nearest' }); } catch (e) {}
  }
  function anda(dir) {
    var lst = alvos(); if (!lst.length) return;
    var de = atual && document.contains(atual) ? atual : (document.activeElement && document.activeElement !== document.body ? document.activeElement : null);
    if (de && !lst.some(function (c) { return c.el === de; }) && lst.every(function (c) { return !document.querySelector('#rexp.open') || !document.querySelector('#rexp').contains(c.el); })) de = null;   // o menu acabou de abrir: começa no primeiro item
    if (!de) {
      lst.sort(function (a, b) { return a.r.top - b.r.top || a.r.left - b.r.left; });
      var lista = PC && lst.filter(function (c) { return c.el.closest('.rexp-lw,.rexp-panel') && c.r.left < innerWidth * 0.3 && c.el.tagName !== 'INPUT'; })[0];   // joystick: começa na lista de músicas
      return marca((lista || lst[0]).el);
    }
    var o = de.getBoundingClientRect(), ox = o.left + o.width / 2, oy = o.top + o.height / 2, melhor = null, nota = 1e12;
    lst.forEach(function (c) {
      if (c.el === de || de.contains(c.el) || c.el.contains(de)) return;
      var r = c.r, cx = r.left + r.width / 2, cy = r.top + r.height / 2, frente, lado;
      if (dir === 'd') { frente = r.left - o.right; lado = Math.max(0, Math.max(r.top - o.bottom, o.top - r.bottom)); if (cx <= ox) return; }
      else if (dir === 'e') { frente = o.left - r.right; lado = Math.max(0, Math.max(r.top - o.bottom, o.top - r.bottom)); if (cx >= ox) return; }
      else if (dir === 'b') { frente = r.top - o.bottom; lado = Math.max(0, Math.max(r.left - o.right, o.left - r.right)); if (cy <= oy) return; }
      else { frente = o.top - r.bottom; lado = Math.max(0, Math.max(r.left - o.right, o.left - r.right)); if (cy >= oy) return; }
      var n = Math.max(0, frente) + lado * 3 + Math.abs((dir === 'd' || dir === 'e') ? cy - oy : cx - ox) * 0.3;
      if (n < nota) { nota = n; melhor = c.el; }
    });
    if (melhor) marca(melhor);
    else if ((dir === 'd' || dir === 'e') && de.closest('.rgr-pop')) { marca(document.querySelector('#rexp .rmais-btn')); document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })); }   // ← ou → na beirada fecha o menu
    else if (dir === 'b' || dir === 'c') { var pn = de.closest('.rexp-panel,.rexp-lw') || document.scrollingElement; if (pn) pn.scrollBy(0, dir === 'b' ? 160 : -160); }
  }
  var DIR = { ArrowRight: 'd', ArrowLeft: 'e', ArrowDown: 'b', ArrowUp: 'c' };
  if (PC) return joystick();
  window.addEventListener('keydown', function (e) {
    var d = DIR[e.key];
    if (d) {
      if (texto(e.target) && (d === 'd' || d === 'e')) return;   // dentro de um campo de texto, ←→ andam no texto
      // na barra de tempo, ←→ voltam e avançam a música (o atalho do player: 5 s)
      if (atual && document.contains(atual) && /(^|\s)(rexp-bar|rbar)(\s|$)/.test(atual.className) && (d === 'd' || d === 'e')) return;
      e.preventDefault(); e.stopPropagation(); anda(d); return;
    }
    if ((e.key === 'Enter' || e.key === ' ') && atual && document.contains(atual) && !texto(atual)) {
      var tg = atual.tagName;
      if (tg !== 'BUTTON' && tg !== 'A' && tg !== 'INPUT') { e.preventDefault(); e.stopPropagation(); atual.click(); }
    }
  }, true);
  // tocar na tela tira o destaque (volta quando usar as setas de novo)
  window.addEventListener('pointerdown', function (e) { if (e.pointerType !== 'mouse' && atual) { atual.classList.remove('rg-dpad'); atual = null; } }, true);

  // ── joystick (PC, Raspberry Pi, Batocera): joystick.rs lê o controle e manda "rg-joy" ──
  function joystick() {
    function tecla(k) { (document.activeElement || document.body).dispatchEvent(new KeyboardEvent('keydown', { key: k, code: k, bubbles: true, cancelable: true })); }
    function vivo() { return atual && document.contains(atual) && visivel(atual.getBoundingClientRect()); }
    function barra() { return vivo() && /(^|\s)(rexp-bar|rbar)(\s|$)/.test(atual.className); }
    function acao(a) { window.__TAURI__.event.emit('rg-atalho', a); }
    function muda(el) { el.dispatchEvent(new Event('input', { bubbles: true })); el.dispatchEvent(new Event('change', { bubbles: true })); }
    function regua() { return vivo() && atual.tagName === 'INPUT' && atual.type === 'range'; }
    window.__TAURI__.event.listen('rg-joy', function (ev) {
      var a = String(ev.payload || ''), d = { c: 'c', b: 'b', e: 'e', d: 'd' }[a];
      window.rgJoyEm = Date.now();   // "abrir pasta" usa a lista daqui, que o controle alcança (a janela do sistema não)
      if (d) {
        if ((d === 'd' || d === 'e') && barra()) return acao(d === 'd' ? 'fwd' : 'back');
        if ((d === 'd' || d === 'e') && regua()) { if (d === 'd') atual.stepUp(); else atual.stepDown(); return muda(atual); }
        if (atual && !vivo()) { atual.classList.remove('rg-dpad'); atual = null; try { document.activeElement.blur(); } catch (e) {} }
        return anda(d);
      }
      if (a === 'ok') {
        if (!vivo()) return anda('b');
        if (atual.tagName === 'SELECT') { atual.selectedIndex = (atual.selectedIndex + 1) % atual.options.length; return muda(atual); }
        if (texto(atual)) return letras(atual);
        return atual.click();
      }
      if (a === 'volta') {
        var jan = document.getElementById('rg-joy-tec') || document.getElementById('rg-escolher');
        if (jan) return jan.querySelector('[data-a=x]').click();
        return tecla('Escape');
      }
      if (a === 'tempo') { var b = document.querySelector('#rexp.open .rexp-bar') || document.querySelector('.rbar'); if (b) marca(b); return; }
      acao(a);   // toggle, next, prev, volup, voldown
    });
    // mexeu no mouse: o destaque sai
    window.addEventListener('mousedown', function (e) { if (e.isTrusted && atual) { atual.classList.remove('rg-dpad'); atual = null; } }, true);
    // teclado na tela, para a busca
    function letras(campo) {
      var pt = !/^en/i.test((window.rgI18n && rgI18n.lang) || navigator.language || 'pt');
      var ov = document.createElement('div'); ov.id = 'rg-joy-tec';
      ov.style.cssText = 'position:fixed;inset:0;z-index:2147483600;background:rgba(0,8,0,.93);display:flex;align-items:center;justify-content:center;font:18px sans-serif;color:#cfc';
      var bt = 'min-width:52px;height:48px;background:#0d2a12;color:#d8ffd8;border:1px solid #2f8f3f;border-radius:8px;font:700 18px sans-serif;cursor:pointer';
      var h = '<div style="display:flex;flex-direction:column;gap:8px;align-items:center"><div data-t style="min-width:420px;min-height:28px;padding:10px 14px;border:1px solid #39ff14;border-radius:8px;white-space:pre"></div>';
      ['1234567890', 'qwertyuiop', 'asdfghjkl-', "zxcvbnm.'&"].forEach(function (l) { h += '<div style="display:flex;gap:6px">' + l.split('').map(function (c) { return '<button data-k="' + (c === '&' ? '&amp;' : c) + '" style="' + bt + '">' + (c === '&' ? '&amp;' : c.toUpperCase()) + '</button>'; }).join('') + '</div>'; });
      h += '<div style="display:flex;gap:6px"><button data-a="x" style="' + bt + ';padding:0 14px">' + (pt ? 'Voltar' : 'Back') + '</button><button data-k=" " style="' + bt + ';width:190px">' + (pt ? 'Espaço' : 'Space') + '</button><button data-a="ap" style="' + bt + ';padding:0 14px">' + (pt ? 'Apagar' : 'Delete') + '</button><button data-a="ok" style="' + bt + ';padding:0 18px;background:#14521c">OK</button></div></div>';
      ov.innerHTML = h; document.body.appendChild(ov);
      var v = campo.value || '', vis = ov.querySelector('[data-t]');
      function mostra() { vis.textContent = v + '_'; campo.value = v; campo.dispatchEvent(new Event('input', { bubbles: true })); }
      function fecha() { ov.remove(); marca(campo); }
      ov.addEventListener('click', function (e) {
        var b = e.target.closest('button'); if (!b) return; e.stopPropagation();
        var k = b.getAttribute('data-k'), a = b.getAttribute('data-a');
        if (k != null) v += k; else if (a === 'ap') v = v.slice(0, -1);
        else { fecha(); if (a === 'ok') { campo.dispatchEvent(new Event('change', { bubbles: true })); campo.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', code: 'Enter', bubbles: true, cancelable: true })); } return; }
        mostra();
      });
      vis.textContent = v + '_'; marca(ov.querySelector('[data-k=g]'));
    }
  }
})();

/* Atualização: enquanto baixa a versão nova, uma faixa embaixo mostra quanto falta (o programa manda o aviso "rg-atualiza") */
(function () {
  if (window !== window.top) return;
  var T = window.__TAURI__, d = null; if (!T || !T.event) return;
  T.event.listen('rg-atualiza', function (ev) {
    var p = +ev.payload; if (p < 0) { if (d) d.remove(); d = null; return; }
    if (!d) {
      d = document.createElement('div');
      d.style.cssText = 'position:fixed;left:50%;bottom:24px;transform:translateX(-50%);z-index:2147483647;min-width:260px;background:#0d2a12;color:#d8ffd8;border:1px solid #2f8f3f;border-radius:8px;padding:10px 16px;font:13px/1.35 sans-serif;box-shadow:0 4px 18px rgba(0,0,0,.6)';
      d.innerHTML = '<div></div><div style="height:4px;background:#123a18;margin-top:8px;border-radius:2px"><div style="height:4px;width:0;background:#39ff14;border-radius:2px"></div></div>';
      document.body.appendChild(d);
    }
    var pt = !/^en/i.test((window.rgI18n && rgI18n.lang) || navigator.language || 'pt');
    d.firstChild.textContent = p >= 100 ? (pt ? 'Instalando…' : 'Installing…') : (pt ? 'Baixando a versão nova: ' : 'Downloading the new version: ') + p + '%';
    d.lastChild.firstChild.style.width = p + '%';
  });
})();

/*
  Busca por voz no PC (voz.rs): abre uma janelinha do Chrome ou do Edge que ouve e devolve o texto. O rg-busca-voz.js usa esta
  ponte do mesmo jeito que usa a do Android; quem corrige os nomes é ele, aqui dentro.
*/
(function () {
  if (window !== window.top || /Android/i.test(navigator.userAgent)) return;
  var T = window.__TAURI__; if (!T || !T.core || !T.event) return;
  var vale = 0, saiu = false, sai = null;
  function pronto(r, l) { vale = 0; clearTimeout(sai); if (window.rgVozResultado) window.rgVozResultado(r, l); }
  T.event.listen('rg-voz', function (ev) { var p = ev.payload || {}; if (!vale || p.id !== vale) return; pronto(p.t && p.t.length ? p.t : null, p.l); });
  // fechou a janelinha sem falar e voltou para o programa: para de esperar (a folga é para o texto que estiver chegando)
  window.addEventListener('blur', function () { saiu = true; clearTimeout(sai); });
  window.addEventListener('focus', function () { if (!vale || !saiu) return; clearTimeout(sai); sai = setTimeout(function () { if (vale) { T.core.invoke('voz_parar'); pronto(null); } }, 2500); });
  window.RgVozPC = {
    ouvir: function (lingua) {
      saiu = false; vale = -1;
      var skin = document.documentElement.getAttribute('data-rgskin') || 'player', pt = !/^en/i.test((window.rgI18n && rgI18n.lang) || navigator.language || 'pt');
      T.core.invoke('voz_ouvir', { lingua: lingua, pt: pt, skin: skin }).then(function (id) { if (vale === -1) vale = id; else T.core.invoke('voz_parar'); }, function () { pronto('sem'); });
    },
    parar: function () { vale = 0; clearTimeout(sai); T.core.invoke('voz_parar'); }
  };
})();
