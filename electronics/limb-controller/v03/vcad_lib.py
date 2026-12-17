"""Write vcad.kicad_sym from the symbols vcad embeds in nerv.kicad_sch, so the project's
sym-lib-table resolves "vcad:<ref>" (same approach as vcad's torc_kicad example)."""
import sys
sch = open(sys.argv[1] if len(sys.argv) > 1 else 'nerv.kicad_sch').read()
i = sch.index('(lib_symbols')
depth, j = 0, i
while True:                       # find the matching close paren of (lib_symbols ...)
    ch = sch[j]
    if ch == '(':
        depth += 1
    elif ch == ')':
        depth -= 1
        if depth == 0:
            break
    elif ch == '"':               # skip strings
        j += 1
        while sch[j] != '"':
            j += 2 if sch[j] == '\\' else 1
    j += 1
body = sch[i + len('(lib_symbols'):j].replace('(symbol "vcad:', '(symbol "')
open('vcad.kicad_sym', 'w').write('(kicad_symbol_lib\n\t(version 20241209)\n\t(generator "vcad_lib.py")' + body + ')\n')
print('ok')
