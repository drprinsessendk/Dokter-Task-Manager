use std::collections::HashMap;
use std::time::Instant;
#[derive(Clone, Default)]
pub struct ProcRow { pub pid:u32,pub handles:u32,pub private_bytes:u64,pub private_ws:Option<u64>,pub name:String,pub path:String,pub cpu:f32,pub cpu_ready:bool,pub ram:u64,pub ram_ready:bool,pub total:f64,pub started:u64,pub threads:u32,pub session:u32,pub priority:String,pub title:String }
impl ProcRow {
 pub fn displayed_ram(&self, private:bool)->Option<u64>{if private{self.private_ws}else{self.ram_ready.then_some(self.ram)}}
}
#[derive(Clone, Default)]
pub struct History { pub name:String,pub path:String,pub cpu:f64,pub peak:u64,pub seen:String }
#[derive(Clone, Default)]
pub struct Device { pub name:String,pub load:Option<f32> }
#[derive(Clone, Default)]
pub struct Hardware {pub category:String,pub name:String,pub details:String}
#[derive(Clone, Default)]
pub struct Service {pub name:String,pub display:String,pub state:String,pub mode:String,pub pid:u32,pub path:String}
#[derive(Clone, Default)]
pub struct User {pub id:u32,pub name:String,pub state:String,pub station:String}
#[derive(Clone, Default)]
pub struct Startup {pub id:String,pub name:String,pub command:String,pub path:String,pub location:String,pub enabled:Option<bool>,pub machine:bool,pub approved:String,pub value:String}
#[derive(Clone, Default)]
pub struct Snapshot {pub sampled_at:Option<Instant>,pub processes:Vec<ProcRow>,pub cpu:Option<f32>,pub ram:Option<f32>,pub used:u64,pub capacity:u64,pub cpu_name:String,pub cores:usize,pub logical:usize,pub gpus:Vec<Device>,pub disks:Vec<Device>,pub nets:Vec<Device>,pub hardware:Vec<Hardware>,pub services:Vec<Service>,pub users:Vec<User>,pub startups:Vec<Startup>,pub disk:Option<f32>,pub net:Option<f32>,pub net_mbps:Option<f64>,pub warnings:Vec<String>,pub aux_ready:bool}
impl Snapshot {pub fn gpu(&self)->Option<f32>{self.gpus.iter().filter_map(|x|x.load).reduce(f32::max)}}
pub fn pct(v:Option<f32>)->String{v.map(|n|format!("{:.1}%",n).replace('.',",")).unwrap_or("—".into())}
pub fn gib(v:u64)->String{format!("{:.1} GiB",v as f64/1073741824.0).replace('.',",")}
#[derive(Default)]
pub struct HistoryTracker { previous:HashMap<(u32,u64),((String,String),f64,u64)>, epoch:u64 }
impl HistoryTracker {
 pub fn update(&mut self,hist:&mut HashMap<(String,String),History>,s:&Snapshot){
  self.epoch=self.epoch.wrapping_add(1);let epoch=self.epoch;let now=chrono::Local::now().format("%H:%M:%S").to_string();
  for p in &s.processes{if p.started==0{continue;}let id=(p.pid,p.started);let tracked=self.previous.entry(id).or_insert_with(||((p.name.to_lowercase(),p.path.to_lowercase()),p.total,epoch));
   let delta=(p.total-tracked.1).max(0.);tracked.1=p.total;tracked.2=epoch;
   if let Some(h)=hist.get_mut(&tracked.0){h.cpu+=delta;h.peak=h.peak.max(p.ram);h.seen.clear();h.seen.push_str(&now);}else{hist.insert(tracked.0.clone(),History{name:p.name.clone(),path:p.path.clone(),cpu:delta,peak:p.ram,seen:now.clone()});}
  }self.previous.retain(|_,v|v.2==epoch);
 }
}
pub type Graphs = HashMap<String,Vec<(Instant,Option<f32>)>>;
pub fn record(g:&mut Graphs,s:&Snapshot){let now=s.sampled_at.unwrap_or_else(Instant::now);for (k,v) in [("Processor",s.cpu),("Grafikkort",s.gpu()),("Hukommelse",s.ram),("Lager",s.disk),("Netværk",s.net)] {let a=g.entry(k.into()).or_default();a.push((now,v));a.retain(|(t,_)|now.duration_since(*t).as_secs_f32()<=90.0);}}
