import json,csv,statistics as st
data={f:[json.loads(x) for x in open(f+'.jsonl')] for f in ['single','alloc','batch','mem']}
def med(rows,fn):
 return round(st.median(map(fn,rows)),4) if rows else ''
with open('results.csv','w') as file:
 w=csv.writer(file)
 w.writerow(['provider','operation','results_per_indexer','mode','single_ms','batch_50_wall_ms','batch_50_cpu_ms','batch_50_peak_delta_MiB','alloc_calls','cumulative_requested_bytes','peak_live_heap_delta_bytes','live_output_delta_bytes'])
 for p in ['newznab','torznab']:
  for op,n in [('search',100),('rss',100),('rss',1000)]:
   for m in ['clean','native','guard','tuned','scalar','neon']:
    def subset(f):return [d for d in data[f] if (d['provider'],d['op'],d['n'],d['mode'])==(p,op,n,m)]
    s,b,a,r=map(subset,['single','batch','alloc','mem'])
    assert len(s)==3 and len(a)==int(m!='clean')
    w.writerow([p,op,n,m,med(s,lambda d:d['stats'][0]),med(b,lambda d:d['ms']),med(b,lambda d:d['cpu']),med(r,lambda d:d['peak']-d['baseline']),*(a[0]['allocations'] if a else ['']*4)])
