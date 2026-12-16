import json
from pathlib import Path
src=json.load(open('upstream/params.json'))['params']
def extra(key,name,lo=0,hi=127,opts=None,default=0):
 return dict(key=key,name=name,min=lo,max=hi,options=opts or [],default=default)
pages=[]
def page(title,items):
 assert len(items)==8
 pages.append((title,[src[i].copy() if type(i)==int else i for i in items]))
src[0].update(min=-3,max=3)
src[19].update(key='local_patch',min=0,max=254,name='PATCH')
banks=['Preset A','Preset B','Internal','01 Pop','02 Orchestra','03 Piano','04 Vintage','05 World','06 Dance','07 Super Set','08 Keys','09 Session','10 Bass/Drum','11 Techno','12 HipHop','13 Vocal','14 Asia','15 FX','16 Orch II','17 Country','18 Latin','19 House','RD-500']
page('PLAY',[extra('bank_select','BANK',0,len(banks)-1,banks),19,1,2,13,14,15,16])
page('MACROS',[3,4,5,6,7,8,9,10])
page('COMMON',[0,225,226,227,228,229,230,232])
page('EFFECTS',[11,235,236,237,12,238,239,240])
page('CONTROL',[231,233,234,241,242,extra('pitch','BEND',-8192,8191),extra('mod_wheel','MOD'),extra('sustain','PEDAL',0,1,['OFF','ON'])])
for t in range(4):
 def tone(name,label,lo=0,hi=127,opts=None):
  return extra(f'nvram_tone_{t}_'+name,label,lo,hi,opts)
 def section(name,items):
  page(f'TONE {t+1}   /   {name}',[x+t*43 if type(x)==int else x for x in items])
 section('WAVE',[243,244,245,246,247,248,tone('level','LEVEL'),tone('pan','PAN',-64,63)])
 section('FILTER',[tone('cutofffrequency','CUTOFF'),tone('resonance','RESO'),tone('tvfenvdepth','ENV DEPTH',-63,63),tone('resonancemode','RESO MODE',0,1,['OFF','ON']),tone('reverbsendlevel','REV SEND'),tone('chorussendlevel','CHO SEND'),tone('velocityrangelower','VEL LOW'),tone('velocityrangeupper','VEL HIGH')])
 section('PITCH ENV',list(range(249,257)))
 section('FILTER ENV',list(range(257,265)))
 section('AMP ENV',[265,266,267,tone('penvdepth','P ENV DEP',-63,63),268,269,270,tone('tvaenvtime4','T4')])
 section('LFO 1',list(range(271,279)))
 section('LFO 2',[279,tone('pitchkeyfollow','P KEY FLW',0,15),*range(280,286)])
flat=[p for _,row in pages for p in row]
assert len(set(p['key'] for p in flat))==len(flat)==264
for p in flat:
 opts=p.get('options',[])
 if opts:p.update(min=0,max=len(opts)-1)
 if p['name'].startswith('NVRAM_'):p['name']='WAVE GRP'
 p['default']=max(p['min'],min(p['max'],p['default']))
if __name__=='__main__':
 with open('src/bank.rs','w') as f:
  print('const N:usize=264;\nstatic SPECS:[Spec;N]=[',file=f)
  for p in flat:
   print('Spec{key:"%s",name:"%s",lo:%f,hi:%f,options:&%s},'%(p['key'],p['name'],p['min'],p['max'],json.dumps(p.get('options',[]))),file=f)
  print('];\nconst DEFAULTS:[f64;N]=',[float((p['default']-p['min'])/(p['max']-p['min'])) for p in flat],';',file=f)
