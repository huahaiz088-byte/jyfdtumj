# -*- coding: utf-8 -*-
"""
解析 EasyClick 流式 ZIP (.iec) —— 无中央目录，条目连续排列
每个条目: PK\x03\x04 + 本地头(bit3 置位, 尺寸在数据描述符里)
解法: 逐条读本地头 -> 用 zlib 流式解压直到 EOF -> 跳过 PK\x07\x08 描述符 -> 下一条
用法: python _iec_unpack.py <input.iec> <outdir>
"""
import sys, os, zlib, struct, hashlib

def parse(path, outdir):
    data = open(path, 'rb').read()
    n = len(data)
    off = 0
    count = 0
    total = 0
    os.makedirs(outdir, exist_ok=True)
    log = []

    while True:
        i = data.find(b'PK\x03\x04', off)
        if i < 0 or i >= n - 4:
            break
        if i + 30 > n:
            break
        (sig, ver, flags, method, mtime, mdate, crc, csize, usize,
         nlen, elen) = struct.unpack('<IHHHHHIIIHH', data[i:i + 30])
        name = data[i + 30:i + 30 + nlen].decode('utf-8', 'replace')
        extra = data[i + 30 + nlen:i + 30 + nlen + elen]
        body = i + 30 + nlen + elen

        if method == 8:  # deflate
            do = zlib.decompressobj(-15)
            try:
                out = do.decompress(data[body:])
                out += do.flush()
            except Exception as e:
                log.append('ERR %s %s' % (name, e))
                off = body + 1
                continue
            consumed = len(data) - body - len(do.unused_data)
        elif method == 0:  # stored, 尺寸在描述符里不可知 -> 退化处理
            # 找下一个 PK\x07\x08 / PK\x03\x04
            nxt = data.find(b'PK\x07\x08', body)
            consumed = (nxt - body) if nxt > 0 else 0
            out = data[body:body + consumed]
            if nxt < 0:
                log.append('STORED-NO-DESC %s' % name)
        else:
            log.append('METHOD %d %s' % (method, name))
            off = body + 1
            continue

        # 跳过数据描述符
        after = body + consumed
        if data[after:after + 4] == b'PK\x07\x08':
            after += 16
        off = after
        count += 1
        total += len(out)

        safe = name.replace('\\', '/').lstrip('/')
        dst = os.path.join(outdir, safe)
        if name.endswith('/'):
            os.makedirs(dst, exist_ok=True)
            continue
        os.makedirs(os.path.dirname(dst) or outdir, exist_ok=True)
        with open(dst, 'wb') as f:
            f.write(out)
        log.append('%-58s %8d -> %8d  [%s]' % (name, len(out), consumed, 'D' if method == 8 else 'S'))

    print('条目 %d  解压合计 %d 字节' % (count, total))
    for l in log:
        print(' ', l)


if __name__ == '__main__':
    parse(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else '_iec_out')
