//! Bounded local file reader. File ownership cannot escape into LFZ values.
// 文件和固定输入缓冲由 LineReader 独占，LFZ 回调接收解码后的行文本与从 1 开始的物理行号。
use std::{fs::{self,File},io::{self,BufRead,BufReader},sync::{Arc,atomic::{AtomicBool,Ordering}},time::Instant};
#[derive(Clone,Debug)]pub(crate) struct LineControl{pub(crate) deadline:Option<Instant>,pub(crate) cancel:Option<Arc<AtomicBool>>}
#[derive(Debug)]pub(crate) struct ReadLine{pub(crate) number:i64,pub(crate) text:String}
#[derive(Debug)]pub(crate) enum LineReadError{Cancelled,Deadline,TooLong{line:i64,limit:usize},InvalidUtf8{line:i64},NumberOverflow,NotRegular,Io{operation:String,message:String}}
#[cfg(test)]std::thread_local!{static FAULT:std::cell::Cell<Option<&'static str>>=const{std::cell::Cell::new(None)};static DROPS:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
fn injected(operation:&str)->Result<(),LineReadError>{#[cfg(test)]if FAULT.with(|f|f.get()==Some(operation)){return Err(LineReadError::Io{operation:operation.into(),message:"测试故障注入".into()});}let _=operation;Ok(())}
pub(crate) struct LineReader{reader:BufReader<File>,max:usize,last:i64}
fn os(operation:&str,error:io::Error)->LineReadError{LineReadError::Io{operation:operation.into(),message:error.to_string()}}
// native 读取只协作检查取消和绝对截止，系统同步 open/read 本身仍可能阻塞。
fn poll(c:&LineControl)->Result<(),LineReadError>{if c.cancel.as_ref().is_some_and(|t|t.load(Ordering::Acquire)){Err(LineReadError::Cancelled)}else if c.deadline.is_some_and(|d|Instant::now()>=d){Err(LineReadError::Deadline)}else{Ok(())}}
impl LineReader{
 // 打开前后都检查普通文件属性；这些检查保留 OS 竞态边界，不能替代权限沙箱。
 pub(crate) fn open(path:&str,max_line_bytes:usize,control:&LineControl)->Result<Self,LineReadError>{
  if !(1..=16777216).contains(&max_line_bytes)||path.contains('\0'){return Err(LineReadError::Io{operation:"请求校验".into(),message:"无效逐行读取请求".into()});}
  poll(control)?;injected("metadata")?;if !fs::metadata(path).map_err(|e|os("metadata",e))?.is_file(){return Err(LineReadError::NotRegular);}
  poll(control)?;injected("open")?;let file=File::open(path).map_err(|e|os("open",e))?;injected("handle_metadata")?;if !file.metadata().map_err(|e|os("metadata",e))?.is_file(){return Err(LineReadError::NotRegular);}
  Ok(Self{reader:BufReader::with_capacity(8192,file),max:max_line_bytes,last:0})
 }
 // 只在当前有界行内累积字节，LF 分隔；CR 仅在紧邻终止 LF 时剥离。
 pub(crate) fn next_line(&mut self,control:&LineControl)->Result<Option<ReadLine>,LineReadError>{
  let mut bytes=Vec::new();loop{
   poll(control)?;injected("read")?;let block=self.reader.fill_buf().map_err(|e|os("read",e))?;
   if block.is_empty(){if bytes.is_empty(){poll(control)?;return Ok(None);}break;}
   if self.last==i64::MAX{return Err(LineReadError::NumberOverflow);}
   let newline=block.iter().position(|b|*b==b'\n');let take=newline.unwrap_or(block.len());
   // 长度按 LF 前原始字节计算，先检查上限再复制，超长行不会交给回调。
   if take>self.max-bytes.len(){return Err(LineReadError::TooLong{line:self.last+1,limit:self.max});}
   if bytes.len()+take>bytes.capacity(){bytes.reserve_exact(take);}bytes.extend_from_slice(&block[..take]);#[cfg(test)]assert!(bytes.capacity()<=self.max);self.reader.consume(take+usize::from(newline.is_some()));
   if newline.is_some(){if bytes.last()==Some(&b'\r'){bytes.pop();}break;}
  }
  // 整行拼接完成后严格解码 UTF-8，跨缓冲区的多字节字符在这里统一判断。
  let number=self.last.checked_add(1).ok_or(LineReadError::NumberOverflow)?;let text=String::from_utf8(bytes).map_err(|_|LineReadError::InvalidUtf8{line:number})?;
  poll(control)?;self.last=number;Ok(Some(ReadLine{number,text}))
 }
 // 消费 owner 并走标准库析构关闭文件；该接口没有 OS close 错误回传值。
 pub(crate) fn finish(self){drop(self);}
}
#[cfg(test)]mod tests{
 use super::*;use std::{path::PathBuf,sync::atomic::AtomicU64};
 static NEXT:AtomicU64=AtomicU64::new(0);
 fn control()->LineControl{LineControl{deadline:None,cancel:None}}
 fn file(bytes:&[u8])->PathBuf{let dir=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Temp/T19-tooling/unit");fs::create_dir_all(&dir).unwrap();let path=dir.join(format!("{}-{}.txt",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));fs::write(&path,bytes).unwrap();path}
 fn read(bytes:&[u8],max:usize)->Result<Vec<String>,LineReadError>{let path=file(bytes);let mut reader=LineReader::open(path.to_str().unwrap(),max,&control())?;let mut lines=vec![];while let Some(line)=reader.next_line(&control())?{assert_eq!(line.number,lines.len()as i64+1);lines.push(line.text);}reader.finish();Ok(lines)}
 #[test]fn lf_crlf_eof_bom_nul_and_empty(){for (raw,expected) in [(&b""[..],vec![]),(&b"a"[..],vec!["a"]),(&b"a\n"[..],vec!["a"]),(&b"\n\n"[..],vec!["",""]),(&b"a\r\nb\r"[..],vec!["a","b\r"]),(&b"\xef\xbb\xbf\0\n"[..],vec!["\u{feff}\0"]) ]{assert_eq!(read(raw,10).unwrap(),expected);}}
 #[test]fn limits_count_raw_cr_and_utf8_crosses_blocks(){assert!(read(b"a\r\n",2).is_ok());assert!(matches!(read(b"a\r\n",1),Err(LineReadError::TooLong{line:1,limit:1})));let mut raw=vec![b'x';8191];raw.extend_from_slice("🙂\n".as_bytes());assert_eq!(read(&raw,8195).unwrap()[0].len(),8195);assert!(matches!(read(&raw,8194),Err(LineReadError::TooLong{..})));let mut invalid=vec![b'a';8191];invalid.extend_from_slice(&[240,159,255,b'\n']);assert!(matches!(read(&invalid,9000),Err(LineReadError::InvalidUtf8{line:1})));let raw=vec![b'x';16777216];assert_eq!(read(&raw,16777216).unwrap()[0].len(),16777216);}
 #[test]fn early_finish_does_not_decode_tail_and_overflow_only_if_line_exists(){let path=file(b"ok\n\xff\n");let mut r=LineReader::open(path.to_str().unwrap(),2,&control()).unwrap();assert_eq!(r.next_line(&control()).unwrap().unwrap().text,"ok");r.finish();let p=file(b"a");let mut r=LineReader::open(p.to_str().unwrap(),1,&control()).unwrap();r.last=i64::MAX-1;assert_eq!(r.next_line(&control()).unwrap().unwrap().number,i64::MAX);assert!(r.next_line(&control()).unwrap().is_none());let p=file(b"\n");let mut r=LineReader::open(p.to_str().unwrap(),1,&control()).unwrap();r.last=i64::MAX;assert!(matches!(r.next_line(&control()),Err(LineReadError::NumberOverflow)));}
 #[test]fn request_regular_file_and_native_controls(){assert!(matches!(LineReader::open("x",0,&control()),Err(LineReadError::Io{operation,..})if operation=="请求校验"));assert!(matches!(LineReader::open("a\0b",1,&control()),Err(LineReadError::Io{..})));let dir=PathBuf::from(env!("CARGO_MANIFEST_DIR"));assert!(matches!(LineReader::open(dir.to_str().unwrap(),1,&control()),Err(LineReadError::NotRegular)));let token=Arc::new(AtomicBool::new(true));let c=LineControl{cancel:Some(token),deadline:Some(Instant::now())};assert!(matches!(LineReader::open("missing",1,&c),Err(LineReadError::Cancelled)));let c=LineControl{cancel:None,deadline:Some(Instant::now())};assert!(matches!(LineReader::open("missing",1,&c),Err(LineReadError::Deadline)));}
 #[cfg(windows)]fn exclusive(path:&std::path::Path)->io::Result<File>{use std::os::windows::fs::OpenOptionsExt;fs::OpenOptions::new().read(true).share_mode(0).open(path)}
 #[cfg(windows)]#[test]fn live_file_negative_probe_then_finish_and_error_drop_release(){let p=file(b"abc\n");{let mut r=LineReader::open(p.to_str().unwrap(),2,&control()).unwrap();assert_eq!(exclusive(&p).unwrap_err().raw_os_error(),Some(32));assert!(matches!(r.next_line(&control()),Err(LineReadError::TooLong{..})));r.finish();}drop(exclusive(&p).unwrap());{let r=LineReader::open(p.to_str().unwrap(),4,&control()).unwrap();assert_eq!(exclusive(&p).unwrap_err().raw_os_error(),Some(32));drop(r);}drop(exclusive(&p).unwrap());}
 #[cfg(windows)]#[test]fn callback_live_and_global_cancel_close_before_host_exit(){let p=file(b"one\ntwo\n");let marker=file(b"");let token=Arc::new(AtomicBool::new(false));let t=token.clone();let source=format!("forEachLine((line,n)=>{{writeFile({:?},\"ready\")\nwhile true {{}}\ntrue}},100,{:?})",marker.to_str().unwrap().replace('\\',"/"),p.to_str().unwrap().replace('\\',"/"));let worker=std::thread::spawn(move||{crate::evaluator::on_eval_stack(||{let program=crate::parser::parse(&crate::lexer::lex(&source,0).unwrap()).unwrap();let traced=crate::evaluator::eval_module_traced_on_thread_with_args_and_limits(&program,&[],crate::evaluator::EvalLimits{cancel:Some(t),deadline:Some(Instant::now()+std::time::Duration::from_secs(5)),max_steps:None});matches!(traced.result,Err(ref e)if matches!(**e,crate::error::LzError::ExecutionLimit{reason:crate::error::ExecutionLimitReason::Cancelled,..}))})});let until=Instant::now()+std::time::Duration::from_secs(3);while fs::read(&marker).unwrap().is_empty()&&Instant::now()<until{std::thread::sleep(std::time::Duration::from_millis(2));}let entered=!fs::read(&marker).unwrap().is_empty();let probe=exclusive(&p);token.store(true,Ordering::Release);assert!(worker.join().unwrap());assert!(entered);assert_eq!(probe.unwrap_err().raw_os_error(),Some(32));drop(exclusive(&p).unwrap());}
 #[cfg(windows)]#[test]fn warmed_reader_handle_count_plateaus(){#[link(name="kernel32")]unsafe extern "system"{fn GetCurrentProcess()->*mut std::ffi::c_void;fn GetProcessHandleCount(p:*mut std::ffi::c_void,n:*mut u32)->i32;}fn count()->u32{unsafe{let mut n=0;assert_ne!(GetProcessHandleCount(GetCurrentProcess(),&mut n),0);n}}let p=file(b"x\n");for _ in 0..50{LineReader::open(p.to_str().unwrap(),1,&control()).unwrap().finish();}let before=count();for _ in 0..1000{let mut r=LineReader::open(p.to_str().unwrap(),1,&control()).unwrap();assert!(r.next_line(&control()).unwrap().is_some());r.finish();}let after=count();assert!(after<=before+8,"before={before} after={after}");drop(exclusive(&p).unwrap());}
}

#[cfg(test)]impl Drop for LineReader{fn drop(&mut self){DROPS.with(|n|n.set(n.get()+1));}}
#[cfg(all(test,windows))]mod resource_spy_tests{use super::*;use std::os::windows::fs::OpenOptionsExt;
fn exclusive(path:&str){drop(fs::OpenOptions::new().read(true).share_mode(0).open(path).unwrap());}
#[test]fn injected_metadata_open_handle_metadata_read_release_real_file(){let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Temp/T19-tooling/injected.txt");fs::write(&path,b"x\n").unwrap();let path=path.to_str().unwrap();for op in ["metadata","open","handle_metadata","read"]{let before=DROPS.with(|n|n.get());FAULT.with(|f|f.set(Some(op)));let result=(||{let mut r=LineReader::open(path,1,&LineControl{deadline:None,cancel:None})?;r.next_line(&LineControl{deadline:None,cancel:None})})();FAULT.with(|f|f.set(None));assert!(matches!(result,Err(LineReadError::Io{operation,message})if operation==op&&message=="测试故障注入"));assert_eq!(DROPS.with(|n|n.get())-before,usize::from(op=="read"));exclusive(path);}}
#[test]fn evaluator_outcomes_drop_spy_before_return_in_same_host(){crate::evaluator::on_eval_stack(||{let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Temp/T19-tooling/spy.txt");for (callback,raw) in [("(l,n)=>true",&b"x\n"[..]),("(l,n)=>false",&b"x\n"[..]),("(l,n)=>1",&b"x\n"[..]),("(l,n)=>1/0",&b"x\n"[..]),("(l,n)=>true",&b"\xff\n"[..]),("(l,n)=>{while true {}\ntrue}",&b"x\n"[..])]{fs::write(&path,raw).unwrap();let source=format!("forEachLine({callback},100,{:?})",path.to_str().unwrap().replace('\\',"/"));let program=crate::parser::parse(&crate::lexer::lex(&source,0).unwrap()).unwrap();let before=DROPS.with(|n|n.get());let traced=crate::evaluator::eval_module_traced_on_thread_with_args_and_limits(&program,&[],crate::evaluator::EvalLimits{max_steps:Some(1000),..Default::default()});assert_eq!(DROPS.with(|n|n.get())-before,1,"{callback}: {:?}",traced.result);exclusive(path.to_str().unwrap());}});}
}
#[cfg(all(test,windows))]mod final_close_paths{use super::*;use std::os::windows::fs::OpenOptionsExt;
fn probe(path:&std::path::Path){drop(fs::OpenOptions::new().read(true).share_mode(0).open(path).unwrap());}
#[test]fn eof_utf8_toolong_deadline_close_with_living_host(){let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Temp/T19-tooling/final-close-paths.txt");for (raw,kind) in [(&b"a\n"[..],"eof"),(&b"\xff\n"[..],"utf8"),(&b"abc\n"[..],"long"),(&b"a\n"[..],"deadline")]{fs::write(&path,raw).unwrap();let c=LineControl{deadline:None,cancel:None};let mut r=LineReader::open(path.to_str().unwrap(),2,&c).unwrap();assert_eq!(fs::OpenOptions::new().read(true).share_mode(0).open(&path).unwrap_err().raw_os_error(),Some(32));if kind=="eof"{assert!(r.next_line(&c).unwrap().is_some());assert!(r.next_line(&c).unwrap().is_none());}else{let c=if kind=="deadline"{LineControl{deadline:Some(Instant::now()),cancel:None}}else{c};let error=r.next_line(&c).unwrap_err();assert!(match kind{"utf8"=>matches!(error,LineReadError::InvalidUtf8{..}),"long"=>matches!(error,LineReadError::TooLong{..}),"deadline"=>matches!(error,LineReadError::Deadline),_=>false});}r.finish();probe(&path);}}
#[test]fn outer_attempt_has_already_released_file_in_same_host(){crate::evaluator::on_eval_stack(||{let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Temp/T19-tooling/outer-attempt.txt");fs::write(&path,b"x\n").unwrap();let source=format!("attempt(()=>forEachLine((l,n)=>1/0,10,{:?}))",path.to_str().unwrap().replace('\\',"/"));let p=crate::parser::parse(&crate::lexer::lex(&source,0).unwrap()).unwrap();let before=DROPS.with(|n|n.get());let traced=crate::evaluator::eval_module_traced_on_thread(&p);assert!(traced.result.is_ok());assert_eq!(DROPS.with(|n|n.get())-before,1);probe(&path);});}
}
