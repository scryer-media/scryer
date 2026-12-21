# Generate an instrumented copy for counts, separate from the timing binaries.
from pathlib import Path
root=Path('indexers/newznab-common/src')
s=(root/'bench.rs').read_text()
s+='''
pub static COUNTS:[std::sync::atomic::AtomicUsize;5]=[const{std::sync::atomic::AtomicUsize::new(0)};5];
pub fn inspect_fixture(xml:&str)->serde_json::Value {
 if let Some(e)=parse_error_xml(xml){return serde_json::json!({"error":e})}
 match parse_newznab_feed(xml,true,100,extract_base_metadata){
 Ok((rows,lim,count))=>serde_json::json!({"rows":rows,"count":count,"caps":[lim.api_current,lim.api_max,lim.grab_current,lim.grab_max]}),
 Err(f)=>serde_json::json!({"fail":format!("{:?}",f.kind)})}
}
'''
for idx,fn in enumerate(['parse_error_xml','parse_newznab_xml','push_attr_element','parse_publish_epoch_seconds','apply_standard_attrs']):
 i=s.index('{',s.index('fn '+fn+'('))+1
 s=s[:i]+f'COUNTS[{idx}].fetch_add(1,std::sync::atomic::Ordering::Relaxed);'+s[i:]
(root/'audit.rs').write_text(s)
manifest=root.parent/'Cargo.toml'
assert 'path="src/bench.rs"' in manifest.read_text()
manifest.write_text(manifest.read_text().replace('path="src/bench.rs"','path="src/audit.rs"'))
driver=Path('src/driver.rs').read_text()
driver=driver.replace(' #[cfg(feature="alloc-count")]', ''' if args[5]=="audit"{
 let _=block_on(one(p,n,None,&mut None));
 let counts=newznab_common::COUNTS.each_ref().map(|c|c.load(std::sync::atomic::Ordering::Relaxed));
 println!("{p} {} {n} {counts:?}",args[4]);return
 }
 if args[5]=="edge"{
 use std::io::BufRead;
 for line in std::io::stdin().lock().lines(){
 let xml:String=serde_json::from_str(&line.unwrap()).unwrap();
 let out=newznab_common::inspect_fixture(&xml);
 let falls=FALLBACKS.swap(0,std::sync::atomic::Ordering::Relaxed);
 println!("{}",serde_json::json!([falls,out]));
 }
 return
 }
 #[cfg(feature="alloc-count")]''')
Path('src/auditdriver.rs').write_text(driver)
entry=Path('src/main.rs').read_text()
Path('src/audit.rs').write_text(entry.replace('include!("driver.rs")','include!("auditdriver.rs")'))
