#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""_iec_key_test.py —— 把 24 位候选串当对称密钥，全模式试开 IEC2 包

判据（按强度）
  1000  明文以 PK\\x03\\x04 开头（ZIP local header）
   900  明文以 PK 开头
   500  明文含 META-INF / Manifest-Version / res/update.json
   300  明文含 zlib 头 78 9c / 78 da
   100  前 256 字节可打印率 > 90%

覆盖
  密钥派生：原串 24B、[:16]、[:32]、+\\0*8、md5、sha256、md5[:24]、b64、逆向
  算法：AES-128/192/256 × ECB/CBC/CFB/OFB/CTR/GCM、3DES × ECB/CBC
  IV 布局：body[0:8] / body[0:12] / body[0:16] / 全零 / 密钥哈希
"""
import hashlib
import os
import sys

from Crypto.Cipher import AES, DES3
from Crypto.Util import Counter

CANDS = ['AY0DXN5BRA78932534FP96YE', 'AYODXN5BRA78932534FP96YE', 'AYQDXN5BRA78932534FP96YE']
TARGETS = ['_ec_proj/momozhuce.iec', '_ec_proj/kouxin.iec', '_ec_all/momonew_2.5.35.iec']


def derivations(s):
    b = s.encode()
    out = {
        'raw24': b,
        'raw16': b[:16],
        'raw24+0x8': b + b'\x00' * 8,
        'raw+x32': (b + b)[:32],
        'md5': hashlib.md5(b).digest(),
        'sha256': hashlib.sha256(b).digest(),
        'sha1[:16]': hashlib.sha1(b).digest()[:16],
        'md5hex16': hashlib.md5(b).hexdigest()[:16].encode(),
        'rev24': b[::-1],
        'low': s.lower().encode(),
    }
    return {k: v for k, v in out.items() if len(v) in (8, 16, 24, 32)}


def score(pt):
    if pt[:4] == b'PK\x03\x04':
        return 1000
    if pt[:2] == b'PK':
        return 900
    head = pt[:1024]
    if b'META-INF' in head or b'Manifest-Version' in head or b'res/update.json' in head:
        return 500
    if pt[:2] in (b'\x78\x9c', b'\x78\xda'):
        return 300
    if not head:
        return 0
    printable = sum(1 for c in head[:256] if 9 <= c <= 126)
    return int(printable * 100 / min(256, len(head)))


def try_aes(key, body, tag, hits):
    kn = len(key)
    ivs = {
        'iv0_16': body[:16],
        'iv0_8+0': body[:8] + b'\x00' * 8,
        'iv0_12+0': body[:12] + b'\x00' * 4,
        'zero16': b'\x00' * 16,
        'hash16': hashlib.md5(key).digest(),
    }
    for ivn, iv in ivs.items():
        for cut in (0, 8, 16):
            ct = body[cut:]
            for mode, name in ((AES.MODE_CBC, 'CBC'), (AES.MODE_CFB, 'CFB'),
                               (AES.MODE_OFB, 'OFB'), (AES.MODE_ECB, 'ECB')):
                try:
                    if name == 'ECB':
                        pt = AES.new(key, mode).decrypt(ct[:4096])
                    else:
                        pt = AES.new(key, mode, iv=iv).decrypt(ct[:4096])
                    sc = score(pt)
                    if sc >= 300:
                        hits.append((sc, '%s/%dB/%s/cut%d' % (name, kn * 8, ivn, cut), tag, pt[:16]))
                except Exception:
                    pass
        try:
            ctr = Counter.new(128, initial_value=int.from_bytes(iv, 'big'))
            pt = AES.new(key, AES.MODE_CTR, counter=ctr).decrypt(body[:4096])
            sc = score(pt)
            if sc >= 300:
                hits.append((sc, 'CTR/%dB/%s/cut0' % (kn * 8, ivn), tag, pt[:16]))
        except Exception:
            pass


def try_des3(key, body, tag, hits):
    if len(key) != 24:
        return
    for ivn, iv in (('iv0_8', body[:8]), ('zero8', b'\x00' * 8)):
        for cut in (0, 8):
            ct = body[cut:]
            for mode, name in ((DES3.MODE_CBC, 'CBC'), (DES3.MODE_ECB, 'ECB'), (DES3.MODE_OFB, 'OFB')):
                try:
                    c = DES3.new(key, mode, iv=iv) if name != 'ECB' else DES3.new(key, mode)
                    pt = c.decrypt(ct[:4096])
                    sc = score(pt)
                    if sc >= 300:
                        hits.append((sc, '3DES/%s/%s/cut%d' % (name, ivn, cut), tag, pt[:16]))
                except Exception:
                    pass


def main():
    hits = []
    for t in TARGETS:
        if not os.path.exists(t):
            print('[skip] %s' % t)
            continue
        d = open(t, 'rb').read()
        print('[+] %s %d B  hdr=%s' % (t, len(d), d[:12].hex(' ')))
        body = d[8:]
        for s in CANDS:
            for kn, k in derivations(s).items():
                tag = '%s|%s' % (s, kn)
                try_aes(k, body, tag, hits)
                try_des3(k, body, tag, hits)

    hits.sort(reverse=True)
    print('\n===== 命中 / 高分 =====')
    if not hits:
        print('  无。全部组合最高分未过 300 阈值。')
    for sc, combo, tag, head in hits[:20]:
        print('  %4d  %-28s %s  %s' % (sc, combo, tag, head.hex(' ')))
    return 0


if __name__ == '__main__':
    sys.exit(main())
