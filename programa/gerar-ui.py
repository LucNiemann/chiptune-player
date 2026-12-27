# Chiptune Player (programa) — monta a interface do programa (programa/ui/) a partir do player do site:
#   ui/player/  = player/ do repositório + rg-nativo.js (ponte para o motor nativo)
#   ui/index.html = o gadget, abrindo direto na janela expandida, com o player carregado daqui mesmo (offline)
# Uso: python3 programa/gerar-ui.py   (rodar de novo sempre que o player ou o gadget mudarem)
import os, re, shutil, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(AQUI)
UI = os.path.join(AQUI, 'ui')
P = os.path.join(UI, 'player')
if os.path.isdir(P): shutil.rmtree(P)
shutil.copytree(os.path.join(REPO, 'player'), P)
# rg-nativo.js: vem do registro-gamer (sincronizar-player.sh copia para player/)
if not os.path.exists(os.path.join(P, 'rg-nativo.js')):
    sys.exit('falta player/rg-nativo.js (rode tools/sincronizar-player.sh no registro-gamer)')
h = open(os.path.join(P, 'player.html'), encoding='utf-8').read()
h = re.sub(r'<script src="rg-player\.js[^"]*"></script>', '<script src="rg-nativo.js"></script>\n<script src="rg-player.js"></script>', h)
open(os.path.join(P, 'player.html'), 'w', encoding='utf-8').write(h)
# downloads gravados pelo programa (conversor de áudio, arquivo com tags)
shutil.copy(os.path.join(AQUI, 'ui-extra', 'rg-programa.js'), os.path.join(UI, 'rg-programa.js'))
shutil.copy(os.path.join(AQUI, 'ui-extra', 'rg-programa.js'), os.path.join(P, 'rg-programa.js'))
a = open(os.path.join(P, 'audio.html'), encoding='utf-8').read()
a = a.replace('<head>', '<head>\n<script src="rg-programa.js"></script>', 1)
open(os.path.join(P, 'audio.html'), 'w', encoding='utf-8').write(a)
a = open(os.path.join(P, 'tags.html'), encoding='utf-8').read().replace('<head>', '<head>\n<script src="rg-programa.js"></script>', 1)   # editor de tags
open(os.path.join(P, 'tags.html'), 'w', encoding='utf-8').write(a)
g = open(os.path.join(REPO, 'gadget', 'chiptune-player.html'), encoding='utf-8').read()
# o player vem da própria pasta do programa (funciona sem internet); o acervo continua online
g = g.replace("var PLAYER = 'https://lucniemann.github.io/registro-gamer/chiptune-player/';", "var PLAYER = new URL('player/', location.href).href;")
assert "new URL('player/', location.href)" in g, 'endereco do player nao encontrado no gadget'
# ── nada de fora: as letras e a capa animada vêm junto (funciona sem internet) ──
LOJA = os.environ.get('RG_LOJA') == '1'   # versão da Play Store: sem o acervo do blog, sem PlayStation 2 (BIOS), arquivos pelo seletor do Android
os.makedirs(os.path.join(UI, 'letras'), exist_ok=True)
for f in os.listdir(os.path.join(AQUI, 'fontes-letra')): shutil.copy(os.path.join(AQUI, 'fontes-letra', f), os.path.join(UI, 'letras', f))
LETRAS = '<style>' + ''.join("@font-face{font-family:'%s';font-weight:%d;font-display:swap;src:url(letras/%s) format('woff2')}" % x for x in
    [('Share Tech Mono', 400, 'share-tech-mono-latin-400-normal.woff2')] + [('Oxanium', w, 'oxanium-latin-%d-normal.woff2' % w) for w in (400, 700, 800)]) + '</style>'
