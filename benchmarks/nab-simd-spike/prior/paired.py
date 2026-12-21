from pathlib import Path
root=Path('indexers/newznab-common/src')
s=(root/'bench.rs').read_text()
s=s.replace('fn bench_mode()->Mode{MODE.get().copied().unwrap_or(Mode::Stock)}','''thread_local!{pub static ACTIVE:std::cell::Cell<Mode>=const{std::cell::Cell::new(Mode::Stock)};}
fn bench_mode()->Mode{ACTIVE.get()}''')
(root/'paired.rs').write_text(s)
manifest=root.parent/'Cargo.toml'
assert 'path="src/audit.rs"' in manifest.read_text()
manifest.write_text(manifest.read_text().replace('path="src/audit.rs"','path="src/paired.rs"'))
d=Path('src/driver.rs').read_text()
d=d[:d.index(' let mode=args[3]') if ' let mode=args[3]' in d else d.index('let mode=args[3]')]+'''
 RSS_SYNC.set(args[3]=="rss").unwrap();
 rt::install_host_runtime(&Native);scryer_plugin_pdk::log::install_log(|_,_|{});
 PAGES.set((0..n/100).map(|i|feed(p,100,i*100,n).into_bytes()).collect()).unwrap();
 use newznab_common::{Mode::*,ACTIVE,FALLBACKS};
 let modes=[Stock,Guard,Tuned,Scalar,Neon];
 let mut measurements:[Vec<f64>;5]=Default::default();
 let mut expected=None;
 for j in 0..105{
 for k in 0..5{
 let i=(j+if j%2==0{k}else{4-k})%5;
 ACTIVE.set(modes[i]);
 let (out,stats)=block_on(one(p,n,None,&mut None));
 if j==0{
 let value=serde_json::to_value(&out).unwrap();
 assert!(expected.get_or_insert(value.clone())==&value);
 }
 if j>=5{measurements[i].push(stats[0])}
 drop(black_box(out));
 }
 }
 assert_eq!(FALLBACKS.load(std::sync::atomic::Ordering::Relaxed),0);
 println!("{}",serde_json::json!({"p":p,"n":n,"op":args[3],"samples":measurements}));
}
static RSS_SYNC:OnceLock<bool>=OnceLock::new();
'''
Path('src/paired_driver.rs').write_text(d)
Path('src/paired.rs').write_text(Path('src/main.rs').read_text().replace('include!("driver.rs")','include!("paired_driver.rs")'))
