import subprocess,sys,random
kind=sys.argv[1]
cases=[]
modes=['native','guard','tuned','scalar','neon','clean']
for p in ['newznab','torznab']:
 for op,n in [('search',100),('rss',100),('rss',1000)]:
  for mode in modes:
   if kind in ('verify','alloc') and mode=='clean':continue
   if kind in ('batch','mem') and mode in ('scalar','guard'):continue
   if kind=='mem' and op=='rss' and n==100:continue
   a={'verify':['verify'],'alloc':['alloc'],'single':[1,1,41,'time'],'batch':[8,50,9,'time'],'mem':[8,50,3,'mem']}[kind]
   cases.append(['./counts' if kind=='alloc' else './speed',p,n,mode,op,*a])
for rep in range(3 if kind in ('mem','single') else 1):
 random.Random(72+rep).shuffle(cases)
 for c in cases:
  r=subprocess.run(list(map(str,c)),timeout=60,check=True,capture_output=False)
