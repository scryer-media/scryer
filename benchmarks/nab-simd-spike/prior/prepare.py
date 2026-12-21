from pathlib import Path
import re
root=Path('indexers/newznab-common/src')
s=(root/'lib.rs').read_text()
def edit(start,until,a,b,count=1):
 global s
 i=s.index(start); j=s.index(until,i)
 assert s[i:j].count(a)==count,(a,s[i:j].count(a))
 s=s[:i]+s[i:j].replace(a,b)+s[j:]
s=s.replace('fn parse_error_xml(body: &str) -> Option<(String, String)> {','''fn parse_error_xml(body: &str) -> Option<(String, String)> {
    if bench_mode()!=Mode::Stock && !body.contains("<error") && !body.contains("<account"){return None;}
''')
s=s.replace('let body = String::from_utf8_lossy(&resp.body).to_string();','''let body=if tuned(){String::from_utf8(resp.body).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())}else{String::from_utf8_lossy(&resp.body).to_string()};''')
before=s.index('fn parse_newznab_xml(')
end=s.index('/// `<newznab:attr>`',before)
original=s[before:end]
q=original.replace('fn parse_newznab_xml(', 'fn tuned_xml(')
q=q.replace('reader.read_event_into(&mut buf)','reader.read_event()').replace('let mut buf = Vec::new();','').replace('buf.clear();','')
q=re.sub(r'push_attr_element\(e, &mut attrs\);\s+push_original_attr_element\(e, reader.resolver\(\), &mut attributes\);','''let old=attrs.len();
                    push_attr_element(e,&mut attrs);
                    if let Some((k,v))=attrs.get(old){
                     let name=e.name();
                     let ns=name.as_ref().split_once(':').map(|(prefix,_)|prefix);
                     let uri=match reader.resolver().resolve_element(name).0{
                      quick_xml::name::ResolveResult::Bound(uri)=>Some(uri.as_ref().to_owned()),_=>None};
                     attributes.push(PluginReleaseAttribute{origin:PluginReleaseAttributeOrigin::Attribute,namespace:ns.map(str::to_owned),namespace_uri:uri,name:k.clone(),value:v.clone()});
                    }''',q)
assert 'push_original_attr_element' not in q
q=q.replace('let tag_name = e.name().as_ref().to_string();','let qualified=e.name(); let tag_name=qualified.as_ref();').replace('tag_name.as_str()','tag_name').replace('current_tag = Some(tag_name);','current_tag = Some(tag_name.to_owned());')
q=q.replace('if let Some(ref t) = title {','if let Some(t) = title.take() {').replace('title: t.clone(),','title:t,')
for v in ['link','download_url','pub_date','guid']:q=q.replace(v+'.clone()',v+'.take()')
q=q.replace('attributes: std::mem::take(&mut attributes),','attributes: {attributes.shrink_to_fit();std::mem::take(&mut attributes)},')
i=q.index('if let Some(t) = title.take()')
j=q.index('results.push(result);',i)+len('results.push(result);')
finish=q[i:j]+'}}}'
s=s[:before]+original.replace('    // Text is not trimmed','''    match bench_mode(){
      Mode::Stock|Mode::Guard=>(),
      Mode::Tuned=>return tuned_xml(body,limit,extract_fn),
      Mode::Scalar|Mode::Neon=>{
        let parsed=if bench_mode()==Mode::Neon {fast::<true>(body,limit,extract_fn)}else{fast::<false>(body,limit,extract_fn)};
        if let Some(result)=parsed {return Ok(result)}
        FALLBACKS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
        return tuned_xml(body,limit,extract_fn)
      }
    }
    // Text is not trimmed''')+q+s[end:]
s+='\n'+Path('fast.rs').read_text().replace('/*finish*/',finish)
def norm(s):
 pattern=r'let normalized(?:: String)? = name\s*\.chars\(\)\s*\.filter\(\|ch\| ch.is_ascii_alphanumeric\(\)\)\s*\.collect::<String>\(\)\s*\.to_ascii_lowercase\(\);'
 s,n=re.subn(pattern,'let normalized = newznab_common::bench_key(name);',s,count=1)
 assert n==1
 return s.replace('match normalized.as_str() {','match normalized.as_ref() {',1)
s=norm(s).replace('newznab_common::bench_key(name)','bench_key(name)')
edit('fn apply_standard_attrs(', 'fn set_external_id(', 'let normalized = normalize_attribute_name(name);','let normalized=bench_key(name);')
edit('fn apply_standard_attrs(', 'fn set_external_id(', 'match normalized.as_str()', 'match normalized.as_ref()',2)
(root/'bench.rs').write_text(s)
Path('src/tor_fast.rs').write_text(norm(Path('src/torznab.rs').read_text()))
