import json,subprocess
tags=['newznab','torznab']
cases={}
for ns in tags:
 def rss(body,pre=''):
  return f'<rss xmlns:{ns}="urn:{ns}"><channel>{pre}<item>{body}</item></channel></rss>'
 t='<title>Feed</title>'
 for label,xml in {
 'paired':rss(t+f'<{ns}:attr value="123" name="size"></{ns}:attr>'),
 'escaped':rss('<title>日本語 &amp; café &#x26; xyz</title>'+f'<{ns}:attr name="id" value="a&amp;b" />'),
 'empty':rss(t+'<category/><category> 5040 </category>'),
 'cdata':rss('<title><![CDATA[A & B]]></title>'),
 'comment':rss(t+'<!-- note -->'),
 'limits':rss(t,f'<{ns}:apilimits apimax="500" apicurrent="11"/>'),
 'multiple enclosures':rss(t+'<enclosure url="a" type="x"/><enclosure url="b" type="application/x-nzb"/>'),
 'single quotes':rss(t+f"<{ns}:attr name='category' value='5040'/>"),
 'late error':rss(t+'<error code="102" description="bad"/>'),
 'late account':rss(t+'<account status="disabled"/>'),
 'truncated':rss(t)[:-8],
 'mismatched':rss('<title>A</guid>'),
 'unknown field':rss(t+'<custom>data</custom>'),
 'namespace override':rss(t+f'<{ns}:attr xmlns:{ns}="urn:alt" name="size" value="12"/>'),
 'encoded whitespace':rss('<title>&#x20;Title</title>'),
 'unknown entity':rss('<title>A&nbsp;B</title>'),
 'missing title':rss('<guid>G</guid>'),
 'quoted greater':rss(t+f'<{ns}:attr name="x" value="3>2"/>'),
 'channel image':rss(t,'<image><url>example</url></image>'),
 'long text':rss('<title>'+'a'*8193+'</title>'),
 }.items(): cases[ns+' '+label]=xml
 for k in range(1,65):
  cases[ns+' align '+str(k)]=rss('<title>'+'x'*k+'</title>'+f'<{ns}:attr name="language" value="'+'y'*k+'"/>')
for mode in ['native','guard','tuned','scalar','neon']:
 data=''.join(json.dumps(v)+'\n' for v in cases.values())
 r=subprocess.run(['./audit','newznab','100',mode,'search','edge'],input=data,text=True,capture_output=True,timeout=15,check=True)
 outputs=[json.loads(x) for x in r.stdout.splitlines()]
 assert len(outputs)==len(cases)
 if mode=='native':base=outputs
 diffs=[key for key,(_,x),(_,y) in zip(cases,base,outputs) if x!=y]
 print(mode,len(outputs),'fallback',sum(x[0] for x in outputs),'differences',diffs)
 assert not diffs
