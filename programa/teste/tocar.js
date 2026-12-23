// Teste na janela do programa (RG_TESTE=este arquivo): abre as músicas da lista e mede a abertura, as travadas e o osciloscópio
(async()=>{const inv=window.__TAURI__.core.invoke,log=m=>inv('rg_log',{msg:String(m)});const dorme=t=>new Promise(r=>setTimeout(r,t));
window.addEventListener('error',e=>log('ERRO '+e.message));
let maior=0,ult=performance.now(),qd=0;(function f(){const n=performance.now();maior=Math.max(maior,n-ult);ult=n;qd++;requestAnimationFrame(f)})();
let sd=0,vd=0,ns=0,med=[],ini=0,load=0,som=0,vivo=0;
window.addEventListener('message',e=>{const d=e.data;if(!d||!d.type)return;if(d.type=='scopedata'){sd++;ns=d.n;if(!vivo&&d.data.some(x=>Math.abs(x)>.002))vivo=performance.now()-ini}if(d.type=='visdata')vd++;if(d.type=='medido')med.push([d.db,d.parcial?'parcial':d.depois?'final':'ok',Math.round(performance.now()-ini)].join('/'));if(d.type=='loaded')load=performance.now()-ini;if(d.type=='position'&&d.posMs>0&&!som)som=performance.now()-ini;if(d.type=='error')log('ERRO player '+JSON.stringify(d))});
await dorme(2500);
// tela pequena (máquina de teste): os canais só são pedidos com o VU aberto
[].slice.call(document.querySelectorAll('#rvis-modos button')).forEach(b=>{if(b.textContent.trim()==='VU')b.click()});
if(innerWidth<1100)document.getElementById('rexp-vis-tam').click();
const L=__LISTA__;
for(const c of L){sd=vd=0;med=[];load=som=vivo=0;ns=0;maior=0;qd=0;ini=performance.now();ult=ini;
 window.__TAURI__.event.emit('rg-abrir',[c]);
 await dorme(7000);
 {const t0=performance.now();let n=-9,pr=0,ok=0,tot=0,lento=0;while(performance.now()-t0<3000){const a=performance.now();const b=await inv('nativo_quadro',{n:0,canais:true});lento=Math.max(lento,performance.now()-a);const f=new Float32Array(b instanceof ArrayBuffer?b:new Uint8Array(b).buffer);n=f[1];tot++;if(n>0&&f.slice(8+n).some(x=>Math.abs(x)>.002)){ok++;if(!pr)pr=performance.now()-t0}await dorme(10)}log('RES   direto: n='+n+' primeiro '+Math.round(pr)+' ms, com som '+ok+'/'+tot+', pedido mais lento '+Math.round(lento)+' ms; janela '+innerWidth+'x'+innerHeight+' vu='+[].slice.call(document.querySelectorAll('#rvis-modos button')).map(b=>b.textContent+(b.classList.contains('on')?'*':'')))}
 const cv=document.getElementById('rsc-cv');
 log('RES '+c.split('/').pop()+' | carregou '+Math.round(load)+' ms, canais vivos em '+Math.round(vivo)+' ms | canais/s '+(sd/7).toFixed(0)+' (n='+ns+') vis/s '+(vd/7).toFixed(0)+' | tela '+(qd/7).toFixed(0)+' q/s, maior trava '+Math.round(maior)+' ms | volume '+med.join(' ')+' | '+document.getElementById('rsc-t').textContent);}
log('FIM');})()
