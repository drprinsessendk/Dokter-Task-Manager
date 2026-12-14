use crate::model::*;
use std::{sync::{mpsc::{Sender,Receiver,RecvTimeoutError},Arc,Mutex},time::{Duration,Instant},collections::HashMap};
#[derive(Clone,Copy,PartialEq,Eq)]
pub struct Mode {pub page:usize,pub interval_ms:u64,pub paused:bool}
impl Default for Mode {fn default()->Self{Self{page:0,interval_ms:1500,paused:false}}}
pub enum Request {Scan, Mode(Mode), Action(Action)}
#[derive(Clone)]
pub enum Action { Kill(ProcRow,bool), Priority(ProcRow,u32), Affinity(ProcRow,usize), Service(String,String), Startup(Startup), Session(u32,bool), Run(String,String,bool), Open(String), Admin }
pub enum Event {Result(String)}
// Only the latest snapshot is retained, even while the window is minimized.
pub type Latest=Arc<Mutex<Snapshot>>;
pub fn worker(rx:Receiver<Request>,tx:Sender<Event>,latest:Latest,wake:impl Fn()){
 let mut snap=Snapshot::default();let mut tick=0u32;
 let mut mode=Mode::default();let mut next=Instant::now();let mut scan=false;let mut refresh=true;
 #[cfg(windows)] let mut win=win::WindowsData::new();
 #[cfg(windows)] let mut native=native::NativeSampler::new();
 loop {
  if refresh||(!mode.paused&&Instant::now()>=next){
   tick=tick.wrapping_add(1);
   #[cfg(windows)] {
    let warnings=native.sample(&mut snap,mode.page==5);
    win.update(&mut snap,tick,scan,mode);
    snap.warnings.extend(warnings);
   }
   #[cfg(not(windows))] {snap.warnings=vec!["Windows-specifikke målinger er ikke tilgængelige på dette system.".into()];}
   snap.sampled_at=Some(Instant::now());
   if let Ok(mut slot)=latest.lock(){
    std::mem::swap(&mut slot.processes,&mut snap.processes);
    slot.sampled_at=snap.sampled_at;slot.cpu=snap.cpu;slot.ram=snap.ram;slot.used=snap.used;slot.capacity=snap.capacity;slot.logical=snap.logical;slot.cores=snap.cores;slot.cpu_name.clone_from(&snap.cpu_name);slot.gpus.clone_from(&snap.gpus);slot.disks.clone_from(&snap.disks);slot.nets.clone_from(&snap.nets);slot.hardware.clone_from(&snap.hardware);slot.services.clone_from(&snap.services);slot.users.clone_from(&snap.users);slot.startups.clone_from(&snap.startups);slot.disk=snap.disk;slot.net=snap.net;slot.net_mbps=snap.net_mbps;slot.warnings.clone_from(&snap.warnings);slot.aux_ready=snap.aux_ready;
   }else{break;}
   wake();
   refresh=false;scan=false;next=Instant::now()+Duration::from_millis(mode.interval_ms);
  }
  let request=if mode.paused{rx.recv().map_err(|_|RecvTimeoutError::Disconnected)}else{rx.recv_timeout(next.saturating_duration_since(Instant::now()))};
  match request {
   Ok(Request::Mode(new))=>{let page_changed=new.page!=mode.page;let faster=new.interval_ms<mode.interval_ms;let resumed=mode.paused&&!new.paused;mode=new;next=Instant::now()+Duration::from_millis(mode.interval_ms);if !mode.paused&&(page_changed||faster||resumed){refresh=true;}},
   Ok(Request::Scan)=>{scan=true;refresh=true;},
   Ok(Request::Action(a))=>{let result=perform(a);if tx.send(Event::Result(result)).is_err(){break;}wake();scan=true;refresh=true;},
   Err(RecvTimeoutError::Disconnected)=>break,Err(RecvTimeoutError::Timeout)=>{},
  }
 }
}
fn perform(a:Action)->String{
 #[cfg(windows)] {return win::action(a).unwrap_or_else(|e|format!("Fejl: {e}"));}
 #[cfg(not(windows))] {let _=a;"Handlinger kræver Windows.".into()}
}
#[cfg(windows)] mod win;

#[cfg(windows)] mod native;

#[cfg(windows)] mod pdh;
