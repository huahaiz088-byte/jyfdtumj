#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""EasyClick .iec 流式 ZIP 解包器（无中央目录，data descriptor 置位）"""
import os, sys, struct, zlib


def inflate(d, start):
    """从 start 流式解 deflate，返回 (data, end_pos)"""
    o = zlib.decompressobj(-15)
    pos = start
    CH = 1 << 16
    parts = []
    while pos < len(d) and not o.eof:
        buf = d[pos:pos + CH]
        if not buf:
            break
        parts.append(o.decompress(buf))
        pos += len(buf)
    data = b''.join(parts)
    if o.eof:
        pos -= len(o.unused_data)
    else:
        parts.append(o.flush())
        data = b''.join(parts)
    return data, pos


def unpack(path, outdir):
    d = open(path, 'rb').read()
    print('[+] %s  %d bytes  PK0304 x%d' % (path, len(d), d.count(b'PK\x03\x04')))
    os.makedirs(outdir, exist_ok=True)
    p = 0
    idx = 0
    total = 0
    while d[p:p + 4] == b'PK\x03\x04':
        ver, fl, meth, mt, md, crc, cs, us, nl, el = struct.unpack('<HHHHHIIIHH', d[p + 4:p + 30])
        name = d[p + 30:p + 30 + nl].decode('utf-8', 'replace')
        q = p + 30 + nl + el
        if meth == 8:
            data, q2 = inflate(d, q)
        else:
            data = d[q:q + cs]
            q2 = q + cs
        if fl & 0x08:
            if d[q2:q2 + 4] == b'PK\x07\x08':
                q2 += 16
            else:
                q2 += 12
        safe = name.replace('..', '_').lstrip('/\\')
        dst = os.path.join(outdir, safe.replace('/', os.sep))
        os.makedirs(os.path.dirname(dst) or outdir, exist_ok=True)
        with open(dst, 'wb') as f:
            f.write(data)
        print('  #%-2d %-56s %9d -> %9d' % (idx, name[:56], cs, len(data)))
        total += len(data)
        idx += 1
        p = q2
    print('[+] %d entries, %d bytes -> %s  (next bytes: %s)' % (idx, total, outdir, d[p:p + 8].hex(' ')))


if __name__ == '__main__':
    unpack(sys.argv[1], sys.argv[2])
