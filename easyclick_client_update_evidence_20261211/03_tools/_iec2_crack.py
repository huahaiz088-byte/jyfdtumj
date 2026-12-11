#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""IEC2 解密快速排除：候选密钥 × 模式 × IV 布局
命中判据: 输出以 PK\x03\x04 / PK\x05\x06 开头，或含大量可打印 ASCII
"""
import base64, hashlib, os, sys

try:
    from Crypto.Cipher import AES, ChaCha20
    from Crypto.Util import Counter
except ImportError:
    print('need pycryptodome')
    sys.exit(1)

TARGET = sys.argv[1] if len(sys.argv) > 1 else '_ec_proj/momozhuce.iec'
d = open(TARGET, 'rb').read()
print('[+] %s %d bytes  hdr=%s' % (TARGET, len(d), d[:16].hex(' ')))
body = d[8:]

# ---- 密钥池 ----
hexsec = 'db70eba762a87ffb8261fc28bde9976f'
b64blob = 'urJineCfVKeUa6vh/2l1InkgghHLWkgCOyFwh/ba8IXA='
raw33 = base64.b64decode(b64blob)

cands = {}


def add(name, b):
    if b and len(b) in (16, 24, 32):
        cands[name] = b


add('hotsfix33[:16]', raw33[:16])
add('hotsfix33[1:]', raw33[1:])
add('hotsfix33[:32]', raw33[:32])
add('hexsecret', bytes.fromhex(hexsec))
add('md5(hexsecret)', hashlib.md5(hexsec.encode()).digest())
add('sha256(hexsecret)', hashlib.sha256(hexsec.encode()).digest())
add('md5(hexsecret)[:16]', hashlib.md5(hexsec.encode()).digest())
for w in ('xiuta', 'momo', 'easyclick', 'EasyClick', 'iec', 'IEC2', 'moyu', 'shanzhu'):
    add('md5(%s)' % w, hashlib.md5(w.encode()).digest())
    add('sha256(%s)' % w, hashlib.sha256(w.encode()).digest())
    add('pad16(%s)' % w, (w.encode() * 2)[:16])
    add('pad32(%s)' % w, (w.encode() * 4)[:32])

print('[+] key candidates = %d' % len(cands))


def score(blob):
    """命中分: PK 头最高，其次可打印比例"""
    if blob[:4] == b'PK\x03\x04':
        return 1000
    if blob[:2] == b'PK':
        return 900
    s = sum(1 for c in blob[:512] if 9 <= c <= 126)
    return s


best = []
for kn, k in cands.items():
    for ivlen in (8, 12, 16):
        iv = body[:ivlen]
        ct = body[ivlen:]
        # CTR
        try:
            ctr = Counter.new(128, initial_value=int.from_bytes((iv * 2)[:16], 'big'))
            pt = AES.new(k, AES.MODE_CTR, counter=ctr).decrypt(ct[:4096])
            best.append((score(pt), 'CTR/%d' % ivlen, kn, pt[:16]))
        except Exception:
            pass
        # CFB / OFB
        for mname, m in (('CFB', AES.MODE_CFB), ('OFB', AES.MODE_OFB)):
            try:
                pt = AES.new(k, m, iv=(iv * 2)[:16]).decrypt(ct[:4096])
                best.append((score(pt), '%s/%d' % (mname, ivlen), kn, pt[:16]))
            except Exception:
                pass
        # CBC（iv 需 16）
        if ivlen == 16:
            try:
                pt = AES.new(k, AES.MODE_CBC, iv=iv).decrypt(ct[:4096])
                best.append((score(pt), 'CBC/16', kn, pt[:16]))
            except Exception:
                pass
        # GCM（nonce 8/12/16，tag 在尾）
        try:
            pt = AES.new(k, AES.MODE_GCM, nonce=iv).decrypt(ct[:4096])
            best.append((score(pt), 'GCM/%d' % ivlen, kn, pt[:16]))
        except Exception:
            pass

best.sort(reverse=True, key=lambda x: x[0])
print('[+] top 8 by score (max 1000 = PK header):')
for s, mode, kn, head in best[:8]:
    print('   score=%-5d %-10s %-22s %s' % (s, mode, kn, head.hex(' ')))
if best and best[0][0] >= 900:
    print('[!!!] HIT: %s / %s' % (best[0][1], best[0][2]))
else:
    print('[-] 无命中（未出现 PK 明文头）')
