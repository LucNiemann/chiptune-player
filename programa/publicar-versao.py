# Publica o latest.json, que o programa instalado lê para saber se tem versão nova, e tira da página os instaladores
# da versão anterior. Roda no fim de cada sistema (GitHub Actions): só entra no latest.json o que esta versão já tem
# pronto e assinado, então ninguém recebe um instalador velho com número novo.
# Ambiente: GH_TOKEN, REPO (dono/nome), TAG, RG_VERSAO, GITHUB_RUN_ID
import datetime, json, os, re, sys, time, urllib.error, urllib.request
REPO, TAG, V = os.environ['REPO'], os.environ['TAG'], os.environ['RG_VERSAO']
API = 'https://api.github.com/repos/' + REPO
AQUI = os.path.dirname(os.path.abspath(__file__))

class SemToken(urllib.request.HTTPRedirectHandler):   # o arquivo mora em outro servidor: o token não vai junto
    def redirect_request(self, *a):
        r = super().redirect_request(*a)
        if r: r.headers.pop('Authorization', None)
        return r
ABRE = urllib.request.build_opener(SemToken)

def http(url, metodo='GET', dados=None, aceita='application/vnd.github+json', tipo='application/json'):
    for k in range(5):
        r = urllib.request.Request(url, data=dados, method=metodo, headers={'Authorization': 'Bearer ' + os.environ['GH_TOKEN'], 'Accept': aceita, 'Content-Type': tipo, 'User-Agent': 'chiptune-player'})
        try:
            with ABRE.open(r, timeout=60) as f: return f.read()
        except urllib.error.HTTPError as e:
            if e.code in (404, 422): raise
            erro = e
        except OSError as e: erro = e
        time.sleep(5 * (k + 1))
    raise erro

# nome do instalador -> os nomes de sistema que o programa procura
E = r'(\d+\.\d+\.\d+)'
TIPOS = [
    (r'Chiptune\.Player_%s_x64_pt-BR\.msi' % E, ['windows-x86_64', 'windows-x86_64-msi']),
    (r'Chiptune\.Player_%s_x64-setup\.exe' % E, ['windows-x86_64-nsis']),
    (r'Chiptune\.Player_%s_arm64_pt-BR\.msi' % E, ['windows-aarch64', 'windows-aarch64-msi']),
    (r'Chiptune\.Player_%s_arm64-setup\.exe' % E, ['windows-aarch64-nsis']),
    (r'Chiptune\.Player_%s_amd64\.AppImage' % E, ['linux-x86_64', 'linux-x86_64-appimage']),
    (r'Chiptune\.Player_%s_amd64\.deb' % E, ['linux-x86_64-deb']),
    (r'Chiptune\.Player-%s-1\.x86_64\.rpm' % E, ['linux-x86_64-rpm']),
    (r'Chiptune\.Player_%s_aarch64\.AppImage' % E, ['linux-aarch64', 'linux-aarch64-appimage']),
    (r'Chiptune\.Player_%s_arm64\.deb' % E, ['linux-aarch64-deb']),
    (r'Chiptune\.Player-%s-1\.aarch64\.rpm' % E, ['linux-aarch64-rpm']),
    (r'Chiptune\.Player_aarch64\.app\.tar\.gz', ['darwin-aarch64', 'darwin-aarch64-app']),   # (sem versão no nome)
]
def num(v): return tuple(int(x) for x in v.split('.'))
def familia(nome): return re.sub(r'(?<=^Chiptune\.Player[_-])\d+\.\d+\.\d+', 'V', nome)
def versao(nome):
    m = re.match(r'Chiptune\.Player[_-]' + E, nome); return m and m.group(1)

def listar(rel):
    out, p = [], 1
    while True:
        l = json.loads(http('%s/releases/%d/assets?per_page=100&page=%d' % (API, rel, p)))
        out += l; p += 1
        if len(l) < 100: return out

def montar(ass, desde):
    nomes = {a['name']: a for a in ass}; pl = {}
    for a in ass:
        for rx, chaves in TIPOS:
            m = re.fullmatch(rx, a['name'])
            if not m: continue
            if m.groups():
                if m.group(1) != V: continue
            elif a['updated_at'] < desde: continue   # o do Mac tem que ser o deste build
            s = nomes.get(a['name'] + '.sig')
            if not s or a['state'] != 'uploaded': continue
            if not m.groups() and s['updated_at'] < desde: continue
            sig = http(s['url'], aceita='application/octet-stream').decode().strip()
            for c in chaves: pl[c] = {'signature': sig, 'url': 'https://github.com/%s/releases/download/%s/%s' % (REPO, TAG, a['name'])}
    return pl

def main():
    rel = json.loads(http(API + '/releases/tags/' + TAG))['id']
    desde = json.loads(http(API + '/actions/runs/' + os.environ['GITHUB_RUN_ID']))['created_at']
    notas = open(os.path.join(AQUI, 'novidades.txt'), encoding='utf-8').read().strip()
    for volta in range(6):
        try:
            ass = listar(rel); pl = montar(ass, desde)
            if not pl: sys.exit('nenhum instalador assinado da versao ' + V)
            velho = next((a for a in ass if a['name'] == 'latest.json'), None)
            atual = json.loads(http(velho['url'], aceita='application/octet-stream')) if velho else None
            if atual and num(atual['version']) > num(V): print('ja existe a versao', atual['version']); return
            if atual and atual['version'] == V and atual['platforms'] == pl: break
            novo = {'version': V, 'notes': notas, 'pub_date': datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ'), 'platforms': pl}
            if velho: http(velho['url'], 'DELETE')
            http('https://uploads.github.com/repos/%s/releases/%d/assets?name=latest.json' % (REPO, rel), 'POST', json.dumps(novo, indent=1, ensure_ascii=False).encode())
        except urllib.error.HTTPError as e:   # outro sistema trocou os arquivos no mesmo instante: confere de novo
            print('conflito', e.code)
        time.sleep(8 + 5 * volta)             # e confere se ficou o que devia
    else: sys.exit('o latest.json nao ficou certo')
    print('latest.json', V, sorted(pl))
    tem = {familia(a['name']) for a in ass if versao(a['name']) == V}
    for a in ass:
        v = versao(a['name'])
        if v and num(v) < num(V) and familia(a['name']) in tem:
            try: http(a['url'], 'DELETE'); print('saiu', a['name'])
            except urllib.error.HTTPError: pass
if __name__ == '__main__': main()
