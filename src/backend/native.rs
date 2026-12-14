//! CPU/RAM sampler: documented Windows APIs, no sysinfo or WMI polling.
use crate::model::{ProcRow, Snapshot};
use std::{collections::HashMap, ffi::c_void, mem::{size_of, zeroed}, time::Instant};
use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};

type Handle = *mut c_void;
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct FileTime { low: u32, high: u32 }
impl FileTime { fn ticks(self) -> u64 { (u64::from(self.high) << 32) | u64::from(self.low) } }
#[repr(C)]
struct MemoryStatus { length:u32, load:u32, total:u64, available:u64, page_total:u64, page_available:u64, virtual_total:u64, virtual_available:u64, extended:u64 }
#[link(name="kernel32")]
extern "system" {
    fn GetSystemTimes(idle:*mut FileTime,kernel:*mut FileTime,user:*mut FileTime)->i32;
    fn GlobalMemoryStatusEx(status:*mut MemoryStatus)->i32;
    fn GetActiveProcessorCount(group:u16)->u32;
    fn GetActiveProcessorGroupCount()->u16;

    fn OpenProcess(access:u32,inherit:i32,pid:u32)->Handle;
    fn CloseHandle(h:Handle)->i32;
    fn GetProcessTimes(h:Handle,created:*mut FileTime,exited:*mut FileTime,kernel:*mut FileTime,user:*mut FileTime)->i32;
    fn QueryFullProcessImageNameW(h:Handle,flags:u32,path:*mut u16,len:*mut u32)->i32;

    fn TerminateProcess(h:Handle,exit_code:u32)->i32;
    fn SetPriorityClass(h:Handle,priority:u32)->i32;
    fn SetProcessAffinityMask(h:Handle,mask:usize)->i32;

}
struct Owned(Handle);
impl Drop for Owned { fn drop(&mut self){unsafe {CloseHandle(self.0);}} }
fn open(pid:u32, access:u32)->Option<Owned>{let h=unsafe{OpenProcess(access,0,pid)};if h.is_null(){None}else{Some(Owned(h))}}
fn times(h:Handle)->Option<(u64,u64)>{let (mut c,mut e,mut k,mut u)=(FileTime::default(),FileTime::default(),FileTime::default(),FileTime::default());if unsafe{GetProcessTimes(h,&mut c,&mut e,&mut k,&mut u)}==0{None}else{Some((c.ticks(),k.ticks().saturating_add(u.ticks())))}}
fn system_times()->Option<(u64,u64)>{let (mut i,mut k,mut u)=(FileTime::default(),FileTime::default(),FileTime::default());if unsafe{GetSystemTimes(&mut i,&mut k,&mut u)}==0{None}else{Some((i.ticks(),k.ticks().saturating_add(u.ticks())))}}
fn cpu_delta(old:(u64,u64),new:(u64,u64))->Option<f32>{let total=new.1.checked_sub(old.1)?;let idle=new.0.checked_sub(old.0)?;if total==0||idle>total{None}else{Some((100.0*(total-idle) as f64/total as f64) as f32)}}
fn process_delta(old:u64,new:u64,seconds:f64,logical:usize)->Option<f32>{if seconds<0.05||logical==0{return None;}let diff=new.checked_sub(old)?;Some((100.0*diff as f64/(10_000_000.0*seconds*logical as f64)).clamp(0.0,100.0) as f32)}
// CPU time and system capacity are measured over the same sampling window.
fn process_delta_ticks(old:u64,new:u64,capacity_ticks:u64)->Option<f32>{
 if capacity_ticks==0{return None;}
 Some((100.0*new.checked_sub(old)? as f64/capacity_ticks as f64).clamp(0.0,100.0) as f32)
}
fn private_working_set(v:i64)->Option<u64>{u64::try_from(v).ok()}

fn image_path(h:Handle,buf:&mut [u16])->String{let mut n=buf.len() as u32;if unsafe{QueryFullProcessImageNameW(h,0,buf.as_mut_ptr(),&mut n)}==0{String::new()}else{String::from_utf16_lossy(&buf[..n as usize])}}

