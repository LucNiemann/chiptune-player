# Número da versão do programa, posto antes de compilar (GitHub Actions). Cada build tem que ter um número maior que o
# anterior: é por ele que o programa instalado sabe que saiu versão nova.
#   tag v1.2.3 -> 1.2.3; sem tag -> 0.1.<número do build>
import os, re, sys
v = os.environ['GITHUB_REF_NAME'][1:] if os.environ.get('GITHUB_REF_TYPE') == 'tag' else '0.1.' + os.environ['GITHUB_RUN_NUMBER']
if not re.fullmatch(r'\d+\.\d+\.\d+', v): sys.exit('versao invalida: ' + v)
p = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'src-tauri', 'tauri.conf.json')
s = open(p, encoding='utf-8').read()
s, n = re.subn(r'("version":\s*")[^"]+(")', lambda m: m.group(1) + v + m.group(2), s, count=1)
assert n == 1
open(p, 'w', encoding='utf-8', newline='\n').write(s)
with open(os.environ['GITHUB_ENV'], 'a') as f: f.write('RG_VERSAO=%s\n' % v)
print('versao', v)
