#!/usr/bin/env python3
"""asm_to_global.py IN.s OUT.S: GCC assembly -> a file for core::arch::global_asm!(include_str!(..)).
Drops .arch/.file/.ident/.cfi directives (unwinding is off: panic = abort) and comment lines
(GCC's inline-asm markers), prefixes local labels so they cannot collide with other assembly in
the crate, and enables the sha3 extension (EOR3)."""
import re, sys
src, dst = sys.argv[1], sys.argv[2]
out = []
for l in open(src).read().splitlines():
    s = l.strip()
    if s.startswith(('.arch', '.file', '.ident', '.cfi_', '//', '#APP', '#NO_APP')) or s.startswith(('.section\t.note', '.section .note')):
        continue
    out.append(re.sub(r'\.L(\w+)', lambda m: f'.Lpbv1_{m.group(1)}', l))
body = '\n'.join(out) + '\n'
assert '{' not in body and '}' not in body, 'global_asm! would read braces as operands'
hdr = ('// The partial-evaluations block loop (partials_blocks.c next to this file), compiled with\n'
       '// gcc-13 -O3 -mcpu=neoverse-v2+sha3 -fno-asynchronous-unwind-tables -fno-ident -fno-stack-protector -S\n'
       '// and passed through gen/asm_to_global.py (local labels prefixed, .arch/.file/.ident/.cfi dropped).\n'
       '\t.arch_extension sha3\n')
open(dst, 'w').write(hdr + body)
