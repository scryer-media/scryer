mod newznab;
#[path="tor_fast.rs"] mod torznab;
#[cfg(feature="alloc-count")] mod alloc;
use std::{cell::RefCell,fmt::Write,time::Instant,sync::OnceLock,collections::HashMap,pin::Pin,hint::black_box};
use futures::executor::block_on;
use wasmtime::component::{Component,HasSelf,Linker,ResourceTable};
use wasmtime::{Config,Engine,Store};
use wasmtime_wasi::{WasiCtx,WasiCtxBuilder,WasiCtxView,WasiView};
use newznab_common::{SearchRequest,SearchResponse,PluginRssCatchUp};use host_sdk::{PluginResult,PluginSearchResponse as HostResponse}; #[derive(serde::Serialize)] #[serde(untagged)] enum Output{Guest(HostResponse),Direct(SearchResponse)}
use scryer_plugin_pdk::runtime as rt;
include!("feed.rs");
mod bindings{
wasmtime::component::bindgen!({world:"scryer:indexer/indexer-plugin@1.1.0",path:"pdk/scryer-plugin-pdk/wit/indexer-v1.1.0"});
}
use bindings::{IndexerPlugin,IndexerPluginPre,scryer::indexer::host::*};
struct Ctx{table:ResourceTable,wasi:WasiCtx}
impl WasiView for Ctx{fn ctx(&mut self)->WasiCtxView<'_>{WasiCtxView{ctx:&mut self.wasi,table:&mut self.table}}}
static PAGES:OnceLock<Vec<Vec<u8>>>=OnceLock::new();
thread_local!{
 static STATE:RefCell<HashMap<String,Vec<u8>>>=RefCell::default();
 static MARKS:RefCell<Vec<Instant>>=RefCell::default();
 static CALLS:std::cell::Cell<usize>=std::cell::Cell::new(0);
}
fn config(k:&str)->Option<String>{match k{
 "base_url"=>Some("https://example.invalid".into()),"api_key"=>Some("synthetic".into()),
 "bench-start"|"bench-encoded"|"bench-end"=>{MARKS.with_borrow_mut(|m|m.push(Instant::now()));None},_=>None}}
fn get(k:&str)->Option<Vec<u8>>{STATE.with_borrow(|m|m.get(k).cloned())}
fn cas(k:&str,e:Option<&[u8]>,r:Option<&[u8]>)->bool{
 STATE.with_borrow_mut(|m|{if m.get(k).map(Vec::as_slice)!=e{return false}
 if let Some(v)=r{m.insert(k.into(),v.to_vec());}else{m.remove(k);}true})
}
fn page(url:&str)->Vec<u8>{
 if url.contains("t=caps"){return br#"<caps><searching><search available="yes" supportedParams="q"/><tv-search available="yes" supportedParams="q,season,ep,tvdbid"/></searching></caps>"#.to_vec()}
 let offset=url.split("offset=").nth(1).and_then(|x|x.split('&').next()?.parse::<usize>().ok()).unwrap_or_default();
 CALLS.set(CALLS.get()+1);
 PAGES.get().unwrap()[offset/100].clone()
}
thread_local!{static TIME:std::cell::Cell<u64>=std::cell::Cell::new(1000000);} fn now()->u64{1800000000000+TIME.get()} fn advance(t:u64){TIME.set(TIME.get()+t.max(1));}
impl Host for Ctx{
 fn monotonic_now_ms(&mut self)->u64{TIME.get()}
 fn operation_deadline_monotonic_ms(&mut self)->u64{TIME.get()+1000000}
 fn wall_now_ms(&mut self)->u64{now()}
 fn config_get(&mut self,k:String)->Option<String>{config(&k)}
 fn provider_profile(&mut self)->Option<Vec<u8>>{None}
 fn state_get(&mut self,k:String)->Option<Vec<u8>>{get(&k)}
 fn state_cas(&mut self,k:String,e:Option<Vec<u8>>,r:Option<Vec<u8>>)->bool{cas(&k,e.as_deref(),r.as_deref())}
 fn log(&mut self,_:LogLevel,_:String){}
}
impl HostWithStore<Ctx> for HasSelf<Ctx>{
 async fn http(_: &wasmtime::component::Accessor<Ctx,Self>,r:HttpRequest)->Result<HttpResponse,TransportError>{Ok(HttpResponse{status:200,headers:vec![],body:page(&r.url)})}
 async fn sleep(_: &wasmtime::component::Accessor<Ctx,Self>,t:u64){advance(t)}
 async fn emit_strategy_event(_: &wasmtime::component::Accessor<Ctx,Self>,_:Vec<u8>)->Result<(),StrategyEventError>{Err(StrategyEventError::NoActivePlan)}
}
struct Native;
impl rt::HostRuntime for Native{
 fn http_fields(&self,r:rt::PluginHttpRequest)->Pin<Box<dyn Future<Output=Result<rt::PluginHttpFieldsResponse,rt::HostError>>+'_>>{Box::pin(async move{Ok(rt::PluginHttpFieldsResponse{status:200,headers:vec![],body:page(&r.url)})})}
 fn sleep(&self,t:u64)->Pin<Box<dyn Future<Output=()>+'_>>{Box::pin(async move{advance(t)})}
 fn monotonic_now_ms(&self)->u64{TIME.get()}
 fn operation_deadline_monotonic_ms(&self)->u64{TIME.get()+1000000}
 fn wall_now_ms(&self)->u64{now()}
 fn config_get(&self,k:&str)->Option<String>{config(k)}
 fn provider_profile_bytes(&self)->Option<Vec<u8>>{None}
 fn state_get(&self,k:&str)->Option<Vec<u8>>{get(k)}
 fn state_cas(&self,k:&str,e:Option<&[u8]>,r:Option<&[u8]>)->bool{cas(k,e,r)}
 fn log(&self,_:scryer_plugin_pdk::log::LogLevel,_:&str){}
}
struct Runtime{engine:Engine,pre:IndexerPluginPre<Ctx>}
impl Runtime{
 fn new(dir:&str,p:&str)->Self{
 let mut c=Config::new();c.epoch_interruption(true).wasm_component_model(true).wasm_component_model_async(true).wasm_wide_arithmetic(false);
 let engine=Engine::new(&c).unwrap();
 let component=Component::from_file(&engine,format!("{dir}/{p}_indexer.wasm")).unwrap();
 let mut l=Linker::new(&engine);wasmtime_wasi::p2::add_to_linker_async(&mut l).unwrap();
 IndexerPlugin::add_to_linker::<Ctx,HasSelf<Ctx>>(&mut l,|x|x).unwrap();
 let pre=IndexerPluginPre::new(l.instantiate_pre(&component).unwrap()).unwrap();Self{engine,pre}
 }
 async fn actor(&self)->(Store<Ctx>,IndexerPlugin){
 let mut s=Store::new(&self.engine,Ctx{table:ResourceTable::new(),wasi:WasiCtxBuilder::new().build()});s.set_epoch_deadline(100000);
 let plugin=self.pre.instantiate_async(&mut s).await.unwrap();(s,plugin)
 }
}
include!("paired_driver.rs");