g, n = re.subn(r'<link href="https://fonts\.googleapis\.com[^>]*>', lambda _: LETRAS, g); assert n == 1, 'letras'
a0 = "var ART='https://lucniemann.github.io/registro-gamer/chiptune-player/art/chip-'"; assert a0 in g
g = g.replace(a0, "var ART=new URL('player/art/chip-',location.href).href")
s0 = "'https://lucniemann.github.io/registro-gamer/silence.mp3'"; assert s0 in g
shutil.copy(os.path.join(AQUI, 'loja', 'silencio.mp3'), os.path.join(UI, 'silencio.mp3'))
g = g.replace(s0, "'silencio.mp3'")
if LOJA:
    # dados do acervo ficam de fora (nomes e medidas das músicas), e o que não pode ir para a loja
    for f, v in (('chiptunes-index.json', '[]'), ('playlists-fixas.json', '{}'), ('ganhos.json', '{}'), ('loops.json', '{}'), ('subfaixas.json', '{}')):
        open(os.path.join(P, f), 'w').write(v)
    for f in ('rg-psf2.js', 'rg-psf2.wasm', 'furnace.js', 'furnace.wasm', 'celular.html'):
        if os.path.exists(os.path.join(P, f)): os.remove(os.path.join(P, f))
    sf = os.environ.get('RG_SOUNDFONT', '/usr/share/sounds/sf2/TimGM6mb.sf2')   # GPL-2, pacote timgm6mb-soundfont do Debian
    if not os.path.exists(sf): sys.exit('falta o banco de sons livre: apt install timgm6mb-soundfont')
    shutil.copy(sf, os.path.join(P, 'soundfonts', 'gmgsx-plus.sf2'))
    shutil.copy(os.path.join(AQUI, 'loja', 'privacidade.html'), os.path.join(UI, 'privacidade.html'))
    import html as _h
    lic = open(os.path.join(P, 'LICENCAS.txt'), encoding='utf-8').read()
    open(os.path.join(UI, 'creditos.html'), 'w', encoding='utf-8').write('<!DOCTYPE html><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">'
        '<style>body{margin:0;padding:16px;background:#050a05;color:#a8e8a0;font:13px/1.5 system-ui,sans-serif}pre{white-space:pre-wrap;word-break:break-word;font:12px/1.5 monospace}b{color:#39ff14}</style>'
        '<p><b>Chiptune Player</b> © 2026 Luc Niemann · GPL 3</p><p>Código-fonte / source code: github.com/LucNiemann/chiptune-player</p>'
        '<p>MIDI: TimGM6mb, de Tim Brechbill e David Bolton (GPL 2). Letras: Share Tech Mono e Oxanium (SIL Open Font License).</p><pre>' + _h.escape(lic) + '</pre>')
    for ext in ('psf2|minipsf2|',):
        assert ext in g, ext; g = g.replace(ext, '')
