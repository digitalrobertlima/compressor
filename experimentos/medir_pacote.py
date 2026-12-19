"""Comprime o pacote .cpx (saída do preflate-poc) com brotli, xz e zstd.
Uso: python3 medir_pacote.py arquivo.pdf arquivo.cpx
"""
import sys, lzma, brotli, zstandard

for nome in sys.argv[1:]:
    d = open(nome, "rb").read()
    r = {
        "brotli 11": len(brotli.compress(d, quality=11, lgwin=24)),
        "xz -9e": len(lzma.compress(d, format=lzma.FORMAT_RAW,
                      filters=[{"id": lzma.FILTER_LZMA2, "preset": 9 | lzma.PRESET_EXTREME}])),
        "zstd 22": len(zstandard.ZstdCompressor(level=22).compress(d)),
    }
    print(f"{nome}: {len(d):,} B ->", ", ".join(f"{k}: {v:,} B" for k, v in r.items()))