struct Previous { started:u64,total:u64,at:Instant,path:String,path_retry:Instant }
// x64 SYSTEM_PROCESS_INFORMATION fixed header (Windows 10/11).
#[repr(C)]
struct Spi { next:u32, threads:u32, working_private:i64, hard_faults:u32, high_threads:u32, cycle:u64, created:i64, user:i64, kernel:i64, name_len:u16, name_max:u16, name_ptr:*const u16, base_priority:i32, pid:usize, parent:usize, handles:u32, session:u32, key:usize, peak_virtual:usize, virtual_size:usize, faults:u32, peak_ws:usize, ws:usize, paged_peak:usize, paged:usize, nonpaged_peak:usize, nonpaged:usize, pagefile:usize, pagefile_peak:usize, private_bytes:usize, io:[i64;6] }
#[link(name="ntdll")] extern "system" {fn NtQuerySystemInformation(class:u32,buf:*mut c_void,len:u32,needed:*mut u32)->i32;}
pub struct NativeSampler { raw:Vec<u64>, prev_system:Option<(u64,u64)>, previous:HashMap<u32,Previous>, next:HashMap<u32,Previous>, path_buffer:Vec<u16>, groups:u16 }
impl NativeSampler {
 pub fn new()->Self{Self{raw:vec![0;131072],prev_system:None,previous:HashMap::new(),next:HashMap::new(),path_buffer:vec![0;32768],groups:unsafe{GetActiveProcessorGroupCount()}}}
 pub fn sample(&mut self,s:&mut Snapshot,details:bool)->Vec<String>{
  let mut warnings=Vec::new();
  s.logical=unsafe{GetActiveProcessorCount(0xffff)} as usize;
  if s.cpu_name.is_empty(){s.cpu_name=RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0").and_then(|k|k.get_value::<String,_>("ProcessorNameString")).unwrap_or_else(|_|"Processor".into()).trim().to_owned();}
  let t=system_times();let capacity_ticks=if self.groups==1{self.prev_system.zip(t).and_then(|(a,b)|b.1.checked_sub(a.1)).filter(|&v|v>0)}else{None};s.cpu=if self.groups==1{self.prev_system.zip(t).and_then(|(a,b)|cpu_delta(a,b))}else{warnings.push("Samlet CPU-måling understøtter kun én processorgruppe (op til 64 logiske CPU'er).".into());None};self.prev_system=t;
  if t.is_none(){warnings.push("GetSystemTimes kunne ikke læses.".into());}
  let mut status:MemoryStatus=unsafe{zeroed()};status.length=size_of::<MemoryStatus>() as u32;
  if unsafe{GlobalMemoryStatusEx(&mut status)}!=0&&status.total>0{s.capacity=status.total;s.used=status.total.saturating_sub(status.available);s.ram=Some(100.0*s.used as f32/s.capacity as f32);}else{s.capacity=0;s.used=0;s.ram=None;warnings.push("GlobalMemoryStatusEx kunne ikke læses.".into());}
  let mut needed=0u32;
  let status=loop {let r=unsafe{NtQuerySystemInformation(5,self.raw.as_mut_ptr().cast(),(self.raw.len()*8) as u32,&mut needed)};if r as u32==0xc0000004 {let size=(needed as usize).max(self.raw.len()*16);if size>64*1024*1024{break r;}self.raw.resize((size+7)/8,0);}else{break r;}};
  if status<0 {warnings.push(format!("NtQuerySystemInformation: 0x{:08x}",status as u32));s.processes.clear();self.previous.clear();return warnings;}
  let bytes=(needed as usize).min(self.raw.len()*8);let base=self.raw.as_ptr() as usize;let now=Instant::now();let mut offset=0usize;
  // Reuse the strings in the back buffer where possible, and use cached paths.
  self.next.clear();let mut index=0;
  while offset+size_of::<Spi>()<=bytes {
   let x=unsafe{&*((base+offset) as *const Spi)};let pid=x.pid as u32;
   if pid!=0 {
    let name_addr=x.name_ptr as usize;let len=x.name_len as usize;
    let valid_name=len>0&&len%2==0&&name_addr>=base&&name_addr%2==0&&name_addr.checked_add(len).map_or(false,|v|v<=base+bytes);
    let started=x.created.max(0) as u64;let total=x.kernel.max(0) as u64+x.user.max(0) as u64;
    let old=self.previous.remove(&pid).filter(|p|p.started==started);
    let cpu=old.as_ref().and_then(|v|{if let Some(ticks)=capacity_ticks{process_delta_ticks(v.total,total,ticks)}else{process_delta(v.total,total,now.duration_since(v.at).as_secs_f64(),s.logical)}});
    let (path,retry)=match old{Some(v) if !v.path.is_empty()||now.duration_since(v.path_retry).as_secs()<30=>(v.path,v.path_retry),_=>(open(pid,0x1000).map(|h|image_path(h.0,&mut self.path_buffer)).unwrap_or_default(),now)};
    if index==s.processes.len(){s.processes.push(ProcRow::default());}
    let row=&mut s.processes[index];row.pid=pid;row.name.clear();if valid_name{let units=unsafe{std::slice::from_raw_parts(x.name_ptr,len/2)};let end=if units.len()>=4&&units[units.len()-4..].iter().map(|&c|if c>=65&&c<=90{c+32}else{c}).eq([46,101,120,101]){units.len()-4}else{units.len()};row.name.extend(char::decode_utf16(units[..end].iter().copied()).map(|x|x.unwrap_or(char::REPLACEMENT_CHARACTER)));}else{row.name.push_str(if pid==4{"System"}else{"Ukendt"});}row.path.clone_from(&path);row.cpu=cpu.unwrap_or_default();row.cpu_ready=cpu.is_some();row.ram=x.ws as u64;row.ram_ready=true;row.private_ws=private_working_set(x.working_private);row.total=total as f64/10_000_000.;row.started=started;row.threads=x.threads;row.session=x.session;row.handles=x.handles;row.private_bytes=x.private_bytes as u64;row.title.clear();row.priority.clear();if details{row.priority.push_str(match x.base_priority{0..=4=>"Lav",5..=7=>"Under normal",8..=9=>"Normal",10..=12=>"Over normal",13..=15=>"Høj",16..=31=>"Realtid",_=>"—"});}index+=1;
    self.next.insert(pid,Previous{started,total,at:now,path,path_retry:retry});
   }
   if x.next==0{break;}let step=x.next as usize;if step<size_of::<Spi>()||step%8!=0||offset+step>=bytes{warnings.push("Ugyldig processtruktur".into());break;}offset+=step;
  }
  s.processes.truncate(index);
  std::mem::swap(&mut self.previous,&mut self.next);self.next.clear();warnings
 }
}
// Check the creation time on the same handle used for the operation (PID reuse).
fn checked(p:&ProcRow,access:u32)->Result<Owned,String>{if p.pid<=4||p.pid==std::process::id()||p.started==0{return Err("Beskyttet eller ikke verificerbar proces".into());}let h=open(p.pid,access|0x1000).ok_or_else(||std::io::Error::last_os_error().to_string())?;if times(h.0).map(|t|t.0)!=Some(p.started){return Err("PID er ændret – vælg processen igen".into());}Ok(h)}
pub fn verify(p:&ProcRow)->Result<(),String>{checked(p,0).map(|_|())}
pub fn kill(p:&ProcRow)->Result<(),String>{let h=checked(p,1)?;if unsafe{TerminateProcess(h.0,1)}==0{Err(std::io::Error::last_os_error().to_string())}else{Ok(())}}
pub fn set_priority(p:&ProcRow,v:u32)->Result<(),String>{let h=checked(p,0x0200)?;if unsafe{SetPriorityClass(h.0,v)}==0{Err(std::io::Error::last_os_error().to_string())}else{Ok(())}}
pub fn set_affinity(p:&ProcRow,v:usize)->Result<(),String>{if v==0{return Err("Vælg mindst én CPU".into());}let h=checked(p,0x0200)?;if unsafe{SetProcessAffinityMask(h.0,v)}==0{Err(std::io::Error::last_os_error().to_string())}else{Ok(())}}
#[cfg(test)] mod tests {use super::*;#[test] fn system_delta(){assert_eq!(cpu_delta((100,200),(150,300)),Some(50.0));assert_eq!(cpu_delta((100,200),(100,200)),None);assert_eq!(cpu_delta((100,200),(99,300)),None);}#[test] fn process_delta_normalized(){assert_eq!(process_delta(0,10_000_000,1.0,4),Some(25.0));assert_eq!(process_delta(20,10,1.0,4),None);}#[test] fn aligned_cpu_delta(){assert_eq!(process_delta_ticks(10,30,80),Some(25.));assert_eq!(process_delta_ticks(30,10,80),None);assert_eq!(process_delta_ticks(10,30,0),None);}#[test] fn private_ram_is_not_commit_or_total(){assert_eq!(private_working_set(0),Some(0));assert_eq!(private_working_set(11*1048576),Some(11*1048576));assert_eq!(private_working_set(-1),None);let p=ProcRow{ram:38*1048576,ram_ready:true,private_ws:Some(11*1048576),private_bytes:90*1048576,..Default::default()};assert_eq!(p.displayed_ram(true),Some(11*1048576));assert_eq!(p.displayed_ram(false),Some(38*1048576));}#[test] fn win64_layout(){if cfg!(target_pointer_width="64"){assert_eq!(size_of::<Spi>(),256);assert_eq!(size_of::<MemoryStatus>(),64);}}}
