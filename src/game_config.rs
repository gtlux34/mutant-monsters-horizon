//! Server-authoritative config mirrors the upstream CommonConfig and ServerConfig.
//! JSON was chosen because the guest already ships the JSON parser, avoiding a second parser.
use mod_api::*;
use serde_json::Value;
use std::{collections::HashMap,sync::{OnceLock,RwLock}};
const MOD:&str="mutantmonsters";const COMMON:&str="mutantmonsters-common.json";const SERVER:&str="mutantmonsters-server.json";
pub const SCALE:u32=10_000;
const COMMON_DEFAULT:&str=r#"{
  "mutant_creeper_spawn_weight": 0.05,
  "mutant_enderman_spawn_weight": 0.05,
  "mutant_skeleton_spawn_weight": 0.05,
  "mutant_zombie_spawn_weight": 0.05
}
"#;
const SERVER_DEFAULT:&str=r#"{
  "endersoul_hand_teleport_distance": 256,
  "mutant_x_conversions": [
    "minecraft:creeper,mutantmonsters:mutant_creeper",
    "minecraft:enderman,mutantmonsters:mutant_enderman",
    "minecraft:skeleton,mutantmonsters:mutant_skeleton",
    "minecraft:snow_golem,mutantmonsters:mutant_snow_golem",
    "minecraft:zombie,mutantmonsters:mutant_zombie",
    "minecraft:pig,mutantmonsters:spider_pig"
  ]
}
"#;
const KEYS:[&str;4]=["mutant_creeper_spawn_weight","mutant_enderman_spawn_weight","mutant_skeleton_spawn_weight","mutant_zombie_spawn_weight"];
#[derive(Clone,Debug,PartialEq)]struct Common{weights:[u32;4]}
#[derive(Clone,Debug,PartialEq)]struct Server{distance:u16,conversions:HashMap<String,String>}
fn normalize(s:&str)->Option<String>{let s=s.trim();let id=if s.contains(':'){s.to_owned()}else{format!("minecraft:{s}")};if id.len()>256||Identifier::parse(&id).is_err(){None}else{Some(id)}}
fn parse_common(text:&str)->Option<Common>{let data:Value=serde_json::from_str(text).ok()?;let obj=data.as_object()?;let mut weights=[500;4];for(i,key)in KEYS.into_iter().enumerate(){if let Some(v)=obj.get(key){let n=v.as_f64()?;if !n.is_finite()||!(0.0..=1024.0).contains(&n){return None;}weights[i]=(n*f64::from(SCALE)).round()as u32;}}Some(Common{weights})}
fn parse_server(text:&str)->Option<Server>{let data:Value=serde_json::from_str(text).ok()?;let obj=data.as_object()?;let distance=match obj.get("endersoul_hand_teleport_distance"){Some(v)=>{let n=v.as_u64()?;if n>512{return None;}n as u16},None=>256};let defaults:Value=serde_json::from_str(SERVER_DEFAULT).ok()?;let values=obj.get("mutant_x_conversions").unwrap_or(&defaults["mutant_x_conversions"]).as_array()?;if values.len()>512{return None;}let mut conversions=HashMap::new();for v in values{let s=v.as_str()?;let (from,to)=s.split_once(',')?;if to.contains(','){return None;}let(from,to)=(normalize(from)?,normalize(to)?);conversions.insert(from,to);}Some(Server{distance,conversions})}
fn common()->&'static RwLock<Common>{static S:OnceLock<RwLock<Common>>=OnceLock::new();S.get_or_init(||RwLock::new(parse_common(COMMON_DEFAULT).unwrap()))}
fn server()->&'static RwLock<Server>{static S:OnceLock<RwLock<Server>>=OnceLock::new();S.get_or_init(||RwLock::new(parse_server(SERVER_DEFAULT).unwrap()))}
pub fn weights()->[u32;4]{common().read().unwrap().weights}
pub fn distance()->f64{f64::from(server().read().unwrap().distance)}
pub fn convert(k:&str,baby:bool,unluck:bool)->Option<String>{if baby||k=="minecraft:pig"&&!unluck{return None;}server().read().unwrap().conversions.get(k).cloned()}
pub fn is_mutant(k:&str)->bool{server().read().unwrap().conversions.values().any(|v|v==k)}
pub fn register(e:&mut RegisterConfigsEvent){e.configs.push(Config::new(MOD,ConfigKind::Common,COMMON_DEFAULT).file(COMMON));e.configs.push(Config::new(MOD,ConfigKind::Server,SERVER_DEFAULT).file(SERVER));}
pub fn load(c:&ConfigFile){if c.mod_id!=MOD{return;}match(c.kind,c.file.as_str()){(ConfigKind::Common,COMMON)=>{if let Some(v)=parse_common(&c.text){*common().write().unwrap()=v;}else{eprintln!("Mutant Monsters: invalid common config; last valid values retained");}},(ConfigKind::Server,SERVER)=>{if let Some(v)=parse_server(&c.text){*server().write().unwrap()=v;}else{eprintln!("Mutant Monsters: invalid server config; last valid values retained");}},_=>{}}}
pub fn unload(c:&ConfigFile){if c.mod_id==MOD&&c.kind==ConfigKind::Server&&c.file==SERVER{*server().write().unwrap()=parse_server(SERVER_DEFAULT).unwrap();}}
#[cfg(test)]mod tests{use super::*;#[test]fn defaults_and_bounds(){assert_eq!(parse_common(COMMON_DEFAULT).unwrap().weights,[500;4]);assert_eq!(parse_common(r#"{"mutant_creeper_spawn_weight":0,"mutant_enderman_spawn_weight":0.01}"#).unwrap().weights,[0,100,500,500]);assert!(parse_common(r#"{"mutant_creeper_spawn_weight":-0.1}"#).is_none());assert!(parse_common(r#"{"mutant_creeper_spawn_weight":1025}"#).is_none());assert_eq!(parse_server(SERVER_DEFAULT).unwrap().conversions.len(),6);assert!(parse_server(r#"{"endersoul_hand_teleport_distance":513}"#).is_none());assert_eq!(parse_server(r#"{"endersoul_hand_teleport_distance":0,"mutant_x_conversions":[]}"#).unwrap().distance,0);}#[test]fn optional_namespace_and_bad_ids(){let c=parse_server(r#"{"mutant_x_conversions":["zombie,mutantmonsters:mutant_zombie","mod:foo,creeper"]}"#).unwrap();assert_eq!(c.conversions["minecraft:zombie"],"mutantmonsters:mutant_zombie");assert_eq!(c.conversions["mod:foo"],"minecraft:creeper");assert!(parse_server(r#"{"mutant_x_conversions":["zombie,bad id"]}"#).is_none());}}