CAB = """<!DOCTYPE html>
<!--
  Chiptune Player (programa) — gerado de gadget/chiptune-player.html por programa/gerar-ui.py
  Copyright (C) 2026 Luc Niemann — https://github.com/LucNiemann/chiptune-player
  SPDX-License-Identifier: GPL-3.0-or-later
-->
<html lang="pt-BR">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>Chiptune Player</title>
<style>
html,body{background:#070d07;margin:0;height:100%;overflow:hidden}
body>#rgcp{max-width:420px}
</style>
</head>
<body>
<script src="rg-programa.js"></script>
"""
ROD = r"""
<script>
/* Programa: abre direto na janela expandida, que ocupa a janela inteira; o "fechar" vira minimizar */
(function(){
  function abre(){ var b=document.getElementById('rexpbtn'); if(b) b.click(); }
  if(document.readyState==='complete') setTimeout(abre,0); else window.addEventListener('load',function(){ setTimeout(abre,0); });
  var x=document.getElementById('rexp-close');
  if(x){ x.style.display='none'; }
  var ex=document.getElementById('rexp');
  if(ex) ex.addEventListener('click',function(e){ if(e.target===ex) e.stopImmediatePropagation(); },true);
})();
/* arquivos abertos com duplo clique (ou "Abrir com...") no Chiptune Player: tocam na hora, sem ir para a lista LOCAL
   (como no Winamp). Uma .m3u abre a faixa certa de NSF/GBS/KSS/AY/HES/SAP (linha "arquivo.nsf::NSF,3,Título,2:30,,5").
   PSF/GSF/SSF/2SF...: as bibliotecas (.psflib, .gsflib...) da mesma pasta vão junto. */
(function(){
  var T=window.__TAURI__; if(!T) return;
  var inv=T.core.invoke, PSF=/\.(mini)?(psf|psf2|gsf|2sf|usf|ssf|dsf|snsf|qsf|ncsf)$/i;
  function pasta(c){ return c.replace(/[\\/][^\\/]*$/,''); }
  function junta(d,n){ if(/^([A-Za-z]:[\\/]|\/)/.test(n)) return n; var s=/\\/.test(d)&&!/\//.test(d)?'\\':'/'; return d.replace(/[\\/]+$/,'')+s+n.replace(/[\\/]/g,s); }
  function nome(c){ return c.split(/[\\/]/).pop(); }
  function bytes(c){ return inv('ler_arquivo',{caminho:c}).then(function(b){ return b instanceof ArrayBuffer?b:new Uint8Array(b).buffer; }); }
  function tempo(t){ if(!t) return 0; var p=String(t).trim().split(':'), v=0; for(var i=0;i<p.length;i++) v=v*60+(parseFloat(p[i].replace(',','.'))||0); return Math.round(v*1000); }
  // .m3u: [{arquivo, sub, titulo, durMs}]
  function m3u(txt,dir){
    var out=[];
    String(txt).split(/\r?\n/).forEach(function(l){
      l=l.trim(); if(!l||l.charAt(0)==='#') return;
      var m=/^(.*?)::([A-Za-z0-9]+),([$#]?[0-9A-Fa-f]+)?,?(.*)$/.exec(l);
      if(m){
        var tipo=m[2].toUpperCase(), n=m[3]||'1', k=/^[$#]/.test(n)?parseInt(n.slice(1),16):parseInt(n,10);
        var resto=(m[4]||'').split(','), sub=tipo==='KSS'?k:Math.max(0,k-1);
        out.push({arquivo:junta(dir,m[1].replace(/\\,/g,',')),sub:sub,titulo:(resto[0]||'').replace(/\\,/g,','),durMs:tempo(resto[1])});
      } else out.push({arquivo:junta(dir,l)});
    });
    return out;
  }
  // bibliotecas da mesma pasta (PSF e família): só as que o arquivo pede nas etiquetas (_lib, _lib2...), e as que elas pedem
  function pede(b){
    var u=new Uint8Array(b), i=Math.max(0,u.length-60000), t=''; for(;i<u.length;i++) t+=String.fromCharCode(u[i]);
    i=t.lastIndexOf('[TAG]'); var out=[]; if(i<0) return out;
    var bin=t.slice(i+5); try{ bin=new TextDecoder('utf-8',{fatal:true}).decode(u.subarray(u.length-(t.length-i-5))); }catch(e){}
    bin.replace(/(?:^|[\r\n])_lib\d*\s*=\s*([^\r\n]+)/gi,function(m,n){ out.push(n.trim()); return m; }); return out;
  }
  function libs(c,buf){
    var dir=pasta(c), out=[], visto={}, lista=null;
    function um(n){
      var k=n.toLowerCase(); if(visto[k]) return Promise.resolve(); visto[k]=1;
      return bytes(junta(dir,n)).catch(function(){   // maiúsculas e minúsculas diferentes (Linux): procura na pasta
        lista=lista||inv('listar_pasta',{caminho:dir});
        return lista.then(function(r){ var a=r.arqs.filter(function(x){ return x.n.toLowerCase()===k; })[0]; if(!a) throw 0; return bytes(junta(dir,a.n)); });
      }).then(function(b){ out.push({name:n,buf:b}); return todos(pede(b)); }).catch(function(){});
    }
    function todos(l){ return Promise.all(l.map(um)); }
    return todos(pede(buf)).then(function(){ return out; });
  }
  // Amiga: a música e as amostras em arquivos separados (mdat.x + smpl.x)
  function amiga(c){
    var L=window.rgLibDe(nome(c)), dir=pasta(c);
    return inv('listar_pasta',{caminho:dir}).then(function(r){ return Promise.all(r.arqs.filter(function(x){ return L.test(x.n); }).slice(0,60).map(function(x){ return bytes(junta(dir,x.n)).then(function(b){ return {name:x.n,buf:b}; }); })); }).catch(function(){ return []; });
  }
  function abrir(caminhos){
    if(!caminhos||!caminhos.length||!window.rgTocarAvulso) return;
    var lista=[];
    Promise.all(caminhos.map(function(c){
      if(/\.m3u8?$/i.test(c)) return bytes(c).then(function(b){
        var txt; try{ txt=new TextDecoder('utf-8',{fatal:true}).decode(b); }catch(e){ txt=new TextDecoder('windows-1252').decode(b); }
        // playlist salva pelo player (links do acervo/internet): entra nas playlists e toca
        if(window.rgAbrirPlaylist&&(/^#RG-FAIXA:/m.test(txt)||/^\s*https?:\/\//m.test(txt))){ try{ window.rgAbrirPlaylist(txt,nome(c)); }catch(e){ alert('N\u00e3o deu para abrir: '+(e&&e.message||e)); } return []; }
        return m3u(txt,pasta(c));
      });
      return [{arquivo:c}];
    })).then(function(grupos){
      grupos.forEach(function(g){ g.forEach(function(x){ lista.push(x); }); });
      var lidos={};
      return Promise.all(lista.map(function(x){
        if(!lidos[x.arquivo]) lidos[x.arquivo]=bytes(x.arquivo).then(function(b){ return PSF.test(x.arquivo)?libs(x.arquivo,b).then(function(l){ return {buf:b,libs:l}; }):window.rgLibDe&&window.rgLibDe(nome(x.arquivo))?amiga(x.arquivo).then(function(l){ return {buf:b,libs:l}; }):{buf:b,libs:[]}; });
        return lidos[x.arquivo];
      }));
    }).then(function(dados){
      if(!lista.length) return;
      var itens=[], vistos={};
      lista.forEach(function(x,i){
        var d=dados[i]; (d.libs||[]).forEach(function(l){ if(!vistos[l.name]){ vistos[l.name]=1; itens.push(l); } });
        itens.push({name:nome(x.arquivo),buf:d.buf,sub:x.sub,label:x.titulo||null,durMs:x.durMs||0,pasta:nome(pasta(x.arquivo))});
      });
      window.rgTocarAvulso(itens);
    }).catch(function(e){ console.error('abrir: '+(e&&e.message||e)); alert('N\u00e3o deu para abrir: '+(e&&e.message||e)); });
  }
  window.addEventListener('load',function(){ setTimeout(function(){ inv('arquivos_iniciais').then(abrir); },800); });
  if(T.event) T.event.listen('rg-abrir',function(ev){ abrir(ev.payload||[]); });
  // arrastar e soltar músicas na janela: toca também
  if(T.event) T.event.listen('tauri://drag-drop',function(ev){ var p=ev.payload&&ev.payload.paths; if(p&&p.length) abrir(p); });
})();
</script>
</body>
</html>
"""
import json as _j
VER = _j.load(open(os.path.join(AQUI, 'src-tauri', 'tauri.conf.json')))['version']
BUILD = os.environ.get('GITHUB_RUN_NUMBER', 'local')
SELO = '<div id="rg-versao" style="position:fixed;right:6px;bottom:4px;z-index:2147483000;font:9px monospace;color:#2a5a2a;opacity:.7;padding:6px">v%s · build %s</div>' % (VER, BUILD)
# o idioma segue o do sistema (o botão PT | EN saiu a pedido do Luciano); a escolha que o botão tinha guardado é apagada
SEGUE_SISTEMA = ('<script>window.RG_LOJA=true</script>' if LOJA else '') + '<script>try{localStorage.removeItem("rgLang");}catch(e){}</script>'
# no programa o expandido é a janela toda: em coluna única (janela estreita) ocupa a largura inteira, com fundo sólido
# (sem o player pequeno aparecendo atrás, que é coisa do blog)
SEGUE_SISTEMA += '<style>#rexp{background:#040804!important}#rexp:not(.wide) .rexp-panel{width:100vw!important;max-width:none!important;border-left:0;border-right:0}</style>'
open(os.path.join(UI, 'index.html'), 'w', encoding='utf-8').write(CAB.replace('<body>', '<body>\n' + SEGUE_SISTEMA, 1) + g + SELO + ROD)
# ── celular (programa para Android): a interface do gadget do celular, só na parte do Chiptune ──
MOB = os.environ.get('RG_GADGET_MOBILE') or os.path.join(os.path.dirname(REPO), 'registro-gamer', 'gadget-mobile.html')
if not os.path.exists(MOB): MOB = os.path.join(REPO, 'gadget', 'gadget-mobile.html')
m = open(MOB, encoding='utf-8').read()
m = m.replace("var PLAYER='https://lucniemann.github.io/registro-gamer/chiptune-player/';", "var PLAYER=new URL('player/',location.href).href;")
assert "new URL('player/',location.href)" in m, 'endereco do player nao encontrado no gadget do celular'
MCAB = """<!DOCTYPE html>
<!-- Chiptune Player (programa para Android) — gerado de gadget-mobile.html por programa/gerar-ui.py -->
<html lang="pt-BR"><head><meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no">
<title>Chiptune Player</title>
<style>html,body{background:#070d07;margin:0}</style>
<script src="rg-programa.js"></script>
</head><body>
"""
MROD = """
<script>
/* Programa: só o Chiptune Player (sem o blog), sem a barra de abas de baixo */
(function(){
  function vai(){
    if(!window.rgm||!document.getElementById('nb-chiptune')){ return setTimeout(vai,100); }
    window.rgm.goTab('chiptune');
    var nb=document.getElementById('nb-chiptune'), nav=nb&&nb.parentNode; if(nav) nav.style.display='none';
    var st=document.createElement('style'); st.textContent='#nav{display:none!important}'; document.head.appendChild(st);
  }
  if(document.readyState==='complete') vai(); else window.addEventListener('load',vai);
})();
</script>
</body></html>
"""
open(os.path.join(UI, 'movel.html'), 'w', encoding='utf-8').write(MCAB + m + MROD)

print('ui pronta:', sum(len(f) for _, _, f in os.walk(UI)), 'arquivos')
