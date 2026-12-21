from pathlib import Path
for p in ['newznab','torznab']:
 s=Path('indexers/'+p+'/src/lib.rs').read_text()
 body=s[s.index('async fn search('):s.index('scryer_plugin_pdk::scryer_indexer_component_main!')]
 Path('src/'+p+'.rs').write_text('#![allow(unused)]\n'+s[:s.index('fn build_descriptor()')].replace("mod provider_profiles;","")+body.replace("async fn search(","pub async fn search("))
