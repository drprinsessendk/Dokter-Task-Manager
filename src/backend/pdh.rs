//! Native PDH counter queries; reusable aligned buffer.
use std::{ffi::c_void,ptr};
type H=*mut c_void;
#[repr(C)] struct Item { name:*const u16, status:u32, value:f64 }
#[link(name="pdh")] extern "system" {
 fn PdhOpenQueryW(source:*const u16,user:usize,query:*mut H)->u32;
 fn PdhAddEnglishCounterW(query:H,path:*const u16,user:usize,counter:*mut H)->u32;
 fn PdhCollectQueryData(query:H)->u32;
 fn PdhGetFormattedCounterArrayW(counter:H,format:u32,size:*mut u32,count:*mut u32,items:*mut Item)->u32;
 fn PdhCloseQuery(query:H)->u32;
}
pub struct Counters { q:H, c:[H;5], buf:Vec<u64> }
impl Counters {
 pub fn new()->Self{let mut me=Self{q:ptr::null_mut(),c:[ptr::null_mut();5],buf:vec![0;1024]};unsafe{if PdhOpenQueryW(ptr::null(),0,&mut me.q)==0{for (i,path) in [r"\GPU Engine(*)\Utilization Percentage",r"\PhysicalDisk(*)\% Disk Time",r"\Network Interface(*)\Bytes Received/sec",r"\Network Interface(*)\Bytes Sent/sec",r"\Network Interface(*)\Current Bandwidth"].iter().enumerate(){let w:Vec<u16>=path.encode_utf16().chain(Some(0)).collect();PdhAddEnglishCounterW(me.q,w.as_ptr(),0,&mut me.c[i]);}PdhCollectQueryData(me.q);}}me}
 pub fn collect(&mut self)->bool{!self.q.is_null()&&unsafe{PdhCollectQueryData(self.q)==0}}
 pub fn values(&mut self,i:usize)->Vec<(String,f64)>{if self.c[i].is_null(){return Vec::new();}let mut count=0;let mut size=(self.buf.len()*8) as u32;let mut r=unsafe{PdhGetFormattedCounterArrayW(self.c[i],0x200,&mut size,&mut count,self.buf.as_mut_ptr().cast())};if r==0x800007d2&&size<32*1024*1024{self.buf.resize((size as usize+7)/8,0);r=unsafe{PdhGetFormattedCounterArrayW(self.c[i],0x200,&mut size,&mut count,self.buf.as_mut_ptr().cast())};}if r!=0||count as usize*std::mem::size_of::<Item>()>self.buf.len()*8{return Vec::new();}unsafe{std::slice::from_raw_parts(self.buf.as_ptr().cast::<Item>(),count as usize).iter().filter_map(|x|{if x.status>1||x.name.is_null()||!x.value.is_finite(){return None;}let mut n=0;while n<32767&&*x.name.add(n)!=0{n+=1;}Some((String::from_utf16_lossy(std::slice::from_raw_parts(x.name,n)),x.value))}).collect()}}
}
impl Drop for Counters{fn drop(&mut self){if !self.q.is_null(){unsafe{PdhCloseQuery(self.q);}}}}
