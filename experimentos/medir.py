import sys,lzma,brotli,zstandard,subprocess,os
from pypdf import PdfReader
f=sys.argv[1]; raw=open(f,'rb').read()
print(f"original PDF: {len(raw):,} B")
subprocess.run(["qpdf","--stream-data=uncompress","--object-streams=disable",f,"/tmp/unc.pdf"],check=True)
unc=open("/tmp/unc.pdf",'rb').read()
print(f"PDF descomprimido (qpdf): {len(unc):,} B")
for n,fn in [("xz -9e",lambda d:lzma.compress(d,preset=9|lzma.PRESET_EXTREME)),("brotli 11",lambda d:brotli.compress(d,quality=11)),("zstd 22",lambda d:zstandard.ZstdCompressor(level=22).compress(d))]:
    print(f"  PDF inteiro, sem perda, {n}: {len(fn(unc)):,} B")
txt="\n".join(p.extract_text() for p in PdfReader(f).pages).encode()
print(f"só o texto extraído: {len(txt):,} B")
for n,fn in [("xz -9e",lambda d:lzma.compress(d,format=lzma.FORMAT_RAW,filters=[{"id":lzma.FILTER_LZMA2,"preset":9|lzma.PRESET_EXTREME}])),("brotli 11",lambda d:brotli.compress(d,quality=11))]:
    print(f"  texto, {n}: {len(fn(txt)):,} B")
