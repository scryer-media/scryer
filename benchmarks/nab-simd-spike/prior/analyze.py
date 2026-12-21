from statistics import median
import csv,json
with open('paired.csv','w') as f:
 w=csv.writer(f)
 w.writerow(['provider','operation','results','native_ms','prefilter_ms','tuned_quick_ms','scalar_ms','neon_ms','prefilter_pct_saved','neon_vs_scalar_pct_saved','neon_wins_per_100'])
 for l in open('paired.jsonl'):
  d=json.loads(l); cols=d['samples']
  assert all(len(c)==100 for c in cols)
  def delta(i,j):return round(median(100*(1-b/a) for a,b in zip(cols[i],cols[j])),2)
  w.writerow([d['p'],d['op'],d['n'],*[round(median(c),4) for c in cols],delta(0,1),delta(3,4),sum(b<a for a,b in zip(cols[3],cols[4]))])
