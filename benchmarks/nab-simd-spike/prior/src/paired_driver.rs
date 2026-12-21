unsafe extern "C"{fn rss()->f64;fn cpu()->f64;}
// SAFETY: linked C helpers take no pointers and return double.
fn mem()->f64{unsafe{rss()}}
fn clock()->f64{unsafe{cpu()}}
type Actor=(Store<Ctx>,IndexerPlugin);
fn req(n:usize)->SearchRequest{
 SearchRequest{query:if n==100 && !RSS_SYNC.get().copied().unwrap(){"Sample Series".into()}else{String::new()},facet:Some("series".into()),categories:vec!["5000".into()],limit:n,
 rss_catch_up:(n>100).then(||PluginRssCatchUp{last_seen_published_at:"2023-01-01T00:00:00Z".into(),last_seen_identity:Some(format!("https://example.invalid/details/{:032x}",n-1))}),..Default::default()}
}
async fn one(p:&str,n:usize,rt:Option<&Runtime>,a:&mut Option<Actor>)->(Output,[f64;7]){
 CALLS.set(0);let q=req(n);let start=Instant::now();
 let mut stats=[0.;7];
 let response=if let Some(runtime)=rt{
 let request=serde_json::to_vec(&q).unwrap();
 if a.is_none(){*a=Some(runtime.actor().await);}
 let (s,plugin)=a.as_mut().unwrap();
 let bytes=s.run_concurrent(async move|acc|plugin.call_search(acc,request).await).await.unwrap().unwrap().unwrap();
 let returned=Instant::now();
 if *RSS_SYNC.get().unwrap(){a.take();}
 let decode=Instant::now();
 let result:PluginResult<HostResponse>=serde_json::from_slice(&bytes).unwrap();
 let end=Instant::now();
 stats[3]=(end-decode).as_secs_f64()*1e3;stats[4]=bytes.len() as f64;
 stats[5]=(decode-returned).as_secs_f64()*1e3;
 MARKS.with_borrow_mut(|m|{if !m.is_empty(){assert_eq!(m.len(),3);stats[1]=(m[1]-m[0]).as_secs_f64()*1e3;stats[6]=(m[2]-m[1]).as_secs_f64()*1e3;stats[2]=(returned-m[2]).as_secs_f64()*1e3;m.clear()}});
 match result{PluginResult::Ok(x)=>Output::Guest(x),PluginResult::Err(e)=>panic!("{e:?}")}
 }else{Output::Direct(if p=="newznab"{newznab::search(q).await.unwrap()}else{torznab::search(q).await.unwrap()})};
 stats[0]=start.elapsed().as_secs_f64()*1e3;
 assert_eq!(match &response{Output::Guest(v)=>v.results.len(),Output::Direct(v)=>v.results.len()},n,"pages {}",CALLS.get());assert_eq!(CALLS.get(),n/100);
 (response,stats)
}
fn main(){
 let args:Vec<_>=std::env::args().collect();
 let p=args[1].as_str();let n:usize=args[2].parse().unwrap();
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
