"""Build a private MINI-JV ROM tree from a base set or the full expansion set."""
import sys, shutil
from pathlib import Path
if not __debug__:
 raise SystemExit("Run without -O to validate ROM sizes")
dest=Path(sys.argv[2])
src=Path(sys.argv[1])
files={}
def add(p,name,size):
 assert p.stat().st_size==size,p.name
 files[name]=p
for k,n in [('rom1',32768),('rom2',262144),('waverom1',2097152),('waverom2',2097152),('nvram',32768)]:
 name='jv880_'+k+'.bin'
 add(src/name,name,n)
rom=files['jv880_rom2.bin'].read_bytes()
assert b'VERSION 1.00' in rom
def names(buf,start,n):
 assert 0<=start and start+n*362<=len(buf)
 return [''.join(chr(c) if 32<=c<127 else ' ' for c in buf[start+i*362:start+i*362+12]).strip() for i in range(n)]
banks=[names(rom,start,64) for start in [0x10ce0,0x18ce0,0x08ce0]]
# Address and data line mapping from upstream/dsp/mcu.cpp, only decode name bytes.
def address(i):
 return (i&~0xfffff)|sum(1<<j for k,j in enumerate([2,0,3,4,1,9,13,10,18,17,6,15,11,16,8,5,12,7,14,19]) if i>>k&1)
lut=bytes(sum(1<<k for k,j in enumerate([2,0,4,5,7,6,3,1]) if v>>j&1) for v in range(256))
if any(src.glob("SR-JV80-*")) or (src/"rd500_patches.bin").exists():
 for number in range(1,20):
  p,=src.glob(f'SR-JV80-{number:02} * - CS 0x*.[bB][iI][nN]')
  label,cs=p.stem.split(' - CS ')
  add(p,'expansions/'+label.replace(' ','_')+'.bin',8388608)
  data=p.read_bytes()
  assert sum(data)==int(cs,16),p.name
  def read(i,n):return bytes(lut[data[address(x)]] for x in range(i,i+n))
  count=int.from_bytes(read(102,2),'big'); start=int.from_bytes(read(140,4),'big')
  assert 0<count<=256 and start+count*362<=len(data)
  banks.append([read(start+i*362,12).decode('ascii','replace').replace('\t',' ').replace('\r',' ').replace('\n',' ').strip() for i in range(count)])
 add(src/'rd500_expansion.bin','expansions/SR-JV80-RD500.bin',8388608)
 add(src/'rd500_patches.bin','rd500_patches.bin',131072)
 rd=files['rd500_patches.bin'].read_bytes()
 bank=[]
 for base,letter in zip([0,0x7690,0x11ea2],'ABC'):
  assert rd[base+16:base+31]==('RD-500 Preset '+letter).encode()
  bank.extend(letter+':'+(name or f'{j+1:02} empty') for j,name in enumerate(names(rd,base+0xce0,64)))
 banks.append(bank)
else:
 banks.extend([["Unavailable"] for _ in range(20)])
print('Banks:',list(map(len,banks)),'total:',sum(map(len,banks)),file=sys.stderr)
catalog=''.join('\t'.join(row)+'\n' for row in banks).encode()
assert len(banks)==23 and all(0<len(b)<=255 for b in banks)
dest.mkdir(parents=True)
for name,p in files.items():
 out=dest/name
 out.parent.mkdir(exist_ok=True)
 shutil.copyfile(p,out)
(dest/"catalog.tsv").write_bytes(catalog)
