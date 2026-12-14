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
g = open(os.path.join(REPO, 'gadget', 'chiptune-player.html'), encoding='utf-8').read()
# o player vem da própria pasta do programa (funciona sem internet); o acervo continua online
g = g.replace("var PLAYER = 'https://lucniemann.github.io/registro-gamer/chiptune-player/';", "var PLAYER = new URL('player/', location.href).href;")
assert "new URL('player/', location.href)" in g, 'endereco do player nao encontrado no gadget'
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
"""
ROD = """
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
/* arquivos abertos com duplo clique (ou "Abrir com...") no Chiptune Player: entram na lista LOCAL e tocam */
(function(){
  var T=window.__TAURI__; if(!T) return;
  function abrir(caminhos){
    if(!caminhos||!caminhos.length||!window.rgReceberLocais) return;
    Promise.all(caminhos.map(function(c){ return T.core.invoke('ler_arquivo',{caminho:c}).then(function(b){ return {name:c.split(/[\\/]/).pop(),buf:b instanceof ArrayBuffer?b:new Uint8Array(b).buffer}; }); }))
      .then(function(l){ window.rgReceberLocais(l); }).catch(function(e){ console.error(e); });
  }
  window.addEventListener('load',function(){ setTimeout(function(){ T.core.invoke('arquivos_iniciais').then(abrir); },800); });
  if(T.event) T.event.listen('rg-abrir',function(ev){ abrir(ev.payload||[]); });
})();
</script>
</body>
</html>
"""
open(os.path.join(UI, 'index.html'), 'w', encoding='utf-8').write(CAB + g + ROD)
print('ui pronta:', sum(len(f) for _, _, f in os.walk(UI)), 'arquivos')
