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
 let p=args[1].as_str();let n:usize=args[2].parse().unwrap();let mode=args[3].as_str();RSS_SYNC.set(n>100||args[4]=="rss").unwrap();
 rt::install_host_runtime(&Native);scryer_plugin_pdk::log::install_log(|_,_|{});
 PAGES.set((0..n/100).map(|i|feed(p,100,i*100,n).into_bytes()).collect()).unwrap();
 use newznab_common::{Mode,MODE,FALLBACKS};
 MODE.set(match mode{"native"|"clean"=>Mode::Stock,"guard"=>Mode::Guard,"tuned"=>Mode::Tuned,"scalar"=>Mode::Scalar,"neon"=>Mode::Neon,_=>panic!()}).unwrap();
 if args[5]=="audit"{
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
 #[cfg(feature="alloc-count")]
 if args[5]=="alloc"{
 drop(block_on(one(p,n,None,&mut None)));
 alloc::reset();
 let result=block_on(one(p,n,None,&mut None));
 let info=alloc::metrics();
 drop(black_box(result));
 println!("{}",serde_json::json!({"provider":p,"op":args[4],"n":n,"mode":mode,"allocations":info}));return
 }
 let runtime=Runtime::new("clean",p);
 if args[5]=="verify"{
 let expected=serde_json::to_value(block_on(one(p,n,None,&mut None)).0).unwrap();
 let actual=serde_json::to_value(block_on(one(p,n,Some(&runtime),&mut None)).0).unwrap();
 assert!(expected==actual,"outputs differ {mode} {p} {n}");
 println!("{p} {n} {mode} matches");
 }else{batch(p,n,(mode=="clean").then_some(&runtime),&args);}
 assert_eq!(FALLBACKS.load(std::sync::atomic::Ordering::Relaxed),0);
 black_box(runtime);
}
static RSS_SYNC:OnceLock<bool>=OnceLock::new();
fn batch(p:&str,n:usize,r:Option<&Runtime>,args:&[String]){
 use std::sync::{Barrier,atomic::{AtomicBool,Ordering}};
 let workers:usize=args[5].parse().unwrap();let total:usize=args[6].parse().unwrap();
 let rounds:usize=args[7].parse().unwrap();
 let sample=args[8]=="mem";
 let done=AtomicBool::new(false);let gate=Barrier::new(workers+1);
 let baseline=mem();
 std::thread::scope(|sc|{
 let monitor=sample.then(||sc.spawn(||{
 let mut peak=baseline;
 while !done.load(Ordering::Relaxed){peak=peak.max(mem());std::thread::sleep(std::time::Duration::from_micros(250));}
 peak
 }));
 let mut threads=vec![];
 for w in 0..workers{
 let gate=&gate;
 threads.push(sc.spawn(move||{
 let mut slots:Vec<_>=(w..total).step_by(workers).map(|_|(None,HashMap::new())).collect();
 let mut all=vec![];
 for j in 0..=rounds{
 gate.wait();
 for (a,state) in &mut slots{
 STATE.with_borrow_mut(|s|std::mem::swap(s,state));
 let (output,t)=block_on(one(p,n,r,a));
 drop(black_box(output));
 STATE.with_borrow_mut(|s|std::mem::swap(s,state));
 if j!=0{all.push(t)}
 }
 gate.wait();
 }
 gate.wait();all
 }));
 }
 let mut wall=vec![];let mut cpu_ms=vec![];
 for j in 0..=rounds{
 let c=clock();let t=Instant::now();gate.wait();gate.wait();
 let elapsed=t.elapsed().as_secs_f64()*1e3;let used=clock()-c;
 if j!=0{wall.push(elapsed);cpu_ms.push(used)}
 }
 let idle=mem();done.store(true,Ordering::Relaxed);
 let peak=monitor.map(|h|h.join().unwrap()).unwrap_or_default().max(idle);
 gate.wait();
 let all:Vec<_>=threads.into_iter().flat_map(|h|h.join().unwrap()).collect();
 let med=|mut a:Vec<f64>|{a.sort_by(f64::total_cmp);a[a.len()/2]};
 let fields:Vec<_>=(0..7).map(|i|med(all.iter().map(|t|t[i]).collect())).collect();
 let boundary=med(all.iter().map(|t|t[1]+t[2]+t[3]).collect());
 println!("{}",serde_json::json!({"provider":p,"n":n,"mode":args[3],"op":args[4],"workers":workers,"count":total,"rounds":rounds,"ms":med(wall),"cpu":med(cpu_ms),"stats":fields,"boundary":boundary,"baseline":baseline,"peak":peak,"idle":idle,"sampled":sample}));
 });
}
