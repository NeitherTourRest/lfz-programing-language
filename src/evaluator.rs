//! 树遍历求值器（P3.7 核心）：表达式 / 语句 / 控制流 / 函数与闭包 / 调用。
//!
//! 单一事实源（只读消费，不偏离）：
//! - `docs/spec/semantics.md` §4（求值语义总纲）、§3.6（`; … ;` 调试范围/写入日志）、§3.7（显示）、
//!   §4.2（类型化运算符 / 无隐式转换）、§4.5.1（求值序 B1）、§4.5.2（A1 引用语义）、
//!   §4.5.3（A2 cell 捕获）、§4.5.4（`for` 快照 / 键序 B2/B3）、§4.5.5（调用帧）、
//!   §4.5.6（IEEE 比较）、§4.5.7（`int`/`float` 精确比较）、§4.5.8（struct 平拷贝）、
//!   §4.5.9（A5/A6）、§4.5.10（`assert`/`check`/`fail`）、§4.5.11（字符串不可变）。
//! - `docs/spec/interface-contract.md` §10.2（`Span`）、§10.3（帧 / 调用点 span）、
//!   §10.5 / §31（作用域标签、`BindingKind`、写入日志）、§10.6（管道脱糖为 `Call`）、
//!   §10.7（内置 ABI）、§10.8（`R<T>`）。
//!
//! # 名字解析策略：**运行时查名**（本实现的显式选择与理由）
//!
//! AST 保留标识符文本，求值时沿作用域链解析名字，再访问所属环境中的槽位。
//! 普通作用域、闭包捕获和模块顶层采用下面统一的查找优先级。
//! 槽号属于各自环境，环境之间通过显式父链或捕获 cell 关联。
//! 这使函数体在不同调用帧中仍按相同的词法规则解析局部与自由变量。
//! 模块与 REPL 的定义来源由 home 编号和来源侧表关联。
//!
//! [`Env`] 提供下列槽位操作和查找规则：
//!
//! - 每个作用域多一张 `名字 → 槽位下标` 表（`define_named` / `local_index` /
//!   `get_local` / `set_local` / `capture_local`）；求值器**沿词法链内→外**按名字查
//!   所属作用域，然后**直读该作用域槽位**（不走「按绝对槽位沿链走」，避免不同作用域
//!   `first_slot` 区间重叠带来的歧义）。
//! - 查名顺序：**调用帧 / 块作用域（不含模块顶层）→ 捕获 cell → 模块顶层（globals）**。
//!   故局部遮蔽捕获、捕获遮蔽全局（§4.5.0 词法作用域）。
//! - **模块顶层不参与 cell 捕获**（§4.5.3）：闭包只捕获「非顶层」的具名绑定；顶层绑定
//!   经共享 `globals` 直接访问。
//! - **A2**：创建闭包时对该链上每个（未捕获）具名局部调用 `Env::capture_local`，
//!   把槽位**原地升级**为共享 `Cell`（`Rc<RefCell<Value>>`），并把 `(名字, cell)` 存入
//!   闭包载荷；闭包体与定义作用域共享同一 cell（外部改对闭包可见、闭包改对外部可见）。
//! - **循环每轮独立 cell**：`for` 每次迭代新建子作用域并绑定迭代变量；块体亦新建子作用域；
//!   故当轮闭包捕获的是**当轮**的 cell，互不影响（§4.5.3）。
//! - **递归**：命名 `fn` 先以 `nil` 预绑定其名（占位）→ 创建闭包（捕获含自身名的 cell）→
//!   再写回闭包值，使函数体内可查到自己（自引用经 cell 成立）。
//!
//! # P3.8 语义定稿（本节已落地）
//!
//! - §4.5 确定性八项：B1 求值序、B2 `for` 快照、B3 键字节序、B4 递归/深结构上限、B6 IEEE、
//!   B7 平拷贝、B13 `int→float` 加宽（唯一入口 [`Value::as_f64`]）。
//! - A4：`check` 非致命（stderr 一行 + 返回 `false` + 继续）；`assert` / `fail` 致命。
//! - A5 / A6：struct 数据面排除方法字段；`==` / `!=` 复用 [`Value::deep_eq_bounded`]（环安全 + 精确比较）。
//! - `RecursionError`（[`RECURSION_LIMIT`] = 10000；调用帧与深结构两条路径）。
//! - `; … ;`（[`StmtKind::DebugScope`]）：Region/Barrier 追踪；写入按
//!   `<file>.(<scope>).<name>: <value>` 渲染，闭合时写 **stdout**（`--json` 下 stderr）。
//!   旧可见链 [`render_dump`] 仅保留为测试辅助，不是生产打印路径。
//! - traceback：[`eval_module_traced`] 按 §10.3 N1 组装帧栈（自最外层→最内层）。
//!
//! # 求值线程（栈深）
//!
//! 树遍历器实现 10000 层递归所需栈远超主线程默认值，故 [`eval_module_traced`] 在
//! **专用大栈线程**（[`EVAL_STACK_SIZE`]）上求值，结果经 [`Transfer`] 在 `join` 边界移交。
//!
//! # 管道
//!
//! `syntax.md` §4.3 / 契约 §10.6：管道在 **parser 阶段脱糖**为普通 `Call`（`ast.rs` 无 `Pipe`
//! 节点）。故求值器不存在管道分支——它只看到 `Call`，data-last 注入已由 parser 完成。

use crate::ast::{
    AssignOp, BinaryOp, Block, Body, CaseValueKind, ElseBranch, Expr, ExprKind, FnDecl, IfExpr, InterpString,
    NamedArg, PipeInjection, RecordBinding, RecordType, LogicalOp, Lvalue, LvalueBase, LvalueSeg, LvalueSegKind,
    Program, Stmt, StmtKind, StrPart, StructDecl, StructLit, StructMember, SwitchArm, UnaryOp,
};
use crate::builtins;
use crate::env::{BindingKind, Env, ScopeChain};
use crate::error::{
    div_zero, field as field_error, field_enum, index as index_error, name as name_error,
    overflow, recursion, type_error, value as value_error, LzError, OverflowMsg, R, TraceFrame,
    TypeMsg, ValueMsg,
};
use crate::source::{ModuleId, SourceMap};
use crate::span::Span;
use crate::value::{CapturedVar, Closure, StructObj, UserFn, Value};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

// ===========================================================================
// 公开常量 / 结果
// ===========================================================================

/// 求值帧与深结构处理的**递归深度上限**（§4.5.5：默认 10000；超过 → `RecursionError`）。
pub const RECURSION_LIMIT: u32 = 10_000;

/// 模块顶层帧的 `func_id`（traceback 显示名恒为 `<module>`，§10.3 / §8.4）。
const MODULE_FUNC_ID: u32 = 0;

/// 求值专用线程的栈大小（§4.5.5）。
///
/// 树遍历器实现 10000 层递归需要远超主线程默认栈（Windows 常见 1–8 MiB）的空间，
/// 故求值在**专用大栈线程**上进行（见 [`eval_module_traced`]）。
const EVAL_STACK_SIZE: usize = 256 * 1024 * 1024;

/// 跨线程移交载荷：`join` 提供 happens-before，移交前后**同一时刻只有一个线程**访问其内容，
/// 故不存在数据竞争（`Rc` 的非原子计数不会被并发触碰）。
struct Transfer<T>(T);

// SAFETY: `Transfer` 仅在 `std::thread::scope` 的 `join` 边界处移交：生产线程在返回前不再
// 访问该值，消费线程在 `join` 返回后才访问；`join` 建立 happens-before，二者不并发。
unsafe impl<T> Send for Transfer<T> {}

/// 带 traceback 的求值结果（§10.3 / §8.2）。
///
/// 错误模型 `LzError`（`error.rs`，只读）**不携带**帧栈字段，故帧栈由本结构在**错误发生时**
/// 自最外层→最内层带出，供 CLI / tooling 组装 `Traceback (most recent call last):` 输出。
struct RunOrigins {
    sources: Rc<crate::source::SourceMap>,
    frame_sources: Vec<crate::source::SourceId>,
    error_source: Option<crate::source::SourceId>,
}

// 运行结果和来源、回收诊断一起交宿主处理，成功值也需要通过资源诊断门禁。
pub struct TracedRun {
    origins: Option<RunOrigins>,
    host_diagnostics: Vec<String>,
    http_diagnostics: Vec<String>,
    /// 求值结果（最后一条语句的值；出错则为 `Err`）。
    pub result: R<Value>,
    /// 帧栈，**最外层 → 最内层**（§10.3）：首帧恒为模块帧 `<module>`，末帧为出错点所在帧。
    pub frames: Vec<TraceFrame>,
    /// `func_id → 函数名`：索引 0 = 模块；`Some(名)` = 命名函数；`None` = 匿名 `<fn>`。
    func_names: Vec<Option<Rc<str>>>,
}

impl TracedRun {
    pub fn host_diagnostics(&self)->&[String]{&self.host_diagnostics}
    pub fn http_diagnostics(&self)->&[String]{&self.http_diagnostics}
    /// 按§19完整校验后原子替换来源sidecar；旧求值入口不自动附加。
    pub fn attach_origins(
        &mut self,
        sources: Rc<crate::source::SourceMap>,
        frame_sources: Vec<crate::source::SourceId>,
        error_source: Option<crate::source::SourceId>,
    ) -> Result<(), crate::source::SourceMetadataError> {
        use crate::source::SourceMetadataError as E;
        if frame_sources.len() != self.frames.len() {
            return Err(E::FrameCount { expected: self.frames.len(), actual: frame_sources.len() });
        }
        for &id in &frame_sources {
            if sources.get(id).is_none() { return Err(E::UnknownSource { id }); }
        }
        match (&self.result, error_source) {
            (Ok(_), Some(_)) => return Err(E::UnexpectedErrorSource),
            (Err(_), None) => return Err(E::MissingErrorSource),
            _ => {}
        }
        if let Some(id) = error_source {
            if sources.get(id).is_none() { return Err(E::UnknownSource { id }); }
        }
        self.origins = Some(RunOrigins { sources, frame_sources, error_source });
        Ok(())
    }

    /// 实际帧下标的来源；宿主修改帧数后不猜测或回退来源。
    pub fn frame_source(&self, index: usize) -> Option<&crate::source::SourceRecord> {
        let origins = self.origins.as_ref()?;
        if self.frames.len() != origins.frame_sources.len() { return None; }
        self.frames.get(index)?;
        origins.sources.get(*origins.frame_sources.get(index)?)
    }

    pub fn error_source(&self) -> Option<&crate::source::SourceRecord> {
        if self.result.is_ok() { return None; }
        let origins = self.origins.as_ref()?;
        origins.sources.get(origins.error_source?)
    }

    /// 该帧在 traceback 中的**显示名**（§8.4）：`<module>` / 函数名 / `<fn>`。
    #[must_use]
    pub fn frame_name(&self, frame: &TraceFrame) -> Rc<str> {
        if frame.func_id == MODULE_FUNC_ID {
            return Rc::from("<module>");
        }
        match self.func_names.get(frame.func_id as usize) {
            Some(Some(n)) => Rc::clone(n),
            _ => Rc::from("<fn>"),
        }
    }
}

#[derive(Debug)]
pub enum GraphExecutionError { InvalidGraph { reason: String }, Origins(crate::source::SourceMetadataError) }
impl std::fmt::Display for GraphExecutionError {
 fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::InvalidGraph{reason}=>write!(f,"{reason}"),Self::Origins(e)=>write!(f,"来源元数据不一致：{e:?}")}}
}
impl std::error::Error for GraphExecutionError {}
fn invalid_graph(reason:&str)->GraphExecutionError{GraphExecutionError::InvalidGraph{reason:reason.into()}}

/// 顶层声明收集（DebugScope.body 透明；普通块不递归）；与 modules.local 成对。
fn collect_decls<'a>(stmts: &'a [Stmt], out: &mut HashSet<&'a str>) {
    for stmt in stmts {
        match &stmt.node {
            StmtKind::Decl { name, .. } => { out.insert(name.as_str()); }
            StmtKind::RecordDecl { bindings, .. } => {
                for binding in bindings { out.insert(binding.name.as_str()); }
            }
            StmtKind::FnDecl(f) => { out.insert(f.name.as_str()); }
            StmtKind::StructDecl(s) => { out.insert(s.name.as_str()); }
            StmtKind::EnumDecl(e) => { out.insert(e.name.as_str()); }
            StmtKind::ImportDecl(i) => { out.insert(i.alias.as_str()); }
            StmtKind::DebugScope { body, .. } => collect_decls(body, out),
            _ => {}
        }
    }
}

/// import 别名与任意（含顶层 DebugScope）声明的冲突扫描。
fn has_import_conflict<'a>(stmts: &'a [Stmt], aliases: &HashSet<&str>) -> bool {
    for stmt in stmts {
        let names: Vec<&'a str> = match &stmt.node {
            StmtKind::Decl { name, .. } => vec![name.as_str()],
            StmtKind::RecordDecl { bindings, .. } => bindings.iter().map(|b| b.name.as_str()).collect(),
            StmtKind::FnDecl(f) => vec![f.name.as_str()],
            StmtKind::StructDecl(s) => vec![s.name.as_str()],
            StmtKind::EnumDecl(e) => vec![e.name.as_str()],
            StmtKind::DebugScope { body, .. } => {
                if has_import_conflict(body, aliases) { return true; }
                vec![]
            }
            _ => vec![],
        };
        if names.iter().any(|name| aliases.contains(name)) { return true; }
    }
    false
}

// 执行前验证宿主提供的整张图，避免初始化产生副作用后才发现元数据不一致。
fn validate_execution_graph(g:&crate::modules::ModuleGraph)->Result<(),GraphExecutionError>{
 use std::collections::HashSet;
 let n=g.units.len();if n==0||g.entry.0 as usize>=n||g.initialization_order.len()!=n{return Err(invalid_graph("模块集合或初始化顺序无效"));}
 let mut position=vec![usize::MAX;n];
 for (p,id) in g.initialization_order.iter().enumerate(){let i=id.0 as usize;if i>=n||position[i]!=usize::MAX{return Err(invalid_graph("初始化顺序不是排列"));}position[i]=p;}
 if g.initialization_order.last()!=Some(&g.entry){return Err(invalid_graph("入口必须最后初始化"));}
 let mut sources=HashSet::new();
 for (index,u) in g.units.iter().enumerate(){
  if u.id.0 as usize!=index||!sources.insert(u.source_id)||g.sources.get(u.source_id).and_then(|s|s.loaded.as_ref()).is_none(){return Err(invalid_graph("模块身份或来源无效"));}
  let mut bindings=HashSet::new();let mut imports=vec![];let mut exports=vec![];let mut other=false;
  for s in &u.program.stmts {match &s.node{
   StmtKind::ImportDecl(d)=>{if other{return Err(invalid_graph("导入顺序无效"));}imports.push((d,s.span));bindings.insert(d.alias.as_str());},
   StmtKind::ExportDecl(d)=>{other=true;for name in &d.names{exports.push(name);}},
    StmtKind::Decl{name,..}=>{other=true;bindings.insert(name.as_str());},
    StmtKind::RecordDecl{bindings:fields,..}=>{
     other=true;
     if fields.is_empty(){return Err(invalid_graph("空记录解构"));}
     let mut local=HashSet::new();
     for b in fields {
      if !local.insert(b.name.as_str()){return Err(invalid_graph("记录解构重复名字"));}
      bindings.insert(b.name.as_str());
     }
    },
   StmtKind::FnDecl(d)=>{other=true;bindings.insert(d.name.as_str());},
   StmtKind::StructDecl(d)=>{other=true;bindings.insert(d.name.as_str());},
   StmtKind::EnumDecl(d)=>{other=true;bindings.insert(d.name.as_str());},
   StmtKind::DebugScope{..}=>{other=true;},
   _=>{other=true;}
  }}
  collect_decls(&u.program.stmts,&mut bindings);
  if imports.len()!=u.imports.len()||exports.len()!=u.exports.len(){return Err(invalid_graph("声明元数据数量不一致"));}
  let mut aliases=HashSet::new();
  for ((d,span),r) in imports.iter().zip(&u.imports){
   let target=r.target.0 as usize;
   if target>=n||position[target]>=position[index]||d.alias!=r.alias||d.alias_span!=r.alias_span||d.path_span!=r.path_span||*span!=r.span||!aliases.insert(d.alias.as_str()){return Err(invalid_graph("导入元数据无效"));}
  }
   if has_import_conflict(&u.program.stmts,&aliases){return Err(invalid_graph("导入绑定冲突"));}
  let mut seen=HashSet::new();for (d,r) in exports.iter().zip(&u.exports){if d.name!=r.name||d.span!=r.span||!bindings.contains(d.name.as_str())||!seen.insert(d.name.as_str()){return Err(invalid_graph("导出元数据无效"));}}
 }
 Ok(())
}
#[derive(Clone,Copy,PartialEq)]
enum ModuleState{Uninitialized,Initializing,Ready,Failed}
struct ModuleInstance{env:Rc<RefCell<Env>>,namespace:Option<Value>,state:ModuleState,source:crate::source::SourceId}
/// 调用者必须在大栈内持有并析构graph；不重新读取或解析。
#[derive(Clone, Debug, Default)]
pub struct EvalLimits {
 pub max_steps: Option<u64>,
 pub deadline: Option<std::time::Instant>,
 pub cancel: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
}
#[derive(Clone,Debug,Default)]
pub struct EvalCapabilities { pub subprocess:bool, pub http:bool }
#[derive(Clone,Debug,Default)]
pub struct EvalContext { pub limits:EvalLimits, pub capabilities:EvalCapabilities }
pub fn eval_graph_traced_on_thread_with_args(g:&crate::modules::ModuleGraph,args:&[String])->Result<TracedRun,GraphExecutionError>{
 return eval_graph_traced_on_thread_with_args_and_limits(g,args,EvalLimits::default());
}
pub fn eval_graph_traced_on_thread_with_args_and_limits(g:&crate::modules::ModuleGraph,args:&[String],limits:EvalLimits)->Result<TracedRun,GraphExecutionError>{
 eval_graph_traced_on_thread_with_args_and_context(g,args,EvalContext{limits,..Default::default()})
}
// 依赖按既定顺序在同一解释器初始化，模块环境隔离，权限和预算共享。
pub fn eval_graph_traced_on_thread_with_args_and_context(g:&crate::modules::ModuleGraph,args:&[String],context:EvalContext)->Result<TracedRun,GraphExecutionError> {
 validate_execution_graph(g)?;
 let mut i=Interp::new();i.limits=context.limits;i.capabilities=context.capabilities;i.script_args=args.iter().map(|s|Value::string(s.clone())).collect();
 i.debug_capable=g.units.iter().any(|u|program_has_debug_scope(&u.program));
 i.sources=Some(Rc::clone(&g.sources));
 i.module_files=g.units.iter().map(|u|g.sources.get(u.source_id)
     .map(|record|debug_file(&record.display_path)).unwrap_or_else(||Rc::from("<command>"))).collect();
 i.modules=Some(g.units.iter().map(|u|ModuleInstance{env:Env::root(),namespace:None,state:ModuleState::Uninitialized,source:u.source_id}).collect());
 let mut result=Ok(Value::Nil);
 for id in &g.initialization_order{
  let unit=&g.units[id.0 as usize];
  i.set_active_module(*id);
  i.globals=Rc::clone(&i.modules.as_ref().unwrap()[id.0 as usize].env);
  i.modules.as_mut().unwrap()[id.0 as usize].state=ModuleState::Initializing;
  for import in &unit.imports{
   let target=&i.modules.as_ref().unwrap()[import.target.0 as usize];
   if target.state!=ModuleState::Ready{return Err(invalid_graph("依赖尚未初始化"));}
   let ns=target.namespace.as_ref().ok_or_else(||invalid_graph("缺少模块命名空间"))?.clone();
   i.globals.borrow_mut().define_named_kind(&import.alias,ns,BindingKind::Import);
  }
  let scope=Scope{env:Rc::clone(&i.globals),captured:Rc::new(vec![]),self_val:None};
  let at=unit.program.stmts.first().map_or(unit.program.span,|s|s.span);
  i.trace.push(TraceFrame{func_id:MODULE_FUNC_ID,span:at});i.trace_sources.push(unit.source_id);
  result=i.exec_stmts(&unit.program.stmts,&scope).map(|f|match f{Flow::Value(v)|Flow::Return(v)=>v,_=>Value::Nil});
  if result.is_err(){i.modules.as_mut().unwrap()[id.0 as usize].state=ModuleState::Failed;break;}
  let mut entries=vec![];
  for export in &unit.exports{let value={let env=i.globals.borrow();env.local_index(&export.name).and_then(|n|env.get_local(n))}.ok_or_else(||invalid_graph("导出绑定在初始化后缺失"))?;entries.push((export.name.clone(),value));}
  let m=&mut i.modules.as_mut().unwrap()[id.0 as usize];m.namespace=Some(Value::object(entries));m.state=ModuleState::Ready;
  i.trace.pop();i.trace_sources.pop();
 }
 let error_source=if result.is_err(){i.fault_source.or_else(||i.trace_sources.last().copied())}else{None};
 let mut out=TracedRun{result,frames:i.trace,func_names:i.func_names,http_diagnostics:i.http_diagnostics,host_diagnostics:i.host_diagnostics,origins:None};
 out.attach_origins(Rc::clone(&g.sources),i.trace_sources,error_source).map_err(GraphExecutionError::Origins)?;
 Ok(out)
}

/// 整个会话及其Program须由调用者在on_eval_stack内使用/析构。
#[derive(Clone,Debug)]
pub struct ReplConfig {pub context:EvalContext,pub args:Vec<String>,pub timeout_ms:Option<u64>}
impl Default for ReplConfig {fn default()->Self{Self{context:EvalContext::default(),args:vec![],timeout_ms:None}}}
#[derive(Debug)]
pub enum ReplHostError {
 InvalidConfig{reason:String},Capacity{kind:String,limit:usize},Poisoned,Origins(crate::source::SourceMetadataError),
}
impl std::fmt::Display for ReplHostError {
 fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self {
  Self::InvalidConfig{reason}=>write!(f,"{reason}"),Self::Capacity{kind,limit}=>write!(f,"REPL 会话容量超限：{kind}（上限 {limit}）"),
  Self::Poisoned=>write!(f,"REPL 会话需要 :reset"),Self::Origins(e)=>write!(f,"来源元数据不一致：{e:?}"),
 }}
}
impl std::error::Error for ReplHostError{}
// 会话保留 globals、函数编号和历史来源；每个 cell 只执行本次解析的程序。
pub struct ReplSession {
 config:ReplConfig,interp:Interp,sources:Rc<crate::source::SourceMap>,raw_bytes:usize,cells:usize,poisoned:bool,
}
impl ReplSession {
 pub fn new(config:ReplConfig)->Result<Self,ReplHostError>{
  if config.timeout_ms.is_some_and(|ms|std::time::Instant::now().checked_add(std::time::Duration::from_millis(ms)).is_none()){
   return Err(ReplHostError::InvalidConfig{reason:"REPL timeout 超出时钟范围".into()});
  }
  let mut out=Self{config,interp:Interp::new(),sources:Rc::new(crate::source::SourceMap::new()),raw_bytes:0,cells:0,poisoned:false};
  out.configure();Ok(out)
 }
 fn configure(&mut self){
  self.interp.modules=Some(vec![]);self.interp.repl_func_limit=Some(65536);
  self.interp.capabilities=self.config.context.capabilities.clone();
  self.interp.script_args=self.config.args.iter().map(|s|Value::string(s.clone())).collect();
  self.interp.sources=Some(Rc::clone(&self.sources));
 }
 pub fn reset(&mut self){
  self.interp=Interp::new();self.sources=Rc::new(crate::source::SourceMap::new());self.raw_bytes=0;self.cells=0;self.poisoned=false;self.configure();
 }
 // 先做容量准入，再建立 cell 来源；保存故障快照后清执行栈，已产生的用户效果继续保留。
 pub fn eval_cell(&mut self,text:&str)->Result<Option<TracedRun>,ReplHostError>{
  use crate::source::{ModuleId,SourceRecord};
  if self.poisoned{return Err(ReplHostError::Poisoned);}
  let capacity=|kind:&str,limit|ReplHostError::Capacity{kind:kind.into(),limit};
  if text.len()>1048576{return Err(capacity("cell bytes",1048576));}
  let loaded=crate::loader::load_source(text);
  let parsed=match &loaded {Ok(l)=>crate::lexer::lex(&l.text,l.line_base).and_then(|t|crate::parser::parse(&t)),Err(e)=>Err(e.clone())};
  if let Ok(program)=&parsed { self.interp.debug_capable |= program_has_debug_scope(program); }
  if parsed.as_ref().is_ok_and(|p|p.stmts.is_empty()){return Ok(None);}
  if self.cells>=4096{return Err(capacity("cells",4096));}
  if self.raw_bytes.checked_add(text.len()).is_none_or(|n|n>16777216){return Err(capacity("source bytes",16777216));}
  // 配置检查在admission前，避免无效timeout只改一半元数据。
  let mut limits=self.config.context.limits.clone();
  if let Some(ms)=self.config.timeout_ms {
   let deadline=std::time::Instant::now().checked_add(std::time::Duration::from_millis(ms)).ok_or_else(||ReplHostError::InvalidConfig{reason:"REPL timeout 超出时钟范围".into()})?;
   limits.deadline=Some(limits.deadline.map_or(deadline,|host|host.min(deadline)));
  }
  let source=Rc::make_mut(&mut self.sources).insert(SourceRecord{identity:None,display_path:format!("<repl:{}>",self.cells+1),loaded:loaded.ok()}).map_err(ReplHostError::Origins)?;
  self.interp.sources=Some(Rc::clone(&self.sources));
  let home=ModuleId(self.interp.modules.as_ref().unwrap().len() as u32);
  self.interp.modules.as_mut().unwrap().push(ModuleInstance{env:Rc::clone(&self.interp.globals),namespace:None,state:ModuleState::Ready,source});
  self.interp.module_files.push(Rc::from("<repl>"));
  self.cells+=1;self.raw_bytes+=text.len();
  self.interp.limits=limits;
  self.interp.set_active_module(home);
  let idle_globals=Rc::clone(&self.interp.globals);
  let scope=Scope{env:Rc::clone(&idle_globals),captured:Rc::new(vec![]),self_val:None};
  let mut result=match parsed {
   Err(error)=>Err(error),
   Ok(program)=>{
    if let Some(span)=crate::modules::module_declaration_span(&program){
     Err(Box::new(LzError::Syntax{msg:crate::error::SyntaxMsg::ReplModuleUnsupported,span}))
    }else{
     let span=program.stmts.first().map_or(program.span,|s|s.span);
     self.interp.trace.push(TraceFrame{func_id:MODULE_FUNC_ID,span});self.interp.trace_sources.push(source);
     self.interp.exec_stmts(&program.stmts,&scope).map(|f|match f{Flow::Value(v)|Flow::Return(v)=>v,_=>Value::Nil})
    }
   }
  };
  let error_source=if result.is_err(){Some(self.interp.fault_source.or_else(||self.interp.trace_sources.last().copied()).unwrap_or(source))}else{None};
  let capacity_hit=matches!(result.as_ref().map_err(|e|e.as_ref()),Err(LzError::ExecutionLimit{reason:crate::error::ExecutionLimitReason::ReplCapacity,..}));
  self.poisoned=capacity_hit||!self.interp.host_diagnostics.is_empty()||!self.interp.http_diagnostics.is_empty();
  let mut outcome=TracedRun{result:std::mem::replace(&mut result,Ok(Value::Nil)),frames:std::mem::take(&mut self.interp.trace),func_names:self.interp.func_names.clone(),
   origins:None,host_diagnostics:self.interp.host_diagnostics.clone(),http_diagnostics:self.interp.http_diagnostics.clone()};
  let frame_sources=std::mem::take(&mut self.interp.trace_sources);
  self.interp.depth=0;self.interp.fault_source=None;self.interp.active_module=ModuleId::ENTRY;self.interp.active_file=Rc::from("<repl>");self.interp.globals=idle_globals;
  outcome.attach_origins(Rc::clone(&self.sources),frame_sources,error_source).map_err(ReplHostError::Origins)?;
  Ok(Some(outcome))
 }
}

fn validate_http(args:&[Value],span:Span)->R<crate::http_control::HttpRequest>{
 use crate::error::ValueMsg as V;
 use crate::http_control::{valid_method,valid_url,valid_headers,HttpRequest};
 if args.len()!=6{return Err(type_error(TypeMsg::ArgCount{name:"httpRequest".into(),n:6,m:args.len()},span));}
 let bad=|v:&Value,rt:&str|type_error(TypeMsg::BadOperands{op:"httpRequest".into(),lt:v.type_name().into(),rt:rt.into()},span);
 let invalid=|v|crate::error::value(v,span);
 let method=args[0].as_str().ok_or_else(||bad(&args[0],"string"))?;
 let url=args[1].as_str().ok_or_else(||bad(&args[1],"string"))?;
 let h=args[2].as_array().ok_or_else(||bad(&args[2],"array"))?;
 let body=args[3].as_str().ok_or_else(||bad(&args[3],"string"))?;
 let timeout=args[4].as_int().ok_or_else(||bad(&args[4],"int"))?;
 let max=args[5].as_int().ok_or_else(||bad(&args[5],"int"))?;
 let mut headers=vec![];
 for pair in h.borrow().iter(){
  let p=pair.as_array().ok_or_else(||bad(pair,"array"))?;let p=p.borrow();
  if p.len()!=2{return Err(invalid(V::HttpHeaders));}
  let k=p[0].as_str().ok_or_else(||bad(&p[0],"string"))?;
  let v=p[1].as_str().ok_or_else(||bad(&p[1],"string"))?;
  headers.push((k.to_string(),v.to_string()));
 }
 if !valid_method(method){return Err(invalid(V::HttpMethod));}
 if !valid_url(url){return Err(invalid(V::HttpUrl));}
 if !valid_headers(&headers){return Err(invalid(V::HttpHeaders));}
 if body.len()>16777216||(matches!(method,"GET"|"HEAD")&&!body.is_empty()){return Err(invalid(V::HttpBody));}
 if !(1..=600000).contains(&timeout){return Err(invalid(V::HttpTimeoutRange));}
 if !(0..=16777216).contains(&max){return Err(invalid(V::HttpResponseRange));}
 for (_,v) in &mut headers{*v=v.trim_matches([' ','\t']).to_string();}
 Ok(HttpRequest{method:method.to_string(),url:url.to_string(),headers,body:body.as_bytes().to_vec(),timeout_ms:timeout as u64,max_response_bytes:max as usize})
}

fn validate_exec(args:&[Value],span:Span)->R<crate::process_control::ProcessRequest>{
 use crate::error::ValueMsg as V;
 if args.len()!=3{return Err(type_error(TypeMsg::ArgCount{name:"exec".into(),n:3,m:args.len()},span));}
 let bad=|v:&Value,rt:&str|type_error(TypeMsg::BadOperands{op:"exec".into(),lt:v.type_name().into(),rt:rt.into()},span);
 let array=args[0].as_array().ok_or_else(||bad(&args[0],"array"))?;
 let items=array.borrow();let mut argv=Vec::new();
 for v in items.iter(){argv.push(v.as_str().ok_or_else(||bad(v,"string"))?.to_string());}
 let invalid=|v|crate::error::value(v,span);
 if argv.is_empty(){return Err(invalid(V::ProcessArgvEmpty));}
 for arg in &argv{if arg.contains('\0'){return Err(invalid(V::ProcessArgNul));}}
 if !crate::process_control::executable_valid(&argv[0]){return Err(invalid(V::ProcessExecutable));}
 let timeout=args[1].as_int().ok_or_else(||bad(&args[1],"int"))?;
 let max=args[2].as_int().ok_or_else(||bad(&args[2],"int"))?;
 if !(1..=600000).contains(&timeout){return Err(invalid(V::ProcessTimeoutRange));}
 if !(0..=16777216).contains(&max){return Err(invalid(V::ProcessOutputRange));}
 Ok(crate::process_control::ProcessRequest{argv,timeout_ms:timeout as u64,max_output_bytes:max as usize})
}

/// 旧双分号 dump 的可见变量渲染（**仅供遗留测试辅助**，不是 V2 生产打印路径）。
///
/// V2 `; … ;` 使用 `Journal`/`render_debug`，按 `<file>.(<scope>).<name>: <value>` 输出；
/// 本函数仍保留旧行格式供迁移测试：
/// - `entries` 须**已按旧可见链排序**（作用域内→外、同层 slot 升序、遮蔽去重）；
/// - 行格式（逐字符精确）：`<name>` + `U+0020` + `U+FF1A`（全角冒号）+ `U+0020` + `<value>` + `\n`；
/// - 值渲染复用 §3.7 显示形式（`Value::to_string()`）；
/// - 空链 ⇒ **空串**（零行，不报错）。
#[must_use]
pub fn render_dump(entries: &[(Rc<str>, Value)]) -> String {
    let mut out = String::new();
    for (name, value) in entries {
        out.push_str(name);
        out.push_str(" ： ");
        out.push_str(&value.to_string());
        out.push('\n');
    }
    out
}

/// 函数体「首节点」`Span`（§10.3：压入帧时的初始 span）。
fn body_first_span(body: &Body) -> Span {
    match body {
        Body::Block(b) => b.stmts.first().map_or(b.span, |s| s.span),
        Body::Expr(e) => e.span,
    }
}

/// 判定一个 `Call` 是否由**管道脱糖**产生（`|>`；AST 无 `Pipe` 节点，§10.6）。
///
/// 依据 `parser.rs` 的 `Span` 不变量（`parse_postfix`：「每个后缀节点的 `span` 一律取基座
/// （primary）的起始位置」）：
/// - **普通调用**：`Call.span == callee.span`（同一基座起始位置）；
/// - **管道脱糖**：`desugar_pipe` 把 `Call.span` 置为**左操作数**的 `span`、被调者为**右侧**，
///   而 `|>` 左侧在右侧之前，故 `callee.span != expr.span`（严格在后）。
///
/// 该不变量用于把「管道右侧非函数」（`TypeMsg::PipeRhsNotFunction`，§8.1）与
/// 「调用非函数」（`TypeMsg::NotCallable`）区分开；其它调用保持 `NotCallable` 不变。
fn is_pipe_desugared(expr_span: Span, callee: &Expr) -> bool {
    callee.span != expr_span
}

/// 被调值非函数时的 `TypeError` 细分（§8.1）：管道脱糖的 `Call` → `PipeRhsNotFunction`
/// （`管道右侧必须是函数，得到 {t}`）；其余调用 → `NotCallable`（`不可调用：{t} 不是函数`）。
fn non_function_call_msg(v: &Value, piped: bool) -> TypeMsg {
    let t = v.type_name().to_string();
    if piped {
        TypeMsg::PipeRhsNotFunction { t }
    } else {
        TypeMsg::NotCallable { t }
    }
}

// ===========================================================================
// 公开入口
// ===========================================================================

/// 求值一个编译单元（`Program`），返回**最后一条语句的值**（无语句 → `nil`）。
///
/// 说明：AST 类型名为 `Program`（非 `Module`）；本函数即任务书所称 `eval_module`。
/// 顶层作用域即模块作用域（globals），不创建额外子作用域。
pub fn eval_module(program: &Program) -> R<Value> {
    eval_module_traced(program).result
}

/// 执行一个编译单元并**带出 traceback 帧栈**（§10.3 / §8.2）。
///
/// 帧栈在求值过程中按 §10.3 N1 维护：**进入一次 `Call` 时先把当前帧 span 更新为调用点，
/// 再压入新帧**；出错时帧栈即自**最外层→最内层**的 traceback。`TracedRun::frame_name`
/// 按 `func_id` 反查显示名（`<module>` / 函数名 / `<fn>`，§8.4）。
///
/// 求值在**专用大栈线程**（[`EVAL_STACK_SIZE`]）上进行，以保证 §4.5.5 的 10000 层递归上限
/// 可达且不会因耗尽调用方栈而崩溃；`TracedRun` 经 [`Transfer`] 在 `join` 边界移交。
///
/// `result` 为最后一条语句的值（顶层 `return` 防御性接受；无语句 → `nil`）。
pub fn eval_module_traced(program: &Program) -> TracedRun {
    eval_module_traced_with_args(program, &[])
}

/// 独立脚本参数快照；沿用大栈保证。
pub fn eval_module_traced_with_args(program: &Program, args: &[String]) -> TracedRun {
    eval_module_traced_with_args_and_limits(program,args,EvalLimits::default())
}

pub fn eval_module_traced_with_args_and_limits(program:&Program,args:&[String],limits:EvalLimits)->TracedRun {
 eval_module_traced_with_args_and_context(program,args,EvalContext{limits,..Default::default()})
}
// 此入口负责大栈线程；已在大栈中的调用者使用 on_thread 入口以共享生命周期。
pub fn eval_module_traced_with_args_and_context(program:&Program,args:&[String],context:EvalContext)->TracedRun {
 on_eval_stack(move || eval_module_traced_on_thread_with_args_and_context(program,args,context))
}

/// 在**专用大栈线程**（[`EVAL_STACK_SIZE`] = 256 MiB ≥ 64 MiB）上运行 `f` 并返回其结果
/// （`interface-contract.md` §10.9 R-S2）。
///
/// `T` 可含 `Rc`（非 `Send`）：结果经 [`Transfer`] 在 `join` 边界移交，故 `T` **无** `Send`
/// 约束（闭包 `F` 须 `Send`，以便在子线程上运行）。线程创建失败（OS 资源不足）时**退化**为
/// 当前栈执行（逻辑深度上限仍生效）。
///
/// **用途**：CLI 把 `load → lex → parse → eval`（含 `Program` 的**析构**）整条流水线放到**同一**
/// 大栈，使 `PARSE_DEPTH_LIMIT` 层可达、深左偏 AST 的递归析构不溢出。
// 解析、求值和深层 AST 析构需在同一大栈作用域完成，返回值移交沿内部 Transfer 约定。
pub fn on_eval_stack<T, F>(f: F) -> T
where
    F: FnOnce() -> T + Send,
{
    use std::sync::{Arc, Mutex};
    // 闭包放入共享槽：线程创建失败时可在当前栈上取回并执行（保底退化）。
    let slot = Arc::new(Mutex::new(Some(f)));
    std::thread::scope(|scope| {
        let worker = Arc::clone(&slot);
        let spawned = std::thread::Builder::new()
            .stack_size(EVAL_STACK_SIZE)
            .spawn_scoped(scope, move || {
                let f = worker
                    .lock()
                    .expect("栈执行槽锁未中毒")
                    .take()
                    .expect("栈执行闭包只被调用一次");
                Transfer(f())
            });
        match spawned {
            Ok(handle) => match handle.join() {
                Ok(transfer) => transfer.0,
                Err(payload) => std::panic::resume_unwind(payload),
            },
            // 线程创建失败（OS 资源不足）：在当前栈上执行（逻辑深度上限仍生效）。
            Err(_) => {
                let f = slot
                    .lock()
                    .expect("栈执行槽锁未中毒")
                    .take()
                    .expect("栈执行闭包只被调用一次");
                f()
            }
        }
    })
}

/// 在**当前线程**上求值（不新开线程）。
///
/// 供已位于大栈线程的调用方（如 CLI 经 [`on_eval_stack`]）复用，使 `parse` 与 `eval`
/// 处于**同一**大栈（§10.9 R-S2「整条流水线同栈」），避免嵌套线程。
pub fn eval_module_traced_on_thread(program: &Program) -> TracedRun {
    eval_module_traced_on_thread_with_args(program, &[])
}

/// 调用方已在大栈；不重复创建线程。
pub fn eval_module_traced_on_thread_with_args(program: &Program, args: &[String]) -> TracedRun {
    eval_module_on_thread_with_args(program, args)
}

/// [`eval_module_traced`] 的实际求值体（在求值线程上运行）。
fn eval_module_on_thread_with_args(program: &Program, args: &[String]) -> TracedRun {
    eval_module_traced_on_thread_with_args_and_limits(program,args,EvalLimits::default())
}
pub fn eval_module_traced_on_thread_with_args_and_limits(program:&Program,args:&[String],limits:EvalLimits)->TracedRun {
 eval_module_traced_on_thread_with_args_and_context(program,args,EvalContext{limits,..Default::default()})
}
pub fn eval_module_traced_on_thread_with_args_and_context(program:&Program,args:&[String],context:EvalContext)->TracedRun {
    // B过渡：扫描整个根Program，在任何LFZ语句及副作用之前拒绝模块执行。
    if let Some(first_decl_span) = crate::modules::module_declaration_span(program) {
        return TracedRun {
            http_diagnostics: vec![],host_diagnostics: vec![], origins: None,
            result: Err(Box::new(LzError::Syntax {
                msg: crate::error::SyntaxMsg::ModuleExecutionUnavailable, span: first_decl_span,
            })),
            frames: vec![TraceFrame { func_id: MODULE_FUNC_ID, span: first_decl_span }],
            func_names: vec![None],
        };
    }
    let mut interp = Interp::new();
    interp.limits=context.limits;interp.capabilities=context.capabilities;
    interp.debug_capable=program_has_debug_scope(program);
    interp.script_args = args.iter().map(|s| Value::string(s.clone())).collect();
    let top = Scope {
        env: Rc::clone(&interp.globals),
        captured: Rc::new(Vec::new()),
        self_val: None,
    };
    // 模块帧：初始 span = 首条语句 span（空程序回退到 `Program.span`）。
    let init_span = program.stmts.first().map_or(program.span, |s| s.span);
    interp.trace.push(TraceFrame {
        func_id: MODULE_FUNC_ID,
        span: init_span,
    });
    let result = match interp.exec_stmts(&program.stmts, &top) {
        Ok(Flow::Value(v)) | Ok(Flow::Return(v)) => Ok(v),
        // 顶层 `break` / `continue` 由 parser 拒绝；此处防御性接受。
        Ok(Flow::Break | Flow::Continue) => Ok(Value::Nil),
        Err(e) => Err(e),
    };
    TracedRun {
        http_diagnostics: std::mem::take(&mut interp.http_diagnostics),host_diagnostics: std::mem::take(&mut interp.host_diagnostics), origins: None,
        result,
        frames: std::mem::take(&mut interp.trace),
        func_names: std::mem::take(&mut interp.func_names),
    }
}

/// 执行一个编译单元，丢弃最终值（供 CLI / tooling 调用）。
pub fn run(program: &Program) -> R<()> {
    eval_module(program).map(|_| ())
}

// ===========================================================================
// 控制流与求值步
// ===========================================================================

/// 求值控制流结果：表达式求值 / 语句落空均产 [`Flow::Value`]。
enum Flow {
    /// 正常值（表达式结果；语句落空为 `nil`）。
    Value(Value),
    /// `break`（由最近循环捕获）。
    Break,
    /// `continue`（由最近循环捕获）。
    Continue,
    /// `return v`（由函数调用帧捕获）。
    Return(Value),
}

/// 多值求值（实参表等）的短路结果：某一步若产生控制流则整体短路。
enum Step<T> {
    /// 全部完成。
    Done(T),
    /// 中途产生控制流，向上冒泡。
    Flow(Flow),
}

// ===========================================================================
// 作用域上下文
// ===========================================================================

/// 一次求值所处的**作用域上下文**：
/// - `env`：当前词法环境（函数帧 / 块 / 顶层）；
/// - `captured`：闭包定义处捕获的 `(名字, cell, 是否可变)`（调用帧内查名在 env 之后回落于此）；
/// - `self_val`：`self` 绑定（仅方法调用帧有值）。
struct Scope {
    env: Rc<RefCell<Env>>,
    captured: Rc<Vec<CapturedVar>>,
    self_val: Option<Value>,
}

impl Scope {
    /// 新建**子块作用域**（继承捕获链与 `self`）；标签由调用方传入（预计算）。
    fn child_labeled(&self, label: Arc<str>) -> Scope {
        Scope {
            env: Env::child_after_labeled(&self.env, label),
            captured: Rc::clone(&self.captured),
            self_val: self.self_val.clone(),
        }
    }

    fn child_unlabeled(&self) -> Scope {
        Scope {
            env: Env::child_after_unlabeled(&self.env),
            captured: Rc::clone(&self.captured),
            self_val: self.self_val.clone(),
        }
    }

    #[cfg(test)]
    fn child(&self) -> Scope {
        self.child_labeled(Arc::from("block 1:1"))
    }
}

// ===========================================================================
// 调试范围：Region / Barrier / Journal（v2.0.0 / v2.0.2）
// ===========================================================================

/// 调试追踪项：可打印 Region 或函数/默认值屏障。
enum DebugEntry {
    Region(Rc<RefCell<Journal>>),
    Barrier,
}

/// 排序键（用于 order）；map 用 (label,name) 两级，避免每次写入分配 name。
type DebugOrderKey = (Arc<str>, Rc<str>);

/// 单个调试范围的日志；`file` 在 Region 创建时固定，渲染时复用。
struct Journal {
    file: Rc<str>,
    order: Vec<DebugOrderKey>,
    map: HashMap<Arc<str>, HashMap<Rc<str>, Value>>,
}

impl Journal {
    fn new(file: Rc<str>) -> Self {
        Self { file, order: Vec::new(), map: HashMap::new() }
    }

    fn write(&mut self, name: &str, value: &Value, label: &Arc<str>) {
        let inner = self.map.entry(Arc::clone(label)).or_default();
        if let Some(slot) = inner.get_mut(name) {
            *slot = value.clone();
            return;
        }
        let name: Rc<str> = Rc::from(name);
        inner.insert(Rc::clone(&name), value.clone());
        self.order.push((Arc::clone(label), name));
    }

    fn entries(&self) -> Vec<(Rc<str>, Arc<str>, Rc<str>, Value)> {
        let mut out = Vec::with_capacity(self.order.len());
        for (label, name) in &self.order {
            if let Some(value) = self.map.get(label).and_then(|m| m.get(name.as_ref())) {
                out.push((Rc::clone(&self.file), Arc::clone(label), Rc::clone(name), value.clone()));
            }
        }
        out
    }
}

/// 纯函数渲染：`<file>.(<label>).<name>: <value>\n`；空表 → 空串。
pub fn render_debug(entries: &[(Rc<str>, Arc<str>, Rc<str>, Value)]) -> String {
    let mut out = String::new();
    for (file, label, name, value) in entries {
        out.push_str(file.as_ref());
        out.push_str(".(");
        out.push_str(label.as_ref());
        out.push_str(").");
        out.push_str(name.as_ref());
        out.push_str(": ");
        out.push_str(&value.to_string());
        out.push('\n');
    }
    out
}

/// legacy（非模块）CLI 求值没有 SourceMap；从进程参数恢复文件伪名/基名。
/// `-e` → `<command>`，stdin `-` → `<stdin>`，文件 → basename。
fn legacy_debug_file() -> Rc<str> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-e" || arg == "--eval") {
        return Rc::from("<command>");
    }
    if args.iter().any(|arg| arg == "-") {
        return Rc::from("<stdin>");
    }
    // `run` / `script` 后的首个非选项参数（允许非 .lfz 扩展名）。
    for (index, arg) in args.iter().enumerate() {
        if arg == "run" || arg == "script" {
            if let Some(path) = args.get(index + 1) {
                if !path.starts_with('-') && path != "-" {
                    return debug_file(path);
                }
            }
        }
    }
    // 裸调用 `lfz file`；`test`/`repl`/`check` 不是被求值文件。
    if let Some(path) = args.first() {
        if !path.starts_with('-')
            && !matches!(path.as_str(), "run" | "script" | "test" | "repl" | "check" | "fmt")
        {
            return debug_file(path);
        }
    }
    if let Some(path) = args.iter().find(|arg| {
        !arg.starts_with('-') && arg.to_ascii_lowercase().ends_with(".lfz")
    }) {
        return debug_file(path);
    }
    if let Some(path) = args.iter().rev().find(|arg| {
        !arg.starts_with('-') && std::path::Path::new(arg).is_file()
    }) {
        return debug_file(path);
    }
    Rc::from("<command>")
}

/// 整程序是否含任意 `DebugScope`（含嵌套 block / fn / lambda / switch / if）。
/// false 时运行期可走 no-debug 快速路径：不保存/不 clone 作用域标签，日志路径永不触发。
fn program_has_debug_scope(program: &Program) -> bool {
    program.stmts.iter().any(stmt_has_debug_scope)
}

fn block_has_debug_scope(block: &Block) -> bool {
    block.stmts.iter().any(stmt_has_debug_scope)
}

fn body_has_debug_scope(body: &Body) -> bool {
    match body {
        Body::Block(block) => block_has_debug_scope(block),
        Body::Expr(expr) => expr_has_debug_scope(expr),
    }
}

fn stmt_has_debug_scope(stmt: &Stmt) -> bool {
    match &stmt.node {
        StmtKind::DebugScope { .. } => true,
        StmtKind::Decl { init, .. } => expr_has_debug_scope(init),
        StmtKind::RecordDecl { init, .. } => expr_has_debug_scope(init),
        StmtKind::Assign { target, value, .. } => {
            expr_has_debug_scope(value)
                || target.path.iter().any(|seg| match &seg.kind {
                    LvalueSegKind::Index(expr) => expr_has_debug_scope(expr),
                    LvalueSegKind::Field(_) => false,
                })
        }
        StmtKind::FnDecl(f) => body_has_debug_scope(&f.body),
        StmtKind::StructDecl(s) => s.members.iter().any(|m| match m {
            StructMember::Field(f) => expr_has_debug_scope(&f.value),
            StructMember::Method(f) => body_has_debug_scope(&f.body),
        }),
        StmtKind::If(e) | StmtKind::Expr(e) => expr_has_debug_scope(e),
        StmtKind::While { cond, body } => {
            expr_has_debug_scope(cond) || block_has_debug_scope(body)
        }
        StmtKind::For { iter, body, .. } => {
            expr_has_debug_scope(iter) || block_has_debug_scope(body)
        }
        StmtKind::Return(Some(e)) => expr_has_debug_scope(e),
        StmtKind::Return(None)
        | StmtKind::Break
        | StmtKind::Continue
        | StmtKind::ImportDecl(_)
        | StmtKind::ExportDecl(_)
        | StmtKind::EnumDecl(_) => false,
    }
}

fn expr_has_debug_scope(expr: &Expr) -> bool {
    match &expr.node {
        ExprKind::Int(_) | ExprKind::Float(_) | ExprKind::Str(_) | ExprKind::Bool(_)
        | ExprKind::Nil | ExprKind::Ident(_) | ExprKind::SelfRef => false,
        ExprKind::Interp(interp) => interp.parts.iter().any(|part| match part {
            StrPart::Text(_) => false,
            StrPart::Expr { expr, .. } => expr_has_debug_scope(expr),
        }),
        ExprKind::Array(items) => items.iter().any(expr_has_debug_scope),
        ExprKind::StructLit(lit) => lit.fields.iter().any(|f| expr_has_debug_scope(&f.value)),
        ExprKind::Field { object, .. } => expr_has_debug_scope(object),
        ExprKind::Index { object, index } => {
            expr_has_debug_scope(object) || expr_has_debug_scope(index)
        }
        ExprKind::Call { callee, args } => {
            expr_has_debug_scope(callee) || args.iter().any(expr_has_debug_scope)
        }
        ExprKind::CallNamed { callee, args, named, pipe } => {
            expr_has_debug_scope(callee)
                || args.iter().any(expr_has_debug_scope)
                || named.iter().any(|arg| expr_has_debug_scope(&arg.value))
                || match pipe {
                    Some(PipeInjection::LastParam(expr)) => expr_has_debug_scope(expr),
                    None => false,
                }
        }
        ExprKind::Unary { operand, .. } => expr_has_debug_scope(operand),
        ExprKind::Binary { left, right, .. } | ExprKind::Logical { left, right, .. } => {
            expr_has_debug_scope(left) || expr_has_debug_scope(right)
        }
        ExprKind::If(ifx) => {
            expr_has_debug_scope(&ifx.cond)
                || block_has_debug_scope(&ifx.then_block)
                || match &ifx.else_branch {
                    None => false,
                    Some(ElseBranch::Block(block)) => block_has_debug_scope(block),
                    Some(ElseBranch::If(expr)) => expr_has_debug_scope(expr),
                }
        }
        ExprKind::Switch { scrutinee, arms, default } => {
            expr_has_debug_scope(scrutinee)
                || arms.iter().any(|arm| block_has_debug_scope(&arm.body))
                || default.as_ref().is_some_and(block_has_debug_scope)
        }
        ExprKind::Lambda(lambda) => body_has_debug_scope(&lambda.body),
    }
}

/// 文件 basename；REPL 内部 `<repl:N>` 一律归一为 `<repl>`（syntax §31.5）。
fn debug_file(display: &str) -> Rc<str> {
    if display.starts_with("<repl:") {
        return Rc::from("<repl>");
    }
    if display.starts_with('<') {
        return Rc::from(display);
    }
    let base = display.rsplit(['/', '\\']).next().unwrap_or(display);
    Rc::from(base)
}

/// 变量重绑定（`exec_assign` 无后缀路径）的三态结果 —— [`Interp::assign_name`] 返回值
/// （ADR P3.11 裁定 1 #2）。
enum AssignOutcome {
    /// 命中**可变**绑定并写入成功（`var` / 形参 / `for` 变量 / `fn` / `struct` 名等）。
    Assigned,
    /// 命中不可变绑定；携带 kind 以区分 Enum/Import/Let 错误。
    Immutable(BindingKind),
    /// 沿词法可见链**未找到**该名字。
    NotFound,
}

// ===========================================================================
// 解释器
// ===========================================================================

// Direct calls transfer their argument vector. Callbacks borrow the caller's slice.
// 直接调用移交已有实参向量，回调借用切片并在绑定参数时逐个克隆 Value。
enum UserCallArgs<'a> {
    Owned(Vec<Value>),
    Borrowed(&'a [Value]),
}

impl UserCallArgs<'_> {
    fn len(&self) -> usize {
        match self {
            Self::Owned(args) => args.len(),
            Self::Borrowed(args) => args.len(),
        }
    }
}

// 把可复用的纯 push 结果延迟到目标可写性和引用检查之后提交。
enum PendingAssignment {
    Ready(Value),
    Push { element: Value, array: Rc<RefCell<Vec<Value>>> },
}

impl PendingAssignment {
    // 只有目标绑定、待赋值实参和位置读取这三个引用且无 Weak 时，才能搬走旧 Vec。
    fn store(self, read: impl FnOnce() -> Option<Value>, write: impl FnOnce(Value)) {
        match self {
            Self::Ready(value) => write(value),
            Self::Push { element, array } => {
                let current = read();
                let reusable = matches!(&current, Some(Value::Array(target))
                    if Rc::ptr_eq(target, &array) && Rc::strong_count(&array) == 3 && Rc::weak_count(&array) == 0);
                if reusable {
                    // The three references are the binding, this pending RHS, and read().
                    // No callback runs while moving the uniquely observable buffer.
                    let mut items = std::mem::take(&mut *array.borrow_mut());
                    items.push(element);
                    // Both old references remain alive during the fresh Rc allocation.
                    write(Value::array(items));
                } else {
                    let mut items = array.borrow().clone();
                    items.push(element);
                    write(Value::array(items));
                }
            }
        }
    }
}

/// 树遍历解释器：模块全局环境 + 单调递增的 `func_id` 分配器 + traceback 帧栈。
struct Interp {
    repl_func_limit: Option<u32>,
    capabilities: EvalCapabilities,
    host_diagnostics: Vec<String>,
    http_diagnostics: Vec<String>,
    limits: EvalLimits,
    modules: Option<Vec<ModuleInstance>>,
    trace_sources: Vec<crate::source::SourceId>,
    fault_source: Option<crate::source::SourceId>,
    active_module: crate::source::ModuleId,
    /// 模块顶层作用域（globals）；所有函数调用帧直接挂在它之下。
    globals: Rc<RefCell<Env>>,
    script_args: Vec<Value>,
    argv_function: Value,
    /// 函数表下标分配器（traceback 用）；`1` 起，`0` 保留给模块帧（§10.3）。
    next_func_id: u32,
    /// 当前求值帧深度（用户函数调用层数，§4.5.5）。
    depth: u32,
    /// traceback 帧栈：首元素为模块帧，末元素为当前帧（§10.3）。
    trace: Vec<TraceFrame>,
    /// `func_id → 函数名`；索引 0 = 模块（`None` 占位）。
    func_names: Vec<Option<Rc<str>>>,
    /// 调试 Region/Barrier 栈（v2.0.0）；空栈时写入零成本。
    debug: Vec<DebugEntry>,
    /// 整个待执行程序是否含任意 `DebugScope`；false 时走 no-debug 快速路径。
    debug_capable: bool,
    /// 当前活动来源 map（v2.0.2）；模块/REPL/legacy 路径不同。
    sources: Option<Rc<SourceMap>>,
    /// 当前活动模块 basename（调试日志 `file`）；切换模块时更新。
    active_file: Rc<str>,
    /// `ModuleId → basename` 缓存（模块/REPL 创建时一次计算，切换只 clone）。
    module_files: Vec<Rc<str>>,
}

impl Interp {
    fn new() -> Self {
        let mut argv_closure = Closure::named("argv", Rc::new(ScopeChain::empty()));
        argv_closure.builtin = Some("argv");
        Self {
            capabilities: EvalCapabilities::default(), http_diagnostics:vec![],host_diagnostics:vec![],
            limits: EvalLimits::default(),
            script_args: Vec::new(),
            argv_function: Value::function(argv_closure),
            modules: None, trace_sources: vec![], fault_source: None,
            active_module: crate::source::ModuleId::ENTRY,
            globals: Env::root(),
            repl_func_limit: None,
            next_func_id: 1,
            depth: 0,
            trace: Vec::new(),
            func_names: vec![None], // [0] = 模块帧（`<module>`）
            debug: Vec::new(),
            debug_capable: false,
            sources: None,
            active_file: legacy_debug_file(),
            module_files: Vec::new(),
        }
    }

    /// 切换活动模块，同时更新调试 `file`（不分配；只 clone 预计算 basename）。
    fn set_active_module(&mut self, id: ModuleId) {
        self.active_module = id;
        self.active_file = self
            .module_files
            .get(id.0 as usize)
            .cloned()
            .unwrap_or_else(|| self.file_for_module(id));
    }

    fn file_for_module(&self, id: ModuleId) -> Rc<str> {
        let Some(modules) = self.modules.as_ref() else { return Rc::from("<command>"); };
        let Some(module) = modules.get(id.0 as usize) else { return Rc::from("<command>"); };
        let Some(sources) = self.sources.as_ref() else { return Rc::from("<command>"); };
        sources
            .get(module.source)
            .map(|record| debug_file(&record.display_path))
            .unwrap_or_else(|| Rc::from("<command>"))
    }

    #[inline(always)]
    fn debug_is_active(&self) -> bool {
        self.debug_capable && matches!(self.debug.last(), Some(DebugEntry::Region(_)))
    }

    /// 写入最近 Region（栈顶必须是 Region；Barrier/空栈不记）。热路径只做一次判定。
    fn debug_write(&mut self, name: &str, value: &Value, label: &Arc<str>) {
        let Some(DebugEntry::Region(journal)) = self.debug.last() else { return; };
        journal.borrow_mut().write(name, value, label);
    }

    /// 找绑定的 kind/home 标签（env 链 → 捕获 → globals；与 lookup 同序）。
    fn resolve_binding(&self, scope: &Scope, name: &str) -> Option<(BindingKind, Arc<str>)> {
        let mut cur: Option<Rc<RefCell<Env>>> = Some(Rc::clone(&scope.env));
        while let Some(e) = cur {
            if Rc::ptr_eq(&e, &self.globals) {
                break;
            }
            if let Some((_, kind)) = e.borrow().local_binding_kind(name) {
                let label = e.borrow().label();
                return Some((kind, label));
            }
            cur = e.borrow().parent();
        }
        for captured in scope.captured.iter() {
            if captured.name.as_ref() == name {
                return Some((captured.kind, Arc::clone(&captured.home_label)));
            }
        }
        let globals = self.globals.borrow();
        globals
            .local_binding_kind(name)
            .map(|(_, kind)| (kind, globals.label()))
    }

    // 每个实际 AST 节点入口检查取消、截止和剩余步数，按此优先级锁定终止原因。
    fn poll(&mut self,span:Span)->R<()> {
        use crate::error::ExecutionLimitReason as Reason;
        let reason = if self.limits.cancel.as_ref().is_some_and(|c|c.load(std::sync::atomic::Ordering::Acquire)) { Some(Reason::Cancelled) }
        else if self.limits.deadline.is_some_and(|d|std::time::Instant::now()>=d) { Some(Reason::Deadline) }
        else if self.limits.max_steps==Some(0) { Some(Reason::StepBudget) } else { None };
        if let Some(reason)=reason {
            let error=crate::error::execution_limit(reason,span);
            self.note_error_span(&error);return Err(error);
        }
        if let Some(remaining)=self.limits.max_steps.as_mut(){*remaining-=1;}
        Ok(())
    }

    /// 把当前帧 `span` 覆盖为错误的 `span`（§10.3 N1：「该帧当前正在求值的最小 AST 节点」）。
    ///
    /// 在 [`Interp::eval_expr`] / [`Interp::exec_stmt`] 的**错误冒泡处**调用：非 `Call` 节点
    /// （字段 / 下标 / 一元 / 二元 / 语句级错误等）不经过 [`Interp::call_user`] 的「进入 Call
    /// 先把当前帧 `span` 更新为调用点」路径，若不覆盖则会停留在帧初始 `span`，使 traceback
    /// 位置过期（P3 验收 bug-20260924-04）。`Io` 等 `span = None` 的错误不改变帧 `span`。
    ///
    /// 错误最深处的 `span` 即「引发错误的最小 AST 节点」；错误沿调用链冒泡时该 `span` 不变，
    /// 故重复覆盖到同一值是无害的（`call_user` 出错时不弹帧，当前帧恒为最内层帧）。
    fn note_error_span(&mut self, e: &LzError) {
        if self.modules.is_some() && self.fault_source.is_none() { self.fault_source = self.trace_sources.last().copied(); }
        if let Some(span) = e.span() {
            if let Some(top) = self.trace.last_mut() {
                top.span = span;
            }
        }
    }

    // -----------------------------------------------------------------------
    // 名字解析
    // -----------------------------------------------------------------------

    /// 读名字：`env` 链（不含 globals）→ 捕获 cell → globals。均内→外。
    fn lookup(&self, scope: &Scope, name: &str) -> Option<Value> {
        let mut cur: Option<Rc<RefCell<Env>>> = Some(Rc::clone(&scope.env));
        while let Some(e) = cur {
            if Rc::ptr_eq(&e, &self.globals) {
                break;
            }
            if let Some(i) = e.borrow().local_index(name) {
                return e.borrow().get_local(i);
            }
            cur = e.borrow().parent();
        }
        for captured in scope.captured.iter() {
            if captured.name.as_ref() == name {
                return Some(captured.cell.borrow().clone());
            }
        }
        let gi = self.globals.borrow().local_index(name);
        gi.and_then(|i| self.globals.borrow().get_local(i))
    }

    /// 写名字（原地；捕获变量写共享 cell）。返回三态结果（[`AssignOutcome`]）：
    ///
    /// - 沿 env 链 / 捕获 cell / globals **内→外**解析名字；
    /// - 命中**不可变 `let`** 绑定 → [`AssignOutcome::Immutable`]（**不写入**）；
    /// - 命中可变绑定（`var` / 形参 / `for` 变量 / `fn` / `struct` 名）→ 写入并返回
    ///   [`AssignOutcome::Assigned`]；
    /// - 全部未命中 → [`AssignOutcome::NotFound`]。
    ///
    /// `let` 只锁重绑定、不锁内容（`semantics.md` §4.5.2）：`a = v` 非法，但 `a[i] = v` /
    /// `s.k = v` 走容器原地修改路径（A1），不经本方法。
    fn assign_name(&self, scope: &Scope, name: &str, value: PendingAssignment) -> AssignOutcome {
        let mut cur: Option<Rc<RefCell<Env>>> = Some(Rc::clone(&scope.env));
        while let Some(e) = cur {
            if Rc::ptr_eq(&e, &self.globals) {
                break;
            }
            // RefCell 陷阱：先取 `idx` 结束借用，再做可变性查询 / 写入。
            let binding = e.borrow().local_binding_kind(name);
            if let Some((i, kind)) = binding {
                if !kind.is_mutable() {
                    return AssignOutcome::Immutable(kind);
                }
                value.store(|| e.borrow().get_local(i), |v| { e.borrow_mut().set_local(i, v); });
                return AssignOutcome::Assigned;
            }
            cur = e.borrow().parent();
        }
        for captured in scope.captured.iter() {
            if captured.name.as_ref() == name {
                if !captured.kind.is_mutable() {
                    return AssignOutcome::Immutable(captured.kind);
                }
                value.store(|| Some(captured.cell.borrow().clone()), |v| *captured.cell.borrow_mut() = v);
                return AssignOutcome::Assigned;
            }
        }
        let binding = self.globals.borrow().local_binding_kind(name);
        if let Some((i, kind)) = binding {
            if !kind.is_mutable() {
                return AssignOutcome::Immutable(kind);
            }
            value.store(|| self.globals.borrow().get_local(i), |v| { self.globals.borrow_mut().set_local(i, v); });
            return AssignOutcome::Assigned;
        }
        AssignOutcome::NotFound
    }

    // -----------------------------------------------------------------------
    // 旧可见链（测试辅助；V2 `; … ;` 使用写入日志）
    // -----------------------------------------------------------------------

    /// 收集当前**可见名字链**（§3.6）：作用域链**内→外**、同层按**声明序 = slot 升序**、
    /// **遮蔽去重**（同名只取最内层，每名字恰好一行）。
    ///
    /// 顺序 = 名字解析顺序：块 / 函数帧链（不含 globals，内→外）→ 闭包捕获 cell → 模块顶层。
    /// 与 [`crate::env::ScopeDebugTable::visible_slots`]（契约 §10.5 的 `ScopeDebug` 链遍历）
    /// 语义一致：运行时 `Env` 的 per-scope 名字表以**声明序**组织（即 slot 升序），本方法沿
    /// 词法链内→外行走并去重，等价于沿 `ScopeDebug` 的 `parent` 链内→外遍历。
    #[cfg(test)]
    fn visible_entries(&self, scope: &Scope) -> Vec<(Rc<str>, Value)> {
        let mut seen: Vec<String> = Vec::new();
        let mut out: Vec<(Rc<str>, Value)> = Vec::new();

        // 1) 块 / 函数帧链（内→外），不含 globals。
        let mut cur: Option<Rc<RefCell<Env>>> = Some(Rc::clone(&scope.env));
        while let Some(e) = cur {
            if Rc::ptr_eq(&e, &self.globals) {
                break;
            }
            let bindings = e.borrow().bindings(); // 声明序（slot 升序）
            for (pos, (n, idx)) in bindings.iter().enumerate() {
                // 同作用域同名：只取**最后**定义（有效遮蔽，与 `Env::local_index` 一致）。
                let is_last = !bindings[pos + 1..].iter().any(|(m, _)| m == n);
                if is_last && !seen.iter().any(|s| s == n) {
                    if let Some(v) = e.borrow().get_local(*idx) {
                        seen.push(n.clone());
                        out.push((Rc::from(n.as_str()), v));
                    }
                }
            }
            cur = e.borrow().parent();
        }

        // 2) 闭包捕获 cell（定义作用域的外层自由变量）。
        for captured in scope.captured.iter() {
            if !seen.iter().any(|s| s == captured.name.as_ref()) {
                seen.push(captured.name.to_string());
                out.push((Rc::clone(&captured.name), captured.cell.borrow().clone()));
            }
        }

        // 3) 模块顶层（最外层）。
        let gbind = self.globals.borrow().bindings();
        for (pos, (n, idx)) in gbind.iter().enumerate() {
            let is_last = !gbind[pos + 1..].iter().any(|(m, _)| m == n);
            if is_last && !seen.iter().any(|s| s == n) {
                if let Some(v) = self.globals.borrow().get_local(*idx) {
                    seen.push(n.clone());
                    out.push((Rc::from(n.as_str()), v));
                }
            }
        }
        out
    }

    // -----------------------------------------------------------------------
    // 闭包创建（A2 捕获）
    // -----------------------------------------------------------------------

    /// 创建函数 / 闭包值：沿 env 链（**不含 globals**）捕获具名局部为 cell，再继承父捕获。
    fn make_closure(
        &mut self,
        name: Option<&str>,
        params: Vec<String>,
        body: Body,
        scope: &Scope,
        allocation_span: Span,
    ) -> R<Value> {
        if self.repl_func_limit.is_some_and(|limit| self.next_func_id>limit) {
            let error=crate::error::execution_limit(crate::error::ExecutionLimitReason::ReplCapacity,allocation_span);
            self.note_error_span(&error);return Err(error);
        }
        let mut captured: Vec<CapturedVar> = Vec::new();
        let mut cur: Option<Rc<RefCell<Env>>> = Some(Rc::clone(&scope.env));
        while let Some(e) = cur {
            if Rc::ptr_eq(&e, &self.globals) {
                break;
            }
            let entries = e.borrow().named_bindings();
            let home_label = e.borrow().label();
            for (n, idx, kind) in entries {
                if captured.iter().any(|c| c.name.as_ref() == n.as_str()) {
                    continue;
                }
                if let Some(cell) = e.borrow_mut().capture_local(idx) {
                    captured.push(CapturedVar {
                        name: Rc::from(n.as_str()),
                        cell,
                        kind,
                        home_label: Arc::clone(&home_label),
                    });
                }
            }
            cur = e.borrow().parent();
        }
        // 继承父闭包的捕获（内层 env 名字已优先占位）。
        for parent in scope.captured.iter() {
            if captured.iter().any(|c| c.name.as_ref() == parent.name.as_ref()) {
                continue;
            }
            captured.push(CapturedVar {
                name: Rc::clone(&parent.name),
                cell: Rc::clone(&parent.cell),
                kind: parent.kind,
                home_label: Arc::clone(&parent.home_label),
            });
        }
        let func_id = self.next_func_id;
        self.next_func_id += 1;
        // 函数表：`func_id → 名字`（`None` = 匿名 `<fn>`），报错时反查（§10.3）。
        self.func_names.push(name.map(Rc::from));
        let user = UserFn {
            home_module: self.active_module,
            params,
            body,
            captured: Rc::new(captured),
            func_id,
            self_val: scope.self_val.clone(),
        };
        // `def_scope` 为旧可见链占位（测试辅助）；V2 调试标签用 `Closure.label` 与 `home_label`。
        Ok(Value::function(Closure::user(
            name.map(Rc::from),
            Rc::new(ScopeChain::empty()),
            Rc::new(user),
        )))
    }

    // -----------------------------------------------------------------------
    // 语句执行
    // -----------------------------------------------------------------------

    /// 顺序执行语句序列，返回**最后一条**语句的控制流（其 `Value` 即块值）。
    fn exec_stmts(&mut self, stmts: &[Stmt], scope: &Scope) -> R<Flow> {
        let mut last = Flow::Value(Value::Nil);
        for st in stmts {
            last = self.exec_stmt(st, scope)?;
            if !matches!(last, Flow::Value(_)) {
                return Ok(last);
            }
        }
        Ok(last)
    }

    fn exec_stmt(&mut self, stmt: &Stmt, scope: &Scope) -> R<Flow> {
        // A1：DebugScope 本身不计步；体内节点照常 poll（V2 §3.3 / semantics §3.6 #12）。
        if !matches!(stmt.node, StmtKind::DebugScope { .. }) {
            self.poll(stmt.span)?;
        }
        match self.exec_stmt_inner(stmt, scope) {
            Ok(flow) => Ok(flow),
            Err(e) => {
                self.note_error_span(&e);
                Err(e)
            }
        }
    }

    /// [`Interp::exec_stmt`] 的执行体（不含帧 `span` 覆盖）。
    fn validate_record_bindings(bindings:&[RecordBinding],span:Span)->R<()> {
        if bindings.is_empty(){
            return Err(Box::new(LzError::Syntax{msg:crate::error::SyntaxMsg::UnexpectedToken{
                expected:"记录字段".into(),got:"}".into(),
            },span}));
        }
        let mut seen=std::collections::HashSet::new();
        for binding in bindings {
            if !seen.insert(binding.name.as_str()){
                return Err(Box::new(LzError::Syntax{
                    msg:crate::error::SyntaxMsg::RecordDuplicate{name:binding.name.clone()},
                    span:binding.name_span,
                }));
            }
        }
        Ok(())
    }

    fn exec_stmt_inner(&mut self, stmt: &Stmt, scope: &Scope) -> R<Flow> {
        match &stmt.node {
            StmtKind::Decl {
                mutable,
                name,
                init,
            } => {
                let v = match self.eval_expr(init, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                let kind = if *mutable { BindingKind::Var } else { BindingKind::Let };
                let logged = self.debug_is_active().then(|| v.clone());
                scope.env.borrow_mut().define_named_kind(name, v, kind);
                if let Some(value) = logged {
                    let label = scope.env.borrow().label();
                    self.debug_write(name, &value, &label);
                }
                Ok(Flow::Value(Value::Nil))
            }
            StmtKind::RecordDecl { bindings, init } => {
                Self::validate_record_bindings(bindings, stmt.span)?;
                let source=match self.eval_expr(init,scope)? {
                    Flow::Value(value)=>value,
                    flow=>return Ok(flow),
                };
                let Value::Struct(object)=source else {
                    let actual=if matches!(source,Value::StructDef(_)) {
                        "struct definition"
                    } else {source.type_name()};
                    return Err(type_error(TypeMsg::RecordSource{actual:actual.into()},stmt.span));
                };
                let mut prepared=Vec::with_capacity(bindings.len());
                {
                    let fields=object.borrow();
                    for binding in bindings {
                        let value=fields.get(&binding.name)
                            .ok_or_else(||field_error(binding.name.clone(),binding.name_span))?;
                        let expected=match binding.expected {
                            RecordType::Int=>"int",RecordType::Float=>"float",
                            RecordType::String=>"string",RecordType::Bool=>"bool",
                        };
                        let valid=matches!((binding.expected,value),
                            (RecordType::Int,Value::Int(_)) |
                            (RecordType::Float,Value::Float(_)) |
                            (RecordType::String,Value::Str(_)) |
                            (RecordType::Bool,Value::Bool(_)));
                        if !valid {
                            return Err(type_error(TypeMsg::RecordField{
                                name:binding.name.clone(),expected:expected.into(),
                                actual:value.type_name().into(),
                            },binding.name_span));
                        }
                        prepared.push((binding.name.clone(),value.clone()));
                    }
                }
                self.line_native_poll(stmt.span)?;
                let logged = self.debug_is_active().then(|| prepared.clone());
                scope.env.borrow_mut().define_immutable_batch(prepared);
                if let Some(entries) = logged {
                    let label = scope.env.borrow().label();
                    for (name, value) in entries {
                        self.debug_write(&name, &value, &label);
                    }
                }
                Ok(Flow::Value(Value::Nil))
            }
            StmtKind::Assign { target, op, value } => {
                self.exec_assign(target, *op, value, scope)
            }
            StmtKind::FnDecl(fd) => {
                self.declare_fn(fd, scope, stmt.span)?;
                Ok(Flow::Value(Value::Nil))
            }
            StmtKind::StructDecl(sd) => {
                self.declare_struct(sd, scope, stmt.span)?;
                Ok(Flow::Value(Value::Nil))
            }
            // `if` 是表达式（§1）：作为语句时其值即块值（供函数体以 `if` 收尾）。
            StmtKind::If(e) => self.eval_expr(e, scope),
            StmtKind::While { cond, body } => self.exec_while(cond, body, scope),
            StmtKind::For { var, iter, body } => self.exec_for(var, iter, body, scope),
            StmtKind::Return(opt) => {
                let v = match opt {
                    Some(e) => match self.eval_expr(e, scope)? {
                        Flow::Value(v) => v,
                        f => return Ok(f),
                    },
                    None => Value::Nil,
                };
                Ok(Flow::Return(v))
            }
            StmtKind::Break => Ok(Flow::Break),
            StmtKind::Continue => Ok(Flow::Continue),
            // 调试范围：进入 Region；无条件弹出；仅正常 Flow::Value 打印（V2 §3.3/§4.2）。
            StmtKind::DebugScope { body, close_span } => {
                let journal = Rc::new(RefCell::new(Journal::new(Rc::clone(&self.active_file))));
                self.debug.push(DebugEntry::Region(Rc::clone(&journal)));
                let flow = self.exec_stmts(body, scope);
                let popped = self.debug.pop();
                debug_assert!(matches!(popped, Some(DebugEntry::Region(_))));
                match flow {
                    Ok(Flow::Value(value)) => {
                        let entries = journal.borrow().entries();
                        let text = render_debug(&entries);
                        if !text.is_empty() {
                            if let Err(e) = builtins::write_debug(&text, *close_span) {
                                self.note_error_span(&e);
                                return Err(e);
                            }
                        }
                        Ok(Flow::Value(value))
                    }
                    other => other,
                }
            }
            // `enum` 声明：不可变模块级绑定（parser 已保证顶层）。
            StmtKind::EnumDecl(decl) => {
                let members = decl
                    .members
                    .iter()
                    .map(|m| (Rc::from(m.name.as_str()), Rc::from(m.value.as_str())))
                    .collect();
                let value = Value::enum_namespace(Rc::from(decl.name.as_str()), members);
                scope
                    .env
                    .borrow_mut()
                    .define_named_kind(&decl.name, value, BindingKind::Enum);
                Ok(Flow::Value(Value::Nil))
            }
            StmtKind::ImportDecl(_) | StmtKind::ExportDecl(_) => if self.modules.is_some() { Ok(Flow::Value(Value::Nil)) } else { Err(Box::new(LzError::Syntax {
                msg: crate::error::SyntaxMsg::ModuleExecutionUnavailable, span: stmt.span,
            })) },
            StmtKind::Expr(e) => self.eval_expr(e, scope),
        }
    }

    /// 执行块：新建**子作用域**并顺序执行，返回最后语句的 `Flow`（其 `Value` 即块值）。
    fn exec_block(&mut self, block: &Block, scope: &Scope) -> R<Flow> {
        let child = if self.debug_capable {
            scope.child_labeled(Arc::clone(&block.label))
        } else {
            scope.child_unlabeled()
        };
        self.exec_stmts(&block.stmts, &child)
    }

    /// 块内是否直接（含经 DebugScope 透明）产生局部绑定；普通嵌套块不递归。
    fn stmt_binds_locals(stmt: &Stmt) -> bool {
        match &stmt.node {
            StmtKind::Decl { .. }
            | StmtKind::RecordDecl { .. }
            | StmtKind::FnDecl(_)
            | StmtKind::StructDecl(_) => true,
            StmtKind::DebugScope { body, .. } => body.iter().any(Self::stmt_binds_locals),
            _ => false,
        }
    }

    /// `while cond body`：每轮求值条件；每轮**新块作用域**（§4.5.3）。
    fn exec_while(&mut self, cond: &Expr, body: &Block, scope: &Scope) -> R<Flow> {
        // 仅直接声明在此块创建绑定；DebugScope 透明，必须递归其 body；嵌套块自行管理。
        let binds_locals = body.stmts.iter().any(Self::stmt_binds_locals);
        loop {
            let c = match self.eval_expr(cond, scope)? {
                Flow::Value(v) => v,
                f => return Ok(f),
            };
            if !as_condition(&c, cond.span)? {
                break;
            }
            let flow = if binds_locals { self.exec_block(body, scope)? }
                else { self.exec_stmts(&body.stmts, scope)? };
            match flow {
                Flow::Value(_) => {}
                Flow::Break => break,
                Flow::Continue => continue,
                Flow::Return(v) => return Ok(Flow::Return(v)),
            }
        }
        Ok(Flow::Value(Value::Nil))
    }

    /// `for var in iter body`：迭代开始**取快照**（§4.5.4 / B2 / B3）。
    ///
    /// array → 元素浅快照；struct → **数据字段键**按 UTF-8 字节序快照。每轮新子作用域并
    /// 绑定 `var`（**各自独立 cell**，§4.5.3）。
    fn exec_for(&mut self, var: &str, iter: &Expr, body: &Block, scope: &Scope) -> R<Flow> {
        let it = match self.eval_expr(iter, scope)? {
            Flow::Value(v) => v,
            f => return Ok(f),
        };
        let items: Vec<Value> = match &it {
            Value::Array(a) => a.borrow().to_vec(),
            Value::Struct(s) => s
                .borrow()
                .data_fields_sorted()
                .iter()
                .map(|&(k, _)| Value::string(k))
                .collect(),
            other => {
                return Err(bad_operands(
                    "for … in",
                    other.type_name(),
                    "array / struct",
                    iter.span,
                ))
            }
        };
        for item in items {
            let child = if self.debug_capable {
                scope.child_labeled(Arc::clone(&body.label))
            } else {
                scope.child_unlabeled()
            };
            child.env.borrow_mut().define_named_kind(var, item, BindingKind::For);
            match self.exec_stmts(&body.stmts, &child)? {
                Flow::Value(_) => {}
                Flow::Break => break,
                Flow::Continue => continue,
                Flow::Return(v) => return Ok(Flow::Return(v)),
            }
        }
        Ok(Flow::Value(Value::Nil))
    }

    /// 声明命名函数：预绑定占位 → 建闭包（捕获自身名）→ 写回闭包（支持递归）。
    fn declare_fn(&mut self, fd: &FnDecl, scope: &Scope, span:Span) -> R<()> {
        scope
            .env
            .borrow_mut()
            .define_named_kind(&fd.name, Value::Nil, BindingKind::Fn);
        let cl = self.make_closure(Some(&fd.name), fd.params.clone(), fd.body.clone(), scope, span)?;
        let idx = scope.env.borrow().local_index(&fd.name);
        if let Some(i) = idx {
            scope.env.borrow_mut().set_local(i, cl);
        }
        Ok(())
    }

    /// 声明 struct 模板：为每个方法建函数值，字段默认值表达式按声明序存档（§4.5.8）。
    fn declare_struct(&mut self, sd: &StructDecl, scope: &Scope, span:Span) -> R<()> {
        scope
            .env
            .borrow_mut()
            .define_named_kind(&sd.name, Value::Nil, BindingKind::Struct);
        let mut fields = Vec::new();
        let mut methods = Vec::new();
        for m in &sd.members {
            match m {
                StructMember::Field(fi) => {
                    fields.push((Rc::from(fi.name.as_str()), fi.value.clone()))
                }
                StructMember::Method(fd) => {
                    let cl = self.make_closure(
                        Some(&fd.name),
                        fd.params.clone(),
                        fd.body.clone(),
                        scope,
                        span,
                    )?;
                    if let Value::Func(rc) = cl {
                        methods.push((Rc::from(fd.name.as_str()), rc));
                    }
                }
            }
        }
        let def = if self.modules.is_some() {
            let dummy=self.make_closure(Some(&format!("{}::<defaults>",sd.name)),vec![],Body::Block(Block::new(Span::START,vec![])),scope,span)?;
            let Value::Func(cl)=dummy else {unreachable!()};let u=cl.user.as_ref().unwrap();
            Value::struct_template_in_context(sd.name.as_str(),fields,methods,crate::value::TemplateContext{home_module:u.home_module,captured:Rc::clone(&u.captured),self_val:u.self_val.clone(),defaults_func_id:u.func_id})
        } else { Value::struct_template(sd.name.as_str(), fields, methods) };
        let idx = scope.env.borrow().local_index(&sd.name);
        if let Some(i) = idx {
            scope.env.borrow_mut().set_local(i, def);
        }
        Ok(())
    }

    // -----------------------------------------------------------------------
    // 赋值（含复合；A1 原地修改）
    // -----------------------------------------------------------------------

    // 先按语言顺序求目标和右值；纯 push 的缓冲复用仍通过统一名字写入路径提交。
    fn exec_assign(
        &mut self,
        target: &Lvalue,
        op: AssignOp,
        value: &Expr,
        scope: &Scope,
    ) -> R<Flow> {
        // ---- 无后缀：变量重绑定 ----
        if target.path.is_empty() {
            let current = match &target.base {
                LvalueBase::Name(n) => self
                    .lookup(scope, n)
                    .ok_or_else(|| name_error(n.clone(), target.span))?,
                LvalueBase::SelfValue => scope
                    .self_val
                    .clone()
                    .ok_or_else(|| name_error("self".to_string(), target.span))?,
            };
            let push_candidate = op == AssignOp::Assign && matches!((&target.base, &value.node),
                (LvalueBase::Name(target_name), ExprKind::Call { callee, args })
                if matches!(&callee.node, ExprKind::Ident(name) if name == "push") && args.len() == 2
                    && matches!(&args[1].node, ExprKind::Ident(name) if name == target_name));
            let newv = if push_candidate {
                drop(current);
                match self.eval_push_assignment(value, scope)? {
                    Step::Done(v) => v,
                    Step::Flow(f) => return Ok(f),
                }
            } else {
                match self.eval_rhs(op, Some(current), value, scope, target.span)? {
                    Step::Done(v) => PendingAssignment::Ready(v),
                    Step::Flow(f) => return Ok(f),
                }
            };
            let outcome = match &target.base {
                LvalueBase::Name(n) => self.assign_name(scope, n, newv),
                LvalueBase::SelfValue => AssignOutcome::NotFound,
            };
            match outcome {
                AssignOutcome::Assigned => {
                    if let LvalueBase::Name(n) = &target.base {
                        if self.debug_is_active() {
                            if let Some((kind, label)) = self.resolve_binding(scope, n) {
                                if kind.is_logged() {
                                    let value = self.lookup(scope, n).unwrap_or(Value::Nil);
                                    self.debug_write(n, &value, &label);
                                }
                            }
                        }
                    }
                }
                AssignOutcome::Immutable(kind) => {
                    let nm = match &target.base {
                        LvalueBase::Name(n) => n.clone(),
                        LvalueBase::SelfValue => "self".to_string(),
                    };
                    let msg = match kind {
                        BindingKind::Enum => TypeMsg::EnumRebind { name: nm },
                        BindingKind::Import => TypeMsg::ImportRebind { name: nm },
                        _ => TypeMsg::ImmutableRebind { name: nm },
                    };
                    return Err(type_error(msg, target.span));
                }
                AssignOutcome::NotFound => {
                    let nm = match &target.base {
                        LvalueBase::Name(n) => n.clone(),
                        LvalueBase::SelfValue => "self".to_string(),
                    };
                    return Err(name_error(nm, target.span));
                }
            }
            return Ok(Flow::Value(Value::Nil));
        }

        // ---- 有后缀：容器原地修改（A1） ----
        let root_name = match &target.base {
            LvalueBase::Name(n) => Some(n.clone()),
            LvalueBase::SelfValue => None,
        };
        let mut current = match &target.base {
            LvalueBase::Name(n) => self
                .lookup(scope, n)
                .ok_or_else(|| name_error(n.clone(), target.span))?,
            LvalueBase::SelfValue => scope
                .self_val
                .clone()
                .ok_or_else(|| name_error("self".to_string(), target.span))?,
        };
        let last = target.path.len() - 1;
        // §8.2：插入符指向「引发错误的最小 AST 节点的首字符」。对下标 / 字段访问，**读取**
        // 路径（`ExprKind::Index` / `Field` 节点）的 span 取**基座起始**（parser
        // `parse_postfix` 不变量），故**写入**路径也须用基座 span（`target.span` = 基座 token
        // 起始），而非下标节的 `[` / `.` 位置（obs-B-03：同一访问读写两形态 column 须一致）。
        let err_span = target.span;
        // 中间段：逐段解析到「最终容器」。
        for seg in &target.path[..last] {
            current = match self.read_segment(&current, seg, err_span, scope)? {
                Step::Done(v) => v,
                Step::Flow(f) => return Ok(f),
            };
        }
        // §4.5.1：先求最终段的键（下标表达式），再求 rhs。
        let seg = &target.path[last];
        let key = match &seg.kind {
            LvalueSegKind::Field(k) => Key::Field(Rc::from(k.as_str())),
            LvalueSegKind::Index(e) => match self.eval_expr(e, scope)? {
                Flow::Value(v) => Key::Index(v),
                f => return Ok(f),
            },
        };
        // 复合赋值需先读当前值（`=` 不必，允许 struct 动态加字段）。
        let current_val = if op == AssignOp::Assign {
            None
        } else {
            Some(self.read_final(&current, &key, err_span)?)
        };
        let newv = match self.eval_rhs(op, current_val, value, scope, target.span)? {
            Step::Done(v) => v,
            Step::Flow(f) => return Ok(f),
        };
        self.write_final(&current, &key, newv, err_span)?;
        if let Some(root) = root_name {
            if self.debug_is_active() {
                if let Some((kind, label)) = self.resolve_binding(scope, &root) {
                    if kind.is_logged() {
                        let value = self.lookup(scope, &root).unwrap_or(Value::Nil);
                        self.debug_write(&root, &value, &label);
                    }
                }
            }
        }
        Ok(Flow::Value(Value::Nil))
    }

    // 保留正常调用的预算、遮蔽和实参求值顺序，坏数组先产生内置参数诊断。
    fn eval_push_assignment(&mut self, expr: &Expr, scope: &Scope) -> R<Step<PendingAssignment>> {
        self.poll(expr.span)?;
        let result = (|| {
            let ExprKind::Call { callee, args } = &expr.node else { unreachable!() };
            if self.lookup(scope, "push").is_some() {
                return self.eval_call(expr, callee, args, scope).map(|flow| match flow {
                    Flow::Value(value) => Step::Done(PendingAssignment::Ready(value)),
                    flow => Step::Flow(flow),
                });
            }
            let mut values = match self.eval_args(args, scope)? {
                Step::Done(values) => values,
                Step::Flow(flow) => return Ok(Step::Flow(flow)),
            };
            if !matches!(&values[1], Value::Array(_)) {
                return builtins::call("push", &values, expr.span).map(|value| Step::Done(PendingAssignment::Ready(value)));
            }
            let Value::Array(array) = values.pop().unwrap() else { unreachable!() };
            let element = values.pop().unwrap();
            Ok(Step::Done(PendingAssignment::Push { element, array }))
        })();
        if let Err(error) = &result { self.note_error_span(error); }
        result
    }

    /// 求 RHS 并按 `op` 合成新值（`=` 直接取 RHS；其余读旧值后二元运算）。
    fn eval_rhs(
        &mut self,
        op: AssignOp,
        current: Option<Value>,
        value: &Expr,
        scope: &Scope,
        span: Span,
    ) -> R<Step<Value>> {
        let rv = match self.eval_expr(value, scope)? {
            Flow::Value(v) => v,
            f => return Ok(Step::Flow(f)),
        };
        let out = match op {
            AssignOp::Assign => rv,
            other => {
                let cur = current.expect("复合赋值必有当前值");
                let bop = match other {
                    AssignOp::AddAssign => BinaryOp::Add,
                    AssignOp::SubAssign => BinaryOp::Sub,
                    AssignOp::MulAssign => BinaryOp::Mul,
                    AssignOp::DivAssign => BinaryOp::Div,
                    AssignOp::RemAssign => BinaryOp::Rem,
                    AssignOp::Assign => unreachable!(),
                };
                apply_binary(bop, cur, rv, span)?
            }
        };
        Ok(Step::Done(out))
    }

    /// 解析 lvalue 的**中间段**（字段 / 下标读取），用于走到最终容器。
    ///
    /// `err_span` 为**基座 span**（`target.span`）：字段 / 下标错误位置须指向基座首字符，
    /// 与读取路径一致（obs-B-03 / §8.2）。
    fn read_segment(
        &mut self,
        cur: &Value,
        seg: &LvalueSeg,
        err_span: Span,
        scope: &Scope,
    ) -> R<Step<Value>> {
        match &seg.kind {
            LvalueSegKind::Field(k) => Ok(Step::Done(self.get_field(cur, k, err_span)?)),
            LvalueSegKind::Index(e) => match self.eval_expr(e, scope)? {
                Flow::Value(iv) => Ok(Step::Done(self.index_read(cur, &iv, err_span)?)),
                f => Ok(Step::Flow(f)),
            },
        }
    }

    // -----------------------------------------------------------------------
    // 表达式求值
    // -----------------------------------------------------------------------

    /// 求值一个表达式（**错误冒泡时**把当前帧 `span` 覆盖为该错误的 `span`，§10.3 N1）。
    ///
    /// 见 [`Interp::note_error_span`]：保证运行期错误（字段 / 下标 / 一元 / 二元 / 作实参求值等
    /// **非 `Call`** 节点）的 traceback 指向引发错误的**最小 AST 节点**，而非停留在帧初始
    /// `span`（P3 验收 bug-20260924-04）。
    fn eval_expr(&mut self, expr: &Expr, scope: &Scope) -> R<Flow> {
        self.poll(expr.span)?;
        match self.eval_expr_inner(expr, scope) {
            Ok(flow) => Ok(flow),
            Err(e) => {
                self.note_error_span(&e);
                Err(e)
            }
        }
    }

    /// [`Interp::eval_expr`] 的求值体（不含帧 `span` 覆盖）。
    fn eval_expr_inner(&mut self, expr: &Expr, scope: &Scope) -> R<Flow> {
        let span = expr.span;
        match &expr.node {
            ExprKind::Int(i) => Ok(Flow::Value(Value::Int(*i))),
            ExprKind::Float(x) => Ok(Flow::Value(Value::Float(*x))),
            ExprKind::Str(s) => Ok(Flow::Value(Value::string(s.clone()))),
            ExprKind::Bool(b) => Ok(Flow::Value(Value::Bool(*b))),
            ExprKind::Nil => Ok(Flow::Value(Value::Nil)),
            ExprKind::Interp(is) => self.eval_interp(is, span, scope),
            ExprKind::Ident(name) => match self.lookup(scope, name) {
                Some(v) => Ok(Flow::Value(v)),
                None if name == "argv" => Ok(Flow::Value(self.argv_function.clone())),
                None => Err(name_error(name.clone(), span)),
            },
            ExprKind::SelfRef => match &scope.self_val {
                Some(v) => Ok(Flow::Value(v.clone())),
                None => Err(name_error("self".to_string(), span)),
            },
            ExprKind::Array(items) => {
                let mut out = Vec::with_capacity(items.len());
                for it in items {
                    match self.eval_expr(it, scope)? {
                        Flow::Value(v) => out.push(v),
                        f => return Ok(f),
                    }
                }
                Ok(Flow::Value(Value::array(out)))
            }
            ExprKind::StructLit(sl) => self.eval_struct_lit(sl, span, scope),
            ExprKind::Field { object, name } => {
                let obj = match self.eval_expr(object, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                Ok(Flow::Value(self.get_field(&obj, name, span)?))
            }
            ExprKind::Index { object, index } => {
                let obj = match self.eval_expr(object, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                let iv = match self.eval_expr(index, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                Ok(Flow::Value(self.index_read(&obj, &iv, span)?))
            }
            ExprKind::Call { callee, args } => self.eval_call(expr, callee, args, scope),
            ExprKind::CallNamed { callee, args, named, pipe } => {
                self.eval_call_named(expr, callee, args, named, pipe.as_ref(), scope)
            }
            ExprKind::Switch { scrutinee, arms, default } => {
                self.eval_switch(scrutinee, arms, default.as_ref(), span, scope)
            }
            ExprKind::Unary { op, operand } => {
                let v = match self.eval_expr(operand, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                Ok(Flow::Value(apply_unary(*op, v, span)?))
            }
            ExprKind::Binary { op, left, right } => {
                let l = match self.eval_expr(left, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                let r = match self.eval_expr(right, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                Ok(Flow::Value(apply_binary(*op, l, r, span)?))
            }
            ExprKind::Logical { op, left, right } => {
                self.eval_logical(*op, left, right, span, scope)
            }
            ExprKind::If(ifx) => self.eval_if(ifx, span, scope),
            ExprKind::Lambda(l) => Ok(Flow::Value(self.make_closure(
                None,
                l.params.clone(),
                l.body.clone(),
                scope,
                span,
            )?)),
        }
    }

    /// `&&` / `||`：两侧与结果均须 `bool`；**短路**（§4.5.1）。
    fn eval_logical(
        &mut self,
        op: LogicalOp,
        left: &Expr,
        right: &Expr,
        span: Span,
        scope: &Scope,
    ) -> R<Flow> {
        let l = match self.eval_expr(left, scope)? {
            Flow::Value(v) => v,
            f => return Ok(f),
        };
        let lb = as_condition(&l, span)?;
        match op {
            LogicalOp::And => {
                if !lb {
                    return Ok(Flow::Value(Value::Bool(false)));
                }
            }
            LogicalOp::Or => {
                if lb {
                    return Ok(Flow::Value(Value::Bool(true)));
                }
            }
        }
        let r = match self.eval_expr(right, scope)? {
            Flow::Value(v) => v,
            f => return Ok(f),
        };
        Ok(Flow::Value(Value::Bool(as_condition(&r, span)?)))
    }

    /// `if` 表达式：只求被选中分支；块值 = 分支块最后一条表达式语句的值（§1 / §4.5.1）。
    fn eval_if(&mut self, ifx: &IfExpr, span: Span, scope: &Scope) -> R<Flow> {
        let c = match self.eval_expr(&ifx.cond, scope)? {
            Flow::Value(v) => v,
            f => return Ok(f),
        };
        if as_condition(&c, span)? {
            return self.exec_block(&ifx.then_block, scope);
        }
        match &ifx.else_branch {
            None => Ok(Flow::Value(Value::Nil)),
            Some(ElseBranch::Block(b)) => self.exec_block(b, scope),
            Some(ElseBranch::If(e)) => self.eval_expr(e, scope),
        }
    }

    /// `switch`：scrutinee 一次 → 全部标签求值 → typed HashSet 重复检查 → 首匹配。
    fn eval_switch(
        &mut self,
        scrutinee: &Expr,
        arms: &[SwitchArm],
        default: Option<&Block>,
        span: Span,
        scope: &Scope,
    ) -> R<Flow> {
        #[derive(Hash, PartialEq, Eq)]
        enum CaseKey { Int(i64), Str(String), Bool(bool), Nil }
        fn key(value: &Value) -> Option<CaseKey> {
            match value {
                Value::Int(i) => Some(CaseKey::Int(*i)),
                Value::Str(s) => Some(CaseKey::Str(s.as_str().to_string())),
                Value::Bool(b) => Some(CaseKey::Bool(*b)),
                Value::Nil => Some(CaseKey::Nil),
                _ => None,
            }
        }
        let scrutinee_value = match self.eval_expr(scrutinee, scope)? {
            Flow::Value(value) => value,
            flow => return Ok(flow),
        };
        if !matches!(scrutinee_value, Value::Int(_) | Value::Str(_) | Value::Bool(_) | Value::Nil) {
            return Err(type_error(
                TypeMsg::SwitchScrutineeNotScalar { t: scrutinee_value.type_name().to_string() },
                span,
            ));
        }
        // 先求全部标签（任何失败都不执行分支）；不 poll、不执行用户代码。
        let mut labels = Vec::with_capacity(arms.len());
        for arm in arms {
            let value = match &arm.value.kind {
                CaseValueKind::Int(i) => Value::Int(*i),
                CaseValueKind::Str(s) => Value::string(s.clone()),
                CaseValueKind::Bool(b) => Value::Bool(*b),
                CaseValueKind::Nil => Value::Nil,
                CaseValueKind::EnumMember { enum_name, member } => {
                    let base = self.lookup(scope, enum_name).ok_or_else(|| {
                        name_error(enum_name.clone(), arm.value.span)
                    })?;
                    let Value::EnumNs(def) = base else {
                        return Err(type_error(
                            TypeMsg::CaseBaseNotEnum { name: enum_name.clone() },
                            arm.value.span,
                        ));
                    };
                    let Some((_, value)) = def.members.iter().find(|(name, _)| name.as_ref() == member) else {
                        return Err(field_enum(enum_name.clone(), member.clone(), arm.value.span));
                    };
                    Value::string(value.as_ref())
                }
            };
            labels.push(value);
        }
        // 重复检查：typed key（int/bool/str/nil 不混键）；后出现者 span。
        let mut seen = HashSet::with_capacity(labels.len());
        for (arm, value) in arms.iter().zip(labels.iter()) {
            let duplicate = key(value).is_some_and(|key| !seen.insert(key));
            if duplicate {
                return Err(value_error(
                    ValueMsg::DuplicateCaseValue { value: value.to_string() },
                    arm.value.span,
                ));
            }
        }
        for (arm, value) in arms.iter().zip(labels.iter()) {
            if value.deep_eq(&scrutinee_value) {
                return self.exec_block(&arm.body, scope);
            }
        }
        if let Some(default) = default {
            return self.exec_block(default, scope);
        }
        Err(value_error(
            ValueMsg::SwitchNoMatch { value: scrutinee_value.to_string() },
            span,
        ))
    }

    /// 富字符串插值：各段从左到右；`${expr[:spec]}` 按格式说明符渲染（§2.8）。
    fn eval_interp(&mut self, is: &InterpString, span: Span, scope: &Scope) -> R<Flow> {
        let mut out = String::new();
        for part in &is.parts {
            match part {
                StrPart::Text(t) => out.push_str(t),
                StrPart::Expr { expr, format_spec } => {
                    let v = match self.eval_expr(expr, scope)? {
                        Flow::Value(v) => v,
                        f => return Ok(f),
                    };
                    out.push_str(&format_value(&v, format_spec.as_deref(), span)?);
                }
            }
        }
        Ok(Flow::Value(Value::string(out)))
    }

    /// struct 字面量 / 模板实例化（§4.5.8 平拷贝）。
    fn eval_struct_lit(&mut self, sl: &StructLit, span: Span, scope: &Scope) -> R<Flow> {
        let mut obj = StructObj::new();
        if let Some(tn) = &sl.type_name {
            let defv = self
                .lookup(scope, tn)
                .ok_or_else(|| name_error(tn.clone(), span))?;
            let def = match defv {
                Value::StructDef(d) => d,
                other => return Err(bad_operands("{}", other.type_name(), "struct 模板", span)),
            };
            // 模板字段默认值：按声明序**重新求值**（可变默认每实例各一份，§4.5.8）。
            let context=def.default_context.as_ref().filter(|_|!def.fields.is_empty());
            let saved=(self.active_module,Rc::clone(&self.globals),Rc::clone(&self.active_file));
            let defaults_scope;
            let use_scope=if let Some(c)=context {
                if self.depth>=RECURSION_LIMIT{return Err(recursion(self.depth+1,RECURSION_LIMIT,span));}
                if let Some(top)=self.trace.last_mut(){top.span=span;}
                self.depth+=1;
                self.set_active_module(c.home_module);
                self.globals=Rc::clone(&self.modules.as_ref().unwrap()[c.home_module.0 as usize].env);
                defaults_scope=Scope{env:Rc::clone(&self.globals),captured:Rc::clone(&c.captured),self_val:c.self_val.clone()};
                self.trace.push(TraceFrame{func_id:c.defaults_func_id,span:def.fields[0].1.span});
                self.trace_sources.push(self.modules.as_ref().unwrap()[c.home_module.0 as usize].source);
                &defaults_scope
            } else {scope};
            // 默认值词法上在声明处、不属于实例化点范围：压 Barrier；自开 Region 仍照常记账。
            let barrier = self.debug_capable && !self.debug.is_empty();
            if barrier { self.debug.push(DebugEntry::Barrier); }
            let outcome=(|| -> R<Flow> {
                for (fname,expr) in &def.fields {
                    if context.is_some(){if let Some(top)=self.trace.last_mut(){top.span=expr.span;}}
                    let v=match self.eval_expr(expr,use_scope)?{Flow::Value(v)=>v,f=>return Ok(f)};
                    obj.set(fname,v);
                }
                Ok(Flow::Value(Value::Nil))
            })();
            if barrier { let popped=self.debug.pop(); debug_assert!(matches!(popped, Some(DebugEntry::Barrier))); }
            if context.is_some(){
                self.active_module=saved.0;self.globals=saved.1;self.active_file=saved.2;
            }
            match outcome {Err(e)=>return Err(e),Ok(f)=>{
                if context.is_some(){self.trace.pop();self.trace_sources.pop();self.depth-=1;}
                if !matches!(f,Flow::Value(_)){return Ok(f);}
            }}
            // 方法随实例可用（函数值字段；A5 数据面不含）。
            for (mname, cl) in &def.methods {
                obj.set(mname, Value::Func(Rc::clone(cl)));
            }
        }
        // 字面字段：书写序；覆盖默认值或动态新增（§4.5.8）。
        for fi in &sl.fields {
            let v = match self.eval_expr(&fi.value, scope)? {
                Flow::Value(v) => v,
                f => return Ok(f),
            };
            obj.set(&fi.name, v);
        }
        Ok(Flow::Value(Value::Struct(Rc::new(RefCell::new(obj)))))
    }

    /// 调用表达式（管道已由 parser 脱糖为 `Call`，§10.6）。
    // 绑定名字优先于内置回落；实参求值中的控制流与错误直接向外传播。
    fn eval_call(
        &mut self,
        expr: &Expr,
        callee: &Expr,
        args: &[Expr],
        scope: &Scope,
    ) -> R<Flow> {
        let span = expr.span;
        // P3 验收 bug-20260924-05：管道脱糖产生的 `Call`（`|>`）在右侧非函数时
        // 应报 `TypeMsg::PipeRhsNotFunction`（`管道右侧必须是函数，得到 {t}`），
        // 而非通用的 `NotCallable`。判据见 [`is_pipe_desugared`]。
        let piped = is_pipe_desugared(expr.span, callee);
        match &callee.node {
            // `f(...)`：变量优先（可遮蔽同名内置），否则查内置表。
            ExprKind::Ident(name) => {
                if let Some(v) = self.lookup(scope, name) {
                    let argv = match self.eval_args(args, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    return self.call_func(v, argv, span, None, piped);
                }
                if name == "argv" {
                    let args = match self.eval_args(args, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    return self.call_func(self.argv_function.clone(), args, span, None, piped);
                }
                if name == "forEachLine" {
                    let argv=match self.eval_args(args,scope)?{Step::Done(v)=>v,Step::Flow(f)=>return Ok(f)};
                    return Ok(Flow::Value(self.for_each_line(&argv,span)?));
                }
                if name == "csvRead" || name == "csvGroupSum" {
                    let argv=match self.eval_args(args,scope)?{Step::Done(v)=>v,Step::Flow(f)=>return Ok(f)};
                    return Ok(Flow::Value(if name=="csvRead" {
                        self.csv_read(&argv,span)?
                    } else { self.csv_group_sum(&argv,span)? }));
                }
                if name == "httpRequest" {
                    let argv=match self.eval_args(args,scope)?{Step::Done(v)=>v,Step::Flow(f)=>return Ok(f)};
                    return Ok(Flow::Value(self.http_request(&argv,span)?));
                }
                if name == "exec" {
                    let argv=match self.eval_args(args,scope)?{Step::Done(v)=>v,Step::Flow(f)=>return Ok(f)};
                    return Ok(Flow::Value(self.exec_process(&argv,span)?));
                }
                if name == "attempt" {
                    let argv = match self.eval_args(args, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    return Ok(Flow::Value(self.attempt_call(&argv, span)?));
                }
                if builtins::is_builtin(name) {
                    let argv = match self.eval_args(args, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    // 位置红线：内置 Span 取**调用点**（`Call` 节点 span）。
                    //
                    // P3.9b：高阶内置（map/filter/reduce/sortBy/minBy/maxBy/each）需要「调用用户函数」
                    // 的能力——注入一个经 [`Interp::call_value`] 调用回调的闭包（窄 ABI，见 builtins
                    // 的 `Invoke`）。
                    // 缓存仅属于这一次高阶调用，嵌套调用拥有自己的缓存，活跃帧在执行前已取走。
                    let mut reusable_frame = None;
                    let mut invoke = |f: &Value, a: &[Value], s: Span| -> R<Value> {
                        match f {
                            Value::Func(cl) => self.call_user(cl, UserCallArgs::Borrowed(a), s, None, Some(&mut reusable_frame)),
                            _ => self.call_value(f, a, s),
                        }
                    };
                    return Ok(Flow::Value(builtins::call_with(
                        name, &argv, span, &mut invoke,
                    )?));
                }
                Err(name_error(name.clone(), callee.span))
            }
            // `recv.m(...)`：方法调用，绑定 `self` 为接收者（§3.7 / A5）。
            ExprKind::Field { object, name } => {
                let recv = match self.eval_expr(object, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                let func = self.get_field(&recv, name, callee.span)?;
                let argv = match self.eval_args(args, scope)? {
                    Step::Done(v) => v,
                    Step::Flow(f) => return Ok(f),
                };
                self.call_func(func, argv, span, Some(recv), false)
            }
            // `recv["m"](...)`：下标取到 struct 的字符串键字段（含方法字段）后调用，
            // 与 `recv.m(...)` 等价（§4.5：`s.k ≡ s["k"]`）——同样绑定 `self` 为接收者。
            // 仅 struct + string 键触发绑定；数组下标等其余被调表达式沿用通用路径。
            ExprKind::Index { object, index } => {
                let recv = match self.eval_expr(object, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                let iv = match self.eval_expr(index, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                if matches!(recv, Value::Struct(_)) && iv.as_str().is_some() {
                    let func = self.index_read(&recv, &iv, callee.span)?;
                    let argv = match self.eval_args(args, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    self.call_func(func, argv, span, Some(recv), false)
                } else {
                    let cv = self.index_read(&recv, &iv, callee.span)?;
                    let argv = match self.eval_args(args, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    self.call_func(cv, argv, span, None, piped)
                }
            }
            // 一般被调表达式（如 `arr[0](...)`、`(fn(){...})()`）。
            _ => {
                let cv = match self.eval_expr(callee, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                let argv = match self.eval_args(args, scope)? {
                    Step::Done(v) => v,
                    Step::Flow(f) => return Ok(f),
                };
                self.call_func(cv, argv, span, None, piped)
            }
        }
    }

    /// 带命名实参 / 管道注入的调用（V2 §33）。
    fn eval_call_named(
        &mut self,
        expr: &Expr,
        callee: &Expr,
        args: &[Expr],
        named: &[NamedArg],
        pipe: Option<&PipeInjection>,
        scope: &Scope,
    ) -> R<Flow> {
        let span = expr.span;
        let piped = pipe.is_some() || is_pipe_desugared(expr.span, callee);
        match &callee.node {
            ExprKind::Ident(name) => {
                if let Some(value) = self.lookup(scope, name) {
                    let argv = match self.eval_args(args, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    let pipe = match self.eval_pipe(pipe, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    let named = match self.eval_named(named, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    return self.call_named_value(value, argv, pipe, named, span, None, piped);
                }
                if name == "argv" {
                    let argv = match self.eval_args(args, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    let pipe = match self.eval_pipe(pipe, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    let named = match self.eval_named(named, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    return self.call_named_value(
                        self.argv_function.clone(), argv, pipe, named, span, None, piped,
                    );
                }
                if builtins::is_builtin(name) {
                    let argv = match self.eval_args(args, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    let pipe = match self.eval_pipe(pipe, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    let named = match self.eval_named(named, scope)? {
                        Step::Done(v) => v,
                        Step::Flow(f) => return Ok(f),
                    };
                    if !named.is_empty() {
                        return Err(type_error(
                            TypeMsg::BuiltinNoNamedArgs { name: name.clone() },
                            span,
                        ));
                    }
                    let mut argv = argv;
                    if let Some(value) = pipe {
                        argv.push(value);
                    }
                    return self.call_builtin_values(name, argv, span);
                }
                Err(name_error(name.clone(), callee.span))
            }
            ExprKind::Field { object, name } => {
                let recv = match self.eval_expr(object, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                let func = self.get_field(&recv, name, callee.span)?;
                let argv = match self.eval_args(args, scope)? {
                    Step::Done(v) => v,
                    Step::Flow(f) => return Ok(f),
                };
                let pipe = match self.eval_pipe(pipe, scope)? {
                    Step::Done(v) => v,
                    Step::Flow(f) => return Ok(f),
                };
                let named = match self.eval_named(named, scope)? {
                    Step::Done(v) => v,
                    Step::Flow(f) => return Ok(f),
                };
                self.call_named_value(func, argv, pipe, named, span, Some(recv), piped)
            }
            ExprKind::Index { object, index } => {
                let recv = match self.eval_expr(object, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                let iv = match self.eval_expr(index, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                let method = matches!(recv, Value::Struct(_)) && iv.as_str().is_some();
                let func = self.index_read(&recv, &iv, callee.span)?;
                let argv = match self.eval_args(args, scope)? {
                    Step::Done(v) => v,
                    Step::Flow(f) => return Ok(f),
                };
                let pipe = match self.eval_pipe(pipe, scope)? {
                    Step::Done(v) => v,
                    Step::Flow(f) => return Ok(f),
                };
                let named = match self.eval_named(named, scope)? {
                    Step::Done(v) => v,
                    Step::Flow(f) => return Ok(f),
                };
                let self_override = if method { Some(recv) } else { None };
                self.call_named_value(func, argv, pipe, named, span, self_override, piped)
            }
            _ => {
                let func = match self.eval_expr(callee, scope)? {
                    Flow::Value(v) => v,
                    f => return Ok(f),
                };
                let argv = match self.eval_args(args, scope)? {
                    Step::Done(v) => v,
                    Step::Flow(f) => return Ok(f),
                };
                let pipe = match self.eval_pipe(pipe, scope)? {
                    Step::Done(v) => v,
                    Step::Flow(f) => return Ok(f),
                };
                let named = match self.eval_named(named, scope)? {
                    Step::Done(v) => v,
                    Step::Flow(f) => return Ok(f),
                };
                self.call_named_value(func, argv, pipe, named, span, None, piped)
            }
        }
    }

    fn eval_pipe(
        &mut self,
        pipe: Option<&PipeInjection>,
        scope: &Scope,
    ) -> R<Step<Option<Value>>> {
        match pipe {
            None => Ok(Step::Done(None)),
            Some(PipeInjection::LastParam(expr)) => match self.eval_expr(expr, scope)? {
                Flow::Value(value) => Ok(Step::Done(Some(value))),
                flow => Ok(Step::Flow(flow)),
            },
        }
    }

    fn eval_named(
        &mut self,
        named: &[NamedArg],
        scope: &Scope,
    ) -> R<Step<Vec<(String, Span, Value)>>> {
        let mut out = Vec::with_capacity(named.len());
        for arg in named {
            match self.eval_expr(&arg.value, scope)? {
                Flow::Value(value) => out.push((arg.name.clone(), arg.name_span, value)),
                flow => return Ok(Step::Flow(flow)),
            }
        }
        Ok(Step::Done(out))
    }

    /// 命名/管道绑定：位置 → 命名 → 管道（与求值顺序相反，V2 §33.2）。
    fn call_named_value(
        &mut self,
        callee: Value,
        argv: Vec<Value>,
        pipe: Option<Value>,
        named: Vec<(String, Span, Value)>,
        span: Span,
        self_override: Option<Value>,
        piped: bool,
    ) -> R<Flow> {
        match callee {
            Value::Func(closure) => {
                if closure.builtin.is_some() {
                    if !named.is_empty() {
                        let name = closure
                            .name
                            .as_deref()
                            .or(closure.builtin)
                            .unwrap_or("function")
                            .to_string();
                        return Err(type_error(TypeMsg::BuiltinNoNamedArgs { name }, span));
                    }
                    let mut argv = argv;
                    if let Some(value) = pipe {
                        argv.push(value);
                    }
                    return Ok(Flow::Value(self.call_user(
                        &closure,
                        UserCallArgs::Owned(argv),
                        span,
                        self_override,
                        None,
                    )?));
                }
                let Some(user) = closure.user.as_ref() else {
                    return Err(type_error(TypeMsg::NotCallable { t: "function".into() }, span));
                };
                let name = closure.name.as_deref().unwrap_or("<fn>").to_string();
                let n = user.params.len();
                if argv.len() > n {
                    return Err(type_error(
                        TypeMsg::ArgCount { name, n, m: argv.len() },
                        span,
                    ));
                }
                let positional = argv.len();
                let named_len = named.len();
                let pipe_len = pipe.is_some() as usize;
                let mut binding: Vec<Option<Value>> = (0..n).map(|_| None).collect();
                for (index, value) in argv.into_iter().enumerate() {
                    binding[index] = Some(value);
                }
                for (arg_name, arg_span, value) in named {
                    let Some(index) = user.params.iter().position(|param| param == &arg_name) else {
                        return Err(type_error(
                            TypeMsg::UnknownNamedArg { func: name, name: arg_name },
                            arg_span,
                        ));
                    };
                    if binding[index].is_some() {
                        return Err(type_error(
                            TypeMsg::DuplicateParam { name: arg_name },
                            arg_span,
                        ));
                    }
                    binding[index] = Some(value);
                }
                if let Some(value) = pipe {
                    if n == 0 {
                        return Err(type_error(TypeMsg::ArgCount { name, n: 0, m: 1 }, span));
                    }
                    let target = n - 1;
                    if binding[target].is_some() {
                        return Err(type_error(
                            TypeMsg::PipeArgConflict { name: user.params[target].clone() },
                            span,
                        ));
                    }
                    binding[target] = Some(value);
                }
                let missing: Vec<String> = user
                    .params
                    .iter()
                    .zip(binding.iter())
                    .filter(|(_, value)| value.is_none())
                    .map(|(param, _)| param.clone())
                    .collect();
                if !missing.is_empty() {
                    return Err(type_error(
                        TypeMsg::NamedArgArity {
                            name,
                            n,
                            m: positional + pipe_len + named_len,
                            missing,
                        },
                        span,
                    ));
                }
                let argv = binding.into_iter().map(|value| value.unwrap()).collect();
                self.call_user(&closure, UserCallArgs::Owned(argv), span, self_override, None)
                    .map(Flow::Value)
            }
            other => Err(type_error(non_function_call_msg(&other, piped), span)),
        }
    }

    /// 已求值的特殊/内置名字调用（用于 `CallNamed` 无命名的防御路径）。
    fn call_builtin_values(&mut self, name: &str, argv: Vec<Value>, span: Span) -> R<Flow> {
        if name == "forEachLine" {
            return Ok(Flow::Value(self.for_each_line(&argv, span)?));
        }
        if name == "csvRead" {
            return Ok(Flow::Value(self.csv_read(&argv, span)?));
        }
        if name == "csvGroupSum" {
            return Ok(Flow::Value(self.csv_group_sum(&argv, span)?));
        }
        if name == "httpRequest" {
            return Ok(Flow::Value(self.http_request(&argv, span)?));
        }
        if name == "exec" {
            return Ok(Flow::Value(self.exec_process(&argv, span)?));
        }
        if name == "attempt" {
            return Ok(Flow::Value(self.attempt_call(&argv, span)?));
        }
        let mut reusable_frame = None;
        let mut invoke = |f: &Value, a: &[Value], s: Span| -> R<Value> {
            match f {
                Value::Func(cl) => self.call_user(
                    cl,
                    UserCallArgs::Borrowed(a),
                    s,
                    None,
                    Some(&mut reusable_frame),
                ),
                _ => self.call_value(f, a, s),
            }
        };
        Ok(Flow::Value(builtins::call_with(name, &argv, span, &mut invoke)?))
    }

    /// 求实参（左→右）；任一步产生控制流则短路。
    fn eval_args(&mut self, args: &[Expr], scope: &Scope) -> R<Step<Vec<Value>>> {
        let mut out = Vec::with_capacity(args.len());
        for a in args {
            match self.eval_expr(a, scope)? {
                Flow::Value(v) => out.push(v),
                f => return Ok(Step::Flow(f)),
            }
        }
        Ok(Step::Done(out))
    }

    /// 调用一个值：须为函数值，否则 `TypeError::NotCallable`。
    fn call_func(
        &mut self,
        callee: Value,
        argv: Vec<Value>,
        span: Span,
        self_override: Option<Value>,
        piped: bool,
    ) -> R<Flow> {
        match callee {
            Value::Func(cl) => Ok(Flow::Value(self.call_user(&cl, UserCallArgs::Owned(argv), span, self_override, None)?)),
            other => Err(type_error(non_function_call_msg(&other, piped), span)),
        }
    }

    /// 调用一个**函数值**并解包结果（P3.9b 高阶内置回调的注入点，见 `builtins::Invoke`）。
    ///
    /// 与 [`Interp::call_func`] 同口径：非函数 → `TypeError::NotCallable`；函数值 → [`Interp::call_user`]
    /// （其 `Return` / 函数体末值 / `Break`/`Continue` 已在 `call_user` 内收口为 `R<Value>`）。
    /// 位置取**回调调用点**（内置的 `Call` 节点 span），满足「运行时错误必须带位置」。
    fn call_value(&mut self, callee: &Value, args: &[Value], span: Span) -> R<Value> {
        match callee {
            Value::Func(cl) => self.call_user(cl, UserCallArgs::Borrowed(args), span, None, None),
            other => Err(type_error(
                TypeMsg::NotCallable {
                    t: other.type_name().to_string(),
                },
                span,
            )),
        }
    }

    /// §18：仅此边界恢复调用状态；用户副作用及函数ID表不回滚。
    fn line_error(&mut self,error:crate::line_reader::LineReadError,path:&str,span:Span)->Box<LzError>{
        use crate::line_reader::LineReadError as E;
        use crate::error::{ValueMsg as V,ExecutionLimitReason as R};
        let e=match error{
            E::Cancelled=>crate::error::execution_limit(R::Cancelled,span),
            E::Deadline=>crate::error::execution_limit(R::Deadline,span),
            E::TooLong{line,limit}=>crate::error::value(V::LineTooLong{line,limit},span),
            E::InvalidUtf8{line}=>crate::error::value(V::LineUtf8{line},span),
            E::NumberOverflow=>crate::error::value(V::LineNumberOverflow,span),
            E::NotRegular|E::Io{..}=>Box::new(LzError::Io{msg:format!("无法逐行读取：{path}"),span:Some(span)}),
        };self.note_error_span(&e);e
    }
    // 文件读取循环只检查宿主取消和截止，真实回调 AST 才消耗语言步数。
    fn line_native_poll(&mut self,span:Span)->R<()>{
        use crate::error::ExecutionLimitReason as R;
        let reason=if self.limits.cancel.as_ref().is_some_and(|c|c.load(std::sync::atomic::Ordering::Acquire)){Some(R::Cancelled)}
            else if self.limits.deadline.is_some_and(|d|std::time::Instant::now()>=d){Some(R::Deadline)}else{None};
        if let Some(reason)=reason{let e=crate::error::execution_limit(reason,span);self.note_error_span(&e);return Err(e);}Ok(())
    }
    fn csv_error(&mut self, e: crate::csv::CsvReadError, path:&str, span:Span)->Box<LzError>{
        use crate::csv::{CsvReadError as E,CsvIssue as I};
        let error=match e {
            E::Cancelled=>crate::error::execution_limit(crate::error::ExecutionLimitReason::Cancelled,span),
            E::Deadline=>crate::error::execution_limit(crate::error::ExecutionLimitReason::Deadline,span),
            E::NotRegular|E::Io{..}=>Box::new(LzError::Io{msg:format!("无法读取 CSV：{path}"),span:Some(span)}),
            E::Data{at,kind}=>{
                let reason=match kind {
                    I::QuoteInBare=>"未加引号字段中出现双引号",I::AfterQuote=>"闭合引号后只能是逗号或记录结束",
                    I::UnclosedQuote=>"引号字段未闭合",I::BareCr=>"裸 CR 非法，必须使用 LF 或 CRLF",
                    I::InvalidUtf8=>"不是合法 UTF-8",I::RecordLimit=>"记录超过 16777216 字节上限",
                    I::CounterOverflow=>"CSV 位置计数超出范围",
                };
                csv_data_error(at,reason.to_string(),span)
            }
        };
        self.note_error_span(&error);
        error
    }
    // Own loops: charge bytes and field iterations independently of reader polls.
    fn csv_charge(&mut self, mut bytes:usize, count:&mut usize,span:Span)->R<()>{
        while bytes>0 {
            let chunk=bytes.min(8192-*count);
            *count+=chunk; bytes-=chunk;
            if *count==8192 {self.line_native_poll(span)?;*count=0;}
        }
        Ok(())
    }
    fn csv_header(&mut self,reader:&mut crate::csv::CsvReader<std::fs::File>,
        control:&crate::csv::CsvControl,path:&str,span:Span)->R<crate::csv::CsvRecord>
    {
        let Some(header)=reader.next_record(control).map_err(|e|self.csv_error(e,path,span))? else{
            return Err(csv_data_error(reader.position(),"缺少标题记录".into(),span));
        };
        let mut seen=HashSet::new();let mut charged=0;
        for field in &header.fields {
            self.csv_charge(field.text.len().max(1),&mut charged,span)?;
            if field.text.is_empty() {return Err(csv_data_error(field.start,"标题不能为空".into(),span));}
            if !seen.insert(field.text.as_str()) {return Err(csv_data_error(field.start,"标题重复".into(),span));}
        }
        self.line_native_poll(span)?;
        Ok(header)
    }
    fn csv_width(&mut self,record:&crate::csv::CsvRecord,n:usize,span:Span)->R<()>{
        if record.fields.len()!=n {
            return Err(csv_data_error(record.start,format!("字段数不匹配：期待 {n}，得到 {}",record.fields.len()),span));
        }
        let mut charged=0;
        for field in &record.fields {self.csv_charge(field.text.len().max(1),&mut charged,span)?;}
        self.line_native_poll(span)
    }
    fn csv_read(&mut self,args:&[Value],span:Span)->R<Value>{
        use crate::csv::{CsvControl,CsvReader};
        if args.len()!=1{return Err(type_error(TypeMsg::ArgCount{name:"csvRead".into(),n:1,m:args.len()},span));}
        let path=args[0].as_str().ok_or_else(||csv_bad_type("csvRead",&args[0],"string",span))?;
        if path.contains('\0'){return Err(value_error(ValueMsg::CsvPathNul,span));}
        self.line_native_poll(span)?;
        let control=CsvControl{deadline:self.limits.deadline,cancel:self.limits.cancel.clone()};
        let mut reader=CsvReader::open(path,&control).map_err(|e|self.csv_error(e,path,span))?;
        let outcome=(||->R<Value>{
            let header=self.csv_header(&mut reader,&control,path,span)?;
            let mut rows=Vec::new();
            while let Some(record)=reader.next_record(&control).map_err(|e|self.csv_error(e,path,span))? {
                self.csv_width(&record,header.fields.len(),span)?;
                let fields=header.fields.iter().zip(record.fields).map(|(head,field)|
                    (head.text.clone(),Value::string(field.text))).collect();
                let row=Value::try_object_with_poll(fields,&mut ||self.line_native_poll(span))?;
                self.line_native_poll(span)?;
                rows.push(row);
            }
            self.line_native_poll(span)?;
            Ok(Value::array(rows))
        })();
        reader.finish();
        outcome
    }
    fn csv_group_sum(&mut self,args:&[Value],span:Span)->R<Value>{
        use crate::csv::{CsvControl,CsvReader};
        if args.len()!=2{return Err(type_error(TypeMsg::ArgCount{name:"csvGroupSum".into(),n:2,m:args.len()},span));}
        let Value::Struct(config)=&args[0] else{return Err(csv_bad_type("csvGroupSum",&args[0],"struct instance",span));};
        let path=args[1].as_str().ok_or_else(||csv_bad_type("csvGroupSum",&args[1],"string",span))?;
        let config={
            let object=config.borrow();
            let keys=["whereField","equals","groupField","sumField"];
            for key in keys {
                if object.get(key).is_none(){return Err(value_error(ValueMsg::CsvConfig{reason:"缺少".into(),name:key.into()},span));}
            }
            if let Some((key,_))=object.raw_fields().iter().filter(|(key,_)|!keys.contains(&key.as_str()))
                .min_by(|a,b|a.0.as_bytes().cmp(b.0.as_bytes())) {
                return Err(value_error(ValueMsg::CsvConfig{reason:"含多余".into(),name:key.clone()},span));
            }
            let mut values=Vec::with_capacity(4);
            for key in keys {
                let v=object.get(key).expect("validated required CSV key");
                let Value::Str(s)=v else{return Err(type_error(TypeMsg::CsvConfigType{name:key.into(),actual:v.type_name().into()},span));};
                values.push(s.to_string());
            }
            CsvGroupConfig{where_field:values.remove(0),equals:values.remove(0),
                group_field:values.remove(0),sum_field:values.remove(0)}
        };
        if path.contains('\0'){return Err(value_error(ValueMsg::CsvPathNul,span));}
        self.line_native_poll(span)?;
        let control=CsvControl{deadline:self.limits.deadline,cancel:self.limits.cancel.clone()};
        let mut reader=CsvReader::open(path,&control).map_err(|e|self.csv_error(e,path,span))?;
        let outcome=(||->R<Value>{
            let header=self.csv_header(&mut reader,&control,path,span)?;
            let mut indices=[0usize;3];
            let mut charged=0;
            for (slot,key) in [&config.where_field,&config.group_field,&config.sum_field].into_iter().enumerate(){
                let mut found=None;
                for (index,field) in header.fields.iter().enumerate(){
                    self.csv_charge(field.text.len().max(1),&mut charged,span)?;
                    if field.text==*key {found=Some(index);break;}
                }
                indices[slot]=found.ok_or_else(||csv_data_error(header.start,format!("标题缺少字段：{key}"),span))?;
            }
            let mut by_key:HashMap<String,usize>=HashMap::new();
            let mut totals:Vec<(String,i64)>=Vec::new();
            while let Some(record)=reader.next_record(&control).map_err(|e|self.csv_error(e,path,span))? {
                self.csv_width(&record,header.fields.len(),span)?;
                if record.fields[indices[0]].text!=config.equals {continue;}
                let key=&record.fields[indices[1]].text;
                let field=&record.fields[indices[2]];
                let amount=csv_decimal_i64(&field.text).ok_or_else(||csv_data_error(field.start,
                    "字段不是合法 i64 十进制整数".into(),span))?;
                self.csv_charge(key.len().max(1),&mut charged,span)?;
                let slot=if let Some(&slot)=by_key.get(key){slot}else{
                    let slot=totals.len();by_key.insert(key.clone(),slot);totals.push((key.clone(),0));slot
                };
                totals[slot].1=totals[slot].1.checked_add(amount).ok_or_else(||
                    overflow(span,OverflowMsg::CsvSum{offset:field.start.offset,line:field.start.line,
                        column:field.start.column,record:field.start.record,field:field.start.field}))?;
                self.line_native_poll(span)?;
            }
            let fields=totals.into_iter().map(|(key,total)|(key,Value::Int(total))).collect();
            let result=Value::try_object_with_poll(fields,&mut ||self.line_native_poll(span))?;
            self.line_native_poll(span)?;
            Ok(result)
        })();
        reader.finish();
        outcome
    }
    // reader 的所有循环结果先汇总为 outcome，再统一 finish 释放文件所有权。
    fn for_each_line(&mut self,args:&[Value],span:Span)->R<Value>{
        use crate::line_reader::{LineReader,LineControl};
        if args.len()!=3{return Err(type_error(TypeMsg::ArgCount{name:"forEachLine".into(),n:3,m:args.len()},span));}
        let bad=|v:&Value,rt:&str|type_error(TypeMsg::BadOperands{op:"forEachLine".into(),lt:v.type_name().into(),rt:rt.into()},span);
        let cl=match &args[0]{Value::Func(cl)=>cl,_=>return Err(bad(&args[0],"function"))};
        let max=args[1].as_int().ok_or_else(||bad(&args[1],"int"))?;
        let path=args[2].as_str().ok_or_else(||bad(&args[2],"string"))?;
        let count=if cl.builtin==Some("argv"){0}else if let Some(user)=&cl.user{user.params.len()}else{
            return Err(type_error(TypeMsg::NotCallable{t:"function".into()},span));
        };
        if count!=2{return Err(type_error(TypeMsg::ArgCount{name:cl.name.as_deref().unwrap_or("<fn>").into(),n:count,m:2},span));}
        if !(1..=16777216).contains(&max){return Err(crate::error::value(crate::error::ValueMsg::LineLimitRange,span));}
        if path.contains('\0'){return Err(crate::error::value(crate::error::ValueMsg::LinePathNul,span));}
        self.line_native_poll(span)?;
        let control=LineControl{deadline:self.limits.deadline,cancel:self.limits.cancel.clone()};
        let mut reader=LineReader::open(path,max as usize,&control).map_err(|e|self.line_error(e,path,span))?;
        let outcome=(||->R<Value>{
            let mut lines=0i64;let mut stopped=false;
            loop{
                let next=reader.next_line(&control).map_err(|e|self.line_error(e,path,span))?;
                let Some(line)=next else{break;};
                self.line_native_poll(span)?;
                let result=self.call_value(&args[0],&[Value::string(line.text),Value::Int(line.number)],span)?;
                self.line_native_poll(span)?;
                lines=line.number;
                match result{Value::Bool(true)=>{},Value::Bool(false)=>{stopped=true;break;},v=>return Err(bad(&v,"bool"))}
            }
            Ok(Value::object(vec![("lines".into(),Value::Int(lines)),("stopped".into(),Value::Bool(stopped))]))
        })();
        reader.finish();
        outcome
    }

    fn http_request(&mut self,args:&[Value],span:Span)->R<Value>{
        use crate::http_control::*;
        let request=validate_http(args,span)?;
        if !self.capabilities.http{return Err(crate::error::value(crate::error::ValueMsg::HttpDisabled,span));}
        let report=run(request,HttpControl{deadline:self.limits.deadline,cancel:self.limits.cancel.clone()});
        self.consume_http_report(report,span)
    }
    // 先保留独立回收诊断，再转换主结果，避免 attempt 捕获业务错误后丢失宿主完整性信息。
    fn consume_http_report(&mut self,report:crate::http_control::HttpReport,span:Span)->R<Value>{
        use crate::http_control::HttpFailure as F;
        use crate::error::{ValueMsg as V,ExecutionLimitReason as E};
        self.http_diagnostics.extend(report.diagnostics);
        let response=report.result.map_err(|f|match f {
            F::Cancelled=>crate::error::execution_limit(E::Cancelled,span),F::Deadline=>crate::error::execution_limit(E::Deadline,span),
            F::Timeout=>crate::error::value(V::HttpTimeout,span),F::ResponseLimit=>crate::error::value(V::HttpResponseLimit,span),
            F::Unsupported=>crate::error::value(V::HttpUnsupported,span),
            F::Io{operation,message}=>Box::new(LzError::Io{msg:format!("HTTP {operation}失败：{message}"),span:Some(span)})
        })?;
        let body=String::from_utf8(response.body).map_err(|_|crate::error::value(V::HttpUtf8,span))?;
        let headers=response.headers.into_iter().map(|(k,v)|Value::array(vec![Value::string(k),Value::string(v)])).collect();
        Ok(Value::object(vec![("status".into(),Value::Int(response.status as i64)),("headers".into(),Value::array(headers)),("body".into(),Value::string(body))]))
    }

    fn exec_process(&mut self,args:&[Value],span:Span)->R<Value>{
        use crate::process_control::*;
        let request=validate_exec(args,span)?;
        if !self.capabilities.subprocess{return Err(crate::error::value(crate::error::ValueMsg::ProcessDisabled,span));}
        let report=run(request,ProcessControl{deadline:self.limits.deadline,cancel:self.limits.cancel.clone()});
        self.consume_process_report(report,span)
    }
    // 保留后端主错误；输出完成回收后才严格解码 UTF-8 并包装四字段结果。
    fn consume_process_report(&mut self,report:crate::process_control::ProcessReport,span:Span)->R<Value>{
        use crate::process_control::ProcessFailure as F;
        use crate::error::{ValueMsg as V,ExecutionLimitReason as E};
        self.host_diagnostics.extend(report.diagnostics);
        let output=report.result.map_err(|f|match f {
            F::Cancelled=>crate::error::execution_limit(E::Cancelled,span),F::Deadline=>crate::error::execution_limit(E::Deadline,span),
            F::Timeout=>crate::error::value(V::ProcessTimeout,span),F::OutputLimit=>crate::error::value(V::ProcessOutputLimit,span),
            F::Unsupported=>crate::error::value(V::ProcessUnsupported,span),
            F::Io{operation,message}=>Box::new(LzError::Io{msg:format!("子进程{operation}失败：{message}"),span:Some(span)})
        })?;
        let stdout=String::from_utf8(output.stdout).map_err(|_|crate::error::value(V::ProcessUtf8,span))?;
        let stderr=String::from_utf8(output.stderr).map_err(|_|crate::error::value(V::ProcessUtf8,span))?;
        Ok(Value::object(vec![("stdout".into(),Value::string(stdout)),("stderr".into(),Value::string(stderr)),("exitCode".into(),output.exit_code.map_or(Value::Nil,Value::Int)),("signal".into(),output.signal.map_or(Value::Nil,Value::Int))]))
    }

    // 恢复调用栈和来源状态，预算、函数编号、用户副作用及回收诊断都继续累计。
    fn attempt_call(&mut self, args: &[Value], span: Span) -> R<Value> {
        if args.len() != 1 {
            return Err(type_error(TypeMsg::ArgCount { name: "attempt".into(), n: 1, m: args.len() }, span));
        }
        let Value::Func(cl) = &args[0] else {
            return Err(type_error(TypeMsg::NotCallable { t: args[0].type_name().into() }, span));
        };
        if cl.builtin != Some("argv") {
            let Some(user) = &cl.user else {
                return Err(type_error(TypeMsg::NotCallable { t: "function".into() }, span));
            };
            if !user.params.is_empty() {
                return Err(type_error(TypeMsg::ArgCount { name: cl.name.as_deref().unwrap_or("<fn>").into(), n: user.params.len(), m: 0 }, span));
            }
        }
        let saved_sources=self.trace_sources.clone(); let saved_fault=self.fault_source;
        let saved_module=self.active_module;let saved_globals=Rc::clone(&self.globals);
        let saved_trace = self.trace.clone();
        let saved_depth = self.depth;
        let result = match self.call_value(&args[0], &[], span) {
            Ok(value) => Value::object(vec![
                ("ok".into(), Value::Bool(true)), ("value".into(), value), ("error".into(), Value::Nil),
            ]),
            Err(error) if Self::attempt_recoverable(&error) => {
                let location = |n: Option<u32>| n.map(|v| Value::Int(i64::from(v))).unwrap_or(Value::Nil);
                let frames = self.trace.iter().map(|frame| {
                    let name = if frame.func_id == MODULE_FUNC_ID { "<module>" }
                        else { self.func_names.get(frame.func_id as usize).and_then(|n| n.as_deref()).unwrap_or("<fn>") };
                    Value::object(vec![("func".into(), Value::string(name)),
                        ("line".into(), Value::Int(i64::from(frame.span.line))),
                        ("col".into(), Value::Int(i64::from(frame.span.col)))])
                }).collect();
                let data = Value::object(vec![
                    ("class".into(), Value::string(error.class_name())),
                    ("message".into(), Value::string(error.message())),
                    ("line".into(), location(error.span().map(|s| s.line))),
                    ("col".into(), location(error.span().map(|s| s.col))),
                    ("traceback".into(), Value::array(frames)),
                ]);
                Value::object(vec![("ok".into(), Value::Bool(false)), ("value".into(), Value::Nil), ("error".into(), data)])
            }
            Err(error) => return Err(error), // 原样保留故障帧，不吞终止类错误。
        };
        self.trace_sources=saved_sources;self.fault_source=saved_fault;
        self.active_module=saved_module;self.globals=saved_globals;
        self.trace = saved_trace;
        self.depth = saved_depth;
        Ok(result)
    }

    fn attempt_recoverable(error: &LzError) -> bool {
        matches!(error, LzError::Name { .. } | LzError::Type { .. } | LzError::Index { .. }
            | LzError::Field { .. } | LzError::FieldEnum { .. } | LzError::DivZero { .. } | LzError::Value { .. }
            | LzError::Io { .. } | LzError::Assert { .. }
            | LzError::Overflow { msg: OverflowMsg::IntegerOutOfRange | OverflowMsg::CsvSum{..}, .. })
    }

    /// 用户函数调用：新调用帧 + 参数绑定 +（A2 捕获链）+ 函数体求值。
    // 先校验可调用性和参数数目，再进入定义 home；成功清栈，失败保留故障帧供诊断。
    fn call_user(
        &mut self,
        cl: &Rc<Closure>,
        argv: UserCallArgs<'_>,
        span: Span,
        self_override: Option<Value>,
        mut reusable_frame: Option<&mut Option<Rc<RefCell<Env>>>>,
    ) -> R<Value> {
        if cl.builtin == Some("argv") {
            if argv.len() != 0 {
                return Err(type_error(TypeMsg::ArgCount { name: "argv".into(), n: 0, m: argv.len() }, span));
            }
            return Ok(Value::array(self.script_args.clone()));
        }
        let Some(user) = cl.user.as_ref() else {
            // 占位闭包（无函数体）不可调用。
            return Err(type_error(
                TypeMsg::NotCallable {
                    t: "function".to_string(),
                },
                span,
            ));
        };
        if argv.len() != user.params.len() {
            let name = cl.name.as_deref().unwrap_or("<fn>").to_string();
            return Err(type_error(
                TypeMsg::ArgCount {
                    name,
                    n: user.params.len(),
                    m: argv.len(),
                },
                span,
            ));
        }
        // §4.5.5：求值帧深度上限（默认 10000；含顶层帧，超过 → RecursionError）。
        if self.depth >= RECURSION_LIMIT {
            return Err(recursion(self.depth + 1, RECURSION_LIMIT, span));
        }
        self.depth += 1;
        let caller_module=self.active_module;
        let caller_globals=Rc::clone(&self.globals);
        let caller_file = self.debug_capable.then(|| Rc::clone(&self.active_file));
        if self.modules.is_some() {
            self.set_active_module(user.home_module);
            self.globals=Rc::clone(&self.modules.as_ref().unwrap()[user.home_module.0 as usize].env);
        }
        // 调用帧直接挂在 globals 之下；自由局部经捕获 cell 解析（§4.5.3）。
        let frame_label = if self.debug_capable {
            Some(Arc::clone(&cl.label))
        } else {
            None
        };
        let frame = if let Some(frame) = reusable_frame.as_mut().and_then(|cache| cache.take()) {
            frame
        } else if let Some(label) = frame_label.as_ref().cloned() {
            Env::child_after_labeled(&self.globals, label)
        } else {
            Env::child_after_unlabeled(&self.globals)
        };
        if reusable_frame.is_some() {
            frame.borrow_mut().prepare_call(&self.globals, &user.params, frame_label);
            match argv {
                UserCallArgs::Owned(args) => {
                    for arg in args { frame.borrow_mut().define(arg); }
                }
                UserCallArgs::Borrowed(args) => {
                    for arg in args { frame.borrow_mut().define(arg.clone()); }
                }
            }
        } else {
            match argv {
                UserCallArgs::Owned(args) => {
                    for (param, arg) in user.params.iter().zip(args) {
                        frame.borrow_mut().define_named_kind(param, arg, BindingKind::Param);
                    }
                }
                UserCallArgs::Borrowed(args) => {
                    for (param, arg) in user.params.iter().zip(args.iter().cloned()) {
                        frame.borrow_mut().define_named_kind(param, arg, BindingKind::Param);
                    }
                }
            }
        }
        let scope = Scope {
            env: Rc::clone(&frame),
            captured: Rc::clone(&user.captured),
            self_val: self_override.or_else(|| user.self_val.clone()),
        };
        // §10.3 N1：进入 Call **先把当前帧 span 更新为调用点**，再压入新帧；
        // 新帧初始 span = 函数体首节点 span。
        if let Some(top) = self.trace.last_mut() {
            top.span = span;
        }
        self.trace.push(TraceFrame {
            func_id: user.func_id,
            span: body_first_span(&user.body),
        });
        if let Some(modules)=&self.modules { self.trace_sources.push(modules[self.active_module.0 as usize].source); }
        // 函数体是追踪边界：仅当 debug 栈非空时压 Barrier；空栈跳过保热路径。
        let barrier = self.debug_capable && !self.debug.is_empty();
        if barrier { self.debug.push(DebugEntry::Barrier); }
        let body_result = match &user.body { Body::Block(b)=>self.exec_stmts(&b.stmts,&scope),Body::Expr(e)=>self.eval_expr(e,&scope) };
        if barrier { let popped=self.debug.pop(); debug_assert!(matches!(popped, Some(DebugEntry::Barrier))); }
        self.active_module=caller_module;
        self.globals=caller_globals;
        if let Some(file) = caller_file { self.active_file = file; }
        let outcome = match body_result {
            Ok(Flow::Value(v))|Ok(Flow::Return(v))=>Ok(v),Ok(_)=>Ok(Value::Nil),Err(e)=>return Err(e),
        };
        if self.modules.is_some(){ self.trace_sources.pop(); }
        // 仅**成功**返回时弹帧 / 退深度；出错时经 `?` 提前返回，帧栈保留供 traceback（§8.2）。
        self.trace.pop();
        self.depth -= 1;
        if let Some(cache) = reusable_frame {
            drop(scope);
            if Rc::strong_count(&frame) == 1 && Rc::weak_count(&frame) == 0
                && frame.borrow_mut().release_call(user.params.len()) {
                *cache = Some(frame);
            }
        }
        outcome
    }

    // -----------------------------------------------------------------------
    // 字段 / 下标（读）与写
    // -----------------------------------------------------------------------

    /// `s.k` 读字段（含方法字段）；缺失 → `FieldError`。
    fn get_field(&self, v: &Value, name: &str, span: Span) -> R<Value> {
        match v {
            Value::Struct(s) => s
                .borrow()
                .get(name)
                .cloned()
                .ok_or_else(|| field_error(name.to_string(), span)),
            Value::EnumNs(def) => def
                .members
                .iter()
                .find(|(member, _)| member.as_ref() == name)
                .map(|(_, value)| Value::string(value.as_ref()))
                .ok_or_else(|| {
                    field_enum(def.name.to_string(), name.to_string(), span)
                }),
            other => Err(bad_operands(".", other.type_name(), "struct", span)),
        }
    }

    /// `a[i]` / `s[k]` 读（array 支持负索引；struct 键须 string）。
    fn index_read(&self, obj: &Value, idx: &Value, span: Span) -> R<Value> {
        match obj {
            Value::Array(a) => {
                let i = idx
                    .as_int()
                    .ok_or_else(|| bad_operands("[]", idx.type_name(), "int", span))?;
                let len = a.borrow().len();
                let norm = normalize_index(i, len, span)?;
                Ok(a.borrow()[norm].clone())
            }
            Value::Struct(s) => {
                let k = idx
                    .as_str()
                    .ok_or_else(|| bad_operands("[]", idx.type_name(), "string", span))?;
                s.borrow()
                    .get(k)
                    .cloned()
                    .ok_or_else(|| field_error(k.to_string(), span))
            }
            Value::EnumNs(def) => {
                let k = idx
                    .as_str()
                    .ok_or_else(|| bad_operands("[]", idx.type_name(), "string", span))?;
                def.members
                    .iter()
                    .find(|(member, _)| member.as_ref() == k)
                    .map(|(_, value)| Value::string(value.as_ref()))
                    .ok_or_else(|| field_enum(def.name.to_string(), k.to_string(), span))
            }
            other => Err(bad_operands("[]", other.type_name(), "array / struct", span)),
        }
    }

    /// 复合赋值的旧值读取。
    fn read_final(&self, container: &Value, key: &Key, span: Span) -> R<Value> {
        match key {
            Key::Field(k) => self.get_field(container, k, span),
            Key::Index(iv) => self.index_read(container, iv, span),
        }
    }

    /// 写入最终位置（A1 原地）：`s.k` / `s["k"]` 动态加字段；`a[i]` 越界 → `IndexError`（不扩容）。
    fn write_final(&self, container: &Value, key: &Key, value: Value, span: Span) -> R<()> {
        match (container, key) {
            (Value::Struct(s), Key::Field(k)) => {
                s.borrow_mut().set(k, value);
                Ok(())
            }
            (Value::Struct(s), Key::Index(Value::Str(k))) => {
                s.borrow_mut().set(k, value);
                Ok(())
            }
            (Value::Array(a), Key::Index(v)) => {
                let i = v
                    .as_int()
                    .ok_or_else(|| bad_operands("[]", v.type_name(), "int", span))?;
                let len = a.borrow().len();
                let norm = normalize_index(i, len, span)?;
                a.borrow_mut()[norm] = value;
                Ok(())
            }
            (Value::Struct(_), Key::Index(v)) => {
                Err(bad_operands("[]", v.type_name(), "string", span))
            }
            (Value::Array(_), Key::Field(_)) => {
                Err(bad_operands(".", container.type_name(), "struct", span))
            }
            (Value::EnumNs(def), Key::Field(member)) => Err(type_error(
                TypeMsg::EnumMemberImmutable {
                    enum_name: def.name.to_string(),
                    member: member.to_string(),
                },
                span,
            )),
            (Value::EnumNs(def), Key::Index(Value::Str(member))) => Err(type_error(
                TypeMsg::EnumMemberImmutable {
                    enum_name: def.name.to_string(),
                    member: member.as_str().to_string(),
                },
                span,
            )),
            (Value::EnumNs(_), Key::Index(v)) => {
                Err(bad_operands("[]", v.type_name(), "string", span))
            }
            (other, _) => Err(bad_operands("[]", other.type_name(), "array / struct", span)),
        }
    }
}

/// 最终写入位置：字段名或下标值。
enum Key {
    /// `.name`
    Field(Rc<str>),
    /// `[expr]`
    Index(Value),
}

// ===========================================================================
// 运算符语义（§4.2 / §4.5.6 / §4.5.7）
// ===========================================================================

/// 条件位 / `&&` / `||` / `if` / `while` 的操作数必须为 `bool`（§4.5.0）。
fn as_condition(v: &Value, span: Span) -> R<bool> {
    v.as_bool().ok_or_else(|| {
        type_error(
            TypeMsg::ConditionNotBool {
                t: v.type_name().to_string(),
            },
            span,
        )
    })
}

fn apply_unary(op: UnaryOp, v: Value, span: Span) -> R<Value> {
    match op {
        UnaryOp::Neg => match v {
            Value::Int(i) => i
                .checked_neg()
                .map(Value::Int)
                .ok_or_else(|| overflow(span, OverflowMsg::IntegerOutOfRange)),
            Value::Float(x) => Ok(Value::Float(-x)),
            other => Err(bad_operands("-", other.type_name(), "number", span)),
        },
        UnaryOp::Not => match v {
            Value::Bool(b) => Ok(Value::Bool(!b)),
            other => Err(type_error(
                TypeMsg::ConditionNotBool {
                    t: other.type_name().to_string(),
                },
                span,
            )),
        },
    }
}

fn apply_binary(op: BinaryOp, l: Value, r: Value, span: Span) -> R<Value> {
    match op {
        BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => {
            arith(op, &l, &r, span)
        }
        BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
            compare_values(op, &l, &r, span)
        }
        // A6 深结构相等（`value.rs` 唯一共享实现；深度受 §4.5.5 上限约束）。
        BinaryOp::Eq => eq_values(&l, &r, false, span),
        BinaryOp::Ne => eq_values(&l, &r, true, span),
    }
}

/// `==` / `!=`：复用 [`Value::deep_eq_bounded`]（A6 环安全 + 数据面 + 精确比较）；
/// 深结构超限 → `RecursionError`（§4.5.5）。
fn eq_values(l: &Value, r: &Value, negate: bool, span: Span) -> R<Value> {
    match l.deep_eq_bounded(r, RECURSION_LIMIT) {
        Ok(eq) => Ok(Value::Bool(eq ^ negate)),
        Err(depth) => Err(recursion(depth, RECURSION_LIMIT, span)),
    }
}

fn arith(op: BinaryOp, l: &Value, r: &Value, span: Span) -> R<Value> {
    match op {
        BinaryOp::Add => match (l, r) {
            (Value::Int(a), Value::Int(b)) => a
                .checked_add(*b)
                .map(Value::Int)
                .ok_or_else(|| overflow(span, OverflowMsg::IntegerOutOfRange)),
            (Value::Str(a), Value::Str(b)) => Ok(Value::string(format!("{a}{b}"))),
            _ if both_num(l, r) => Ok(Value::Float(unwrap_f64(l) + unwrap_f64(r))),
            _ => Err(bad_operands2("+", l, r, span)),
        },
        BinaryOp::Sub => match (l, r) {
            (Value::Int(a), Value::Int(b)) => a
                .checked_sub(*b)
                .map(Value::Int)
                .ok_or_else(|| overflow(span, OverflowMsg::IntegerOutOfRange)),
            _ if both_num(l, r) => Ok(Value::Float(unwrap_f64(l) - unwrap_f64(r))),
            _ => Err(bad_operands2("-", l, r, span)),
        },
        BinaryOp::Mul => match (l, r) {
            (Value::Int(a), Value::Int(b)) => a
                .checked_mul(*b)
                .map(Value::Int)
                .ok_or_else(|| overflow(span, OverflowMsg::IntegerOutOfRange)),
            // `string * int`（重复；`n <= 0` → 空串；长度溢出 → OverflowError）。
            (Value::Str(s), Value::Int(n)) => repeat_str(s, *n, span),
            _ if both_num(l, r) => Ok(Value::Float(unwrap_f64(l) * unwrap_f64(r))),
            _ => Err(bad_operands2("*", l, r, span)),
        },
        // `/` 恒返回 `float`（A3）；除数为零（含 float）→ ZeroDivisionError。
        BinaryOp::Div => {
            if let (Value::Int(_), Value::Int(b)) = (l, r) {
                if *b == 0 {
                    return Err(div_zero(false, span));
                }
                return Ok(Value::Float(unwrap_f64(l) / unwrap_f64(r)));
            }
            if both_num(l, r) {
                let (a, b) = (unwrap_f64(l), unwrap_f64(r));
                if b == 0.0 {
                    return Err(div_zero(false, span));
                }
                return Ok(Value::Float(a / b));
            }
            Err(bad_operands2("/", l, r, span))
        }
        // `%` Python 取模（结果符号随除数，A3）；除数为零 → ZeroDivisionError。
        BinaryOp::Rem => {
            if let (Value::Int(a), Value::Int(b)) = (l, r) {
                if *b == 0 {
                    return Err(div_zero(true, span));
                }
                // `i64::MIN % -1` 在数学上为 0（`checked_rem` 报 None）。
                let rem = a.checked_rem(*b).unwrap_or(0);
                let rr = if rem != 0 && ((rem < 0) != (*b < 0)) {
                    rem + *b
                } else {
                    rem
                };
                return Ok(Value::Int(rr));
            }
            if both_num(l, r) {
                let (a, b) = (unwrap_f64(l), unwrap_f64(r));
                if b == 0.0 {
                    return Err(div_zero(true, span));
                }
                let rem = a % b;
                let rr = if rem != 0.0 && ((rem < 0.0) != (b < 0.0)) {
                    rem + b
                } else {
                    rem
                };
                return Ok(Value::Float(rr));
            }
            Err(bad_operands2("%", l, r, span))
        }
        _ => unreachable!("arith 只处理算术运算符"),
    }
}

/// `< <= > >=`：数值组（`int`/`float` 精确比较）或字符串组；涉及 `NaN` → 一律 `false`。
fn compare_values(op: BinaryOp, l: &Value, r: &Value, span: Span) -> R<Value> {
    let nums = both_num(l, r);
    let strs = matches!(l, Value::Str(_)) && matches!(r, Value::Str(_));
    if !nums && !strs {
        return Err(bad_operands2(
            match op {
                BinaryOp::Lt => "<",
                BinaryOp::Le => "<=",
                BinaryOp::Gt => ">",
                BinaryOp::Ge => ">=",
                _ => unreachable!(),
            },
            l,
            r,
            span,
        ));
    }
    // IEEE：任何 `< <= > >=` 涉及 NaN → false（§4.5.6）。
    if nums && (is_nan(l) || is_nan(r)) {
        return Ok(Value::Bool(false));
    }
    let ord = l.total_cmp(r).expect("同类可比（§4.5.6）");
    let res = match op {
        BinaryOp::Lt => ord == Ordering::Less,
        BinaryOp::Le => ord != Ordering::Greater,
        BinaryOp::Gt => ord == Ordering::Greater,
        BinaryOp::Ge => ord != Ordering::Less,
        _ => unreachable!(),
    };
    Ok(Value::Bool(res))
}

/// 两侧均为数值（`int` / `float`）。
fn both_num(l: &Value, r: &Value) -> bool {
    l.as_f64().is_some() && r.as_f64().is_some()
}

/// 唯一加宽入口 `Value::as_f64` 的取值（调用点已保证 `Some`）。
fn unwrap_f64(v: &Value) -> f64 {
    v.as_f64().expect("both_num 已保证数值")
}

fn is_nan(v: &Value) -> bool {
    matches!(v, Value::Float(x) if x.is_nan())
}

/// `string * int` 重复（`n <= 0` → 空串）。
///
/// 与内置 `repeat(n, s)` 同一口径（§10.7 / ADR bug-20260927-04）：`len * n` 超过
/// `isize::MAX`（`String` 最大可分配字节数）时，`str::repeat` 会以 `capacity overflow`
/// **panic**，故提前拦截为受控 `OverflowError`（`容量溢出：所需容量超出可分配上限`）。
fn repeat_str(s: &str, n: i64, span: Span) -> R<Value> {
    if n <= 0 {
        return Ok(Value::string(""));
    }
    let total = s
        .len()
        .checked_mul(n as usize)
        .ok_or_else(|| overflow(span, OverflowMsg::Capacity))?;
    if total > isize::MAX as usize {
        return Err(overflow(span, OverflowMsg::Capacity));
    }
    Ok(Value::string(s.repeat(n as usize)))
}

/// 负索引规范化；越界 → `IndexError`（`idx` = 用户原值，`len` = 容器长度）。
fn normalize_index(i: i64, len: usize, span: Span) -> R<usize> {
    let n = len as i64;
    let norm = if i < 0 { i + n } else { i };
    if norm < 0 || norm >= n {
        Err(index_error(i, len, span))
    } else {
        Ok(norm as usize)
    }
}

/// `TypeError::BadOperands`（`op` 符号 + 两侧类型名），位置取运算符节点 `span`。
fn bad_operands2(op: &str, l: &Value, r: &Value, span: Span) -> Box<LzError> {
    type_error(
        TypeMsg::BadOperands {
            op: op.to_string(),
            lt: l.type_name().to_string(),
            rt: r.type_name().to_string(),
        },
        span,
    )
}

/// `TypeError::BadOperands`（一个操作数类型名 + 期望类型描述）。
fn bad_operands(op: &str, lt: &str, rt: &str, span: Span) -> Box<LzError> {
    type_error(
        TypeMsg::BadOperands {
            op: op.to_string(),
            lt: lt.to_string(),
            rt: rt.to_string(),
        },
        span,
    )
}

// ===========================================================================
// 格式说明符（§2.8：`[ [fill] align ][sign][width][.precision][type]`）
// ===========================================================================

/// 格式说明符 `width` 允许的最大值（防御性上限）。
///
/// `width` 仅用于填充（`"0".repeat` / `format!` 拼接），本身不受 `core::fmt` 精度限制；但
/// 超大 `width`（如 `"{:99999999999d}"`）会请求不可行的分配，`String::repeat` / 分配器随之
/// **abort**（`memory allocation of N bytes failed`，非受控错误）。此处设一个远大于正常排版
/// 需要的上限；超出即按 `syntax.md` §2.8「非法说明符 → `ValueError`」拒绝。
const MAX_FMT_WIDTH: usize = 1_000_000;

/// 格式说明符 `precision` 的**硬上限**（`core::fmt` 实现限制）。
///
/// 动态精度 `format!("{:.*}", p, x)` 在 `p >= 65536` 时直接以
/// `Formatting argument out of range` **panic**（实测 `p = 65535` 正常、`65536` 崩溃）。
/// 故 `precision > 65535` 一律按非法说明符拒绝（`syntax.md` §2.8）。
const MAX_FMT_PRECISION: usize = 65_535;

/// 单个富字符串段的格式说明符（Python 风格子集）。
struct FmtSpec {
    fill: char,
    align: Option<char>,
    sign: Option<char>,
    zero: bool,
    width: Option<usize>,
    precision: Option<usize>,
    ty: Option<char>,
}

impl FmtSpec {
    fn parse(raw: &str, span: Span) -> R<FmtSpec> {
        // 防御：若 parser 把前导 `:` 一并放入，剥掉（M6 约定为 `:` 之后的文本）。
        let s = raw.strip_prefix(':').unwrap_or(raw);
        let mut fs = FmtSpec {
            fill: ' ',
            align: None,
            sign: None,
            zero: false,
            width: None,
            precision: None,
            ty: None,
        };
        let bad = || value_error(ValueMsg::BadFormatSpec { spec: s.to_string() }, span);
        let cs: Vec<char> = s.chars().collect();
        let mut i = 0;
        // [ [fill] align ]
        if i < cs.len() && is_align(cs[i]) {
            fs.align = Some(cs[i]);
            i += 1;
        } else if i + 1 < cs.len() && is_align(cs[i + 1]) {
            fs.fill = cs[i];
            fs.align = Some(cs[i + 1]);
            i += 2;
        }
        // [sign]
        if i < cs.len() && matches!(cs[i], '+' | '-' | ' ') {
            fs.sign = Some(cs[i]);
            i += 1;
        }
        // [0]
        if i < cs.len() && cs[i] == '0' {
            fs.zero = true;
            i += 1;
        }
        // [width]
        let ws = i;
        while i < cs.len() && cs[i].is_ascii_digit() {
            i += 1;
        }
        if i > ws {
            let w: String = cs[ws..i].iter().collect();
            let width = w.parse::<usize>().map_err(|_| bad())?;
            if width > MAX_FMT_WIDTH {
                return Err(bad()); // 超大 width → 受控 ValueError（非分配 abort）
            }
            fs.width = Some(width);
        }
        // [.precision]
        if i < cs.len() && cs[i] == '.' {
            i += 1;
            let ps = i;
            while i < cs.len() && cs[i].is_ascii_digit() {
                i += 1;
            }
            if i == ps {
                return Err(bad());
            }
            let p: String = cs[ps..i].iter().collect();
            let precision = p.parse::<usize>().map_err(|_| bad())?;
            if precision > MAX_FMT_PRECISION {
                return Err(bad()); // 超大 precision → 受控 ValueError（非 core::fmt panic）
            }
            fs.precision = Some(precision);
        }
        // [type]
        if i < cs.len() {
            let t = cs[i];
            if !matches!(t, 'd' | 'x' | 'X' | 'o' | 'b' | 'f' | 'e' | 's') {
                return Err(bad());
            }
            fs.ty = Some(t);
            i += 1;
        }
        if i != cs.len() {
            return Err(bad());
        }
        Ok(fs)
    }

    /// 按 `width` / `align` / `zero` 填充（`numeric` 决定默认对齐与零填充语义）。
    fn pad(&self, body: String, numeric: bool) -> String {
        let Some(width) = self.width else {
            return body;
        };
        let len = body.chars().count();
        if len >= width {
            return body;
        }
        let fill_n = width - len;
        if self.zero && numeric && self.align.is_none() {
            let (sign, rest) = split_sign(&body);
            return format!("{sign}{}{rest}", "0".repeat(fill_n));
        }
        let align = self.align.unwrap_or(if numeric { '>' } else { '<' });
        let fill = |n: usize| self.fill.to_string().repeat(n);
        match align {
            '>' => format!("{}{body}", fill(fill_n)),
            '^' => {
                let left = fill_n / 2;
                format!("{}{body}{}", fill(left), fill(fill_n - left))
            }
            _ => format!("{body}{}", fill(fill_n)),
        }
    }
}

fn is_align(c: char) -> bool {
    matches!(c, '<' | '>' | '^')
}

/// 拆出前导符号（`-` / `+` / 空格）。
fn split_sign(s: &str) -> (String, String) {
    let mut it = s.chars();
    match it.next() {
        Some(c) if matches!(c, '-' | '+' | ' ') => (c.to_string(), it.as_str().to_string()),
        _ => (String::new(), s.to_string()),
    }
}

/// 渲染一个值（`spec == None` 时用 §3.7 显示形式；否则套格式说明符）。
fn format_value(v: &Value, spec: Option<&str>, span: Span) -> R<String> {
    let Some(raw) = spec else {
        return Ok(v.to_string());
    };
    let fs = FmtSpec::parse(raw, span)?;
    match fs.ty {
        None => {
            let body = v.to_string();
            Ok(fs.pad(body, is_numeric(v)))
        }
        Some('s') => match v {
            Value::Str(s) => Ok(fs.pad(s.to_string(), false)),
            other => Err(format_mismatch(raw, other, span)),
        },
        Some('d') => match v {
            Value::Int(i) => Ok(fs.pad(int_digits(*i, 10, false, &fs), true)),
            other => Err(format_mismatch(raw, other, span)),
        },
        Some(t @ ('x' | 'X' | 'o' | 'b')) => match v {
            Value::Int(i) => {
                let base = match t {
                    'x' | 'X' => 16,
                    'o' => 8,
                    _ => 2,
                };
                Ok(fs.pad(int_digits(*i, base, t == 'X', &fs), true))
            }
            other => Err(format_mismatch(raw, other, span)),
        },
        Some('f') => match v.as_f64() {
            Some(x) => {
                let body = apply_sign(format!("{:.*}", fs.precision.unwrap_or(6), x), x, &fs);
                Ok(fs.pad(body, true))
            }
            None => Err(format_mismatch(raw, v, span)),
        },
        Some('e') => match v.as_f64() {
            Some(x) => {
                let body = apply_sign(format!("{:.*e}", fs.precision.unwrap_or(6), x), x, &fs);
                Ok(fs.pad(body, true))
            }
            None => Err(format_mismatch(raw, v, span)),
        },
        _ => Err(value_error(
            ValueMsg::BadFormatSpec {
                spec: raw.to_string(),
            },
            span,
        )),
    }
}

fn is_numeric(v: &Value) -> bool {
    matches!(v, Value::Int(_) | Value::Float(_))
}

/// 整数按进制渲染（含符号，依据 `fs.sign`）。
fn int_digits(i: i64, base: u32, upper: bool, fs: &FmtSpec) -> String {
    let mag = i.unsigned_abs();
    let digits = match base {
        2 => format!("{mag:b}"),
        8 => format!("{mag:o}"),
        16 if upper => format!("{mag:X}"),
        16 => format!("{mag:x}"),
        _ => format!("{mag}"),
    };
    let sign = if i < 0 {
        "-".to_string()
    } else {
        match fs.sign {
            Some('+') => "+".to_string(),
            Some(' ') => " ".to_string(),
            _ => String::new(),
        }
    };
    format!("{sign}{digits}")
}

/// 浮点按 `fs.sign` 追加正号 / 空格（负号已由 `format!` 产出）。
fn apply_sign(body: String, x: f64, fs: &FmtSpec) -> String {
    if x.is_sign_negative() {
        return body;
    }
    match fs.sign {
        Some('+') => format!("+{body}"),
        Some(' ') => format!(" {body}"),
        _ => body,
    }
}

fn format_mismatch(spec: &str, v: &Value, span: Span) -> Box<LzError> {
    type_error(
        TypeMsg::FormatSpecMismatch {
            spec: spec.to_string(),
            t: v.type_name().to_string(),
        },
        span,
    )
}

// ===========================================================================
// 测试
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::Cell;
    use crate::ast::{FieldInit, Lambda, Spanned};

    /// 端到端：`lex` → `parse` → `eval_module`（parser 当前最小子集）。
    fn eval_src(src: &str) -> R<Value> {
        let tokens = crate::lexer::lex(src, 1)?;
        let program = crate::parser::parse(&tokens)?;
        eval_module(&program)
    }

    // ---- AST 构造辅助（不依赖 parser；parser 由 core-dev 并行开发） ----

    fn sp() -> Span {
        Span::START
    }
    fn e(node: ExprKind) -> Expr {
        Spanned::new(node, sp())
    }
    fn st(node: StmtKind) -> Stmt {
        Spanned::new(node, sp())
    }
    fn int(n: i64) -> Expr {
        e(ExprKind::Int(n))
    }
    fn flt(x: f64) -> Expr {
        e(ExprKind::Float(x))
    }
    fn bool_(b: bool) -> Expr {
        e(ExprKind::Bool(b))
    }
    fn sstr(s: &str) -> Expr {
        e(ExprKind::Str(s.to_string()))
    }
    fn ident(n: &str) -> Expr {
        e(ExprKind::Ident(n.to_string()))
    }
    fn self_ref() -> Expr {
        e(ExprKind::SelfRef)
    }
    fn bin(op: BinaryOp, l: Expr, r: Expr) -> Expr {
        e(ExprKind::Binary {
            op,
            left: Box::new(l),
            right: Box::new(r),
        })
    }
    fn logical(op: LogicalOp, l: Expr, r: Expr) -> Expr {
        e(ExprKind::Logical {
            op,
            left: Box::new(l),
            right: Box::new(r),
        })
    }
    fn neg(x: Expr) -> Expr {
        e(ExprKind::Unary {
            op: UnaryOp::Neg,
            operand: Box::new(x),
        })
    }
    fn call(name: &str, args: Vec<Expr>) -> Expr {
        e(ExprKind::Call {
            callee: Box::new(ident(name)),
            args,
        })
    }
    fn call_expr(callee: Expr, args: Vec<Expr>) -> Expr {
        e(ExprKind::Call {
            callee: Box::new(callee),
            args,
        })
    }
    fn arr(items: Vec<Expr>) -> Expr {
        e(ExprKind::Array(items))
    }
    fn index(obj: Expr, idx: Expr) -> Expr {
        e(ExprKind::Index {
            object: Box::new(obj),
            index: Box::new(idx),
        })
    }
    fn field(obj: Expr, name: &str) -> Expr {
        e(ExprKind::Field {
            object: Box::new(obj),
            name: name.to_string(),
        })
    }
    fn lambda(params: &[&str], body: Body) -> Expr {
        e(ExprKind::Lambda(Box::new(Lambda {
            params: params.iter().map(|s| s.to_string()).collect(),
            body,
        })))
    }
    fn block(stmts: Vec<Stmt>) -> Block {
        Block::new(sp(), stmts)
    }
    fn if_expr(c: Expr, then: Vec<Stmt>, els: Option<Block>) -> Expr {
        e(ExprKind::If(IfExpr {
            cond: Box::new(c),
            then_block: block(then),
            else_branch: els.map(ElseBranch::Block),
        }))
    }
    fn prog(stmts: Vec<Stmt>) -> Program {
        Program { span: sp(), stmts }
    }
    fn decl(name: &str, init: Expr) -> Stmt {
        st(StmtKind::Decl {
            mutable: true,
            name: name.to_string(),
            init,
        })
    }
    fn ldecl(name: &str, init: Expr) -> Stmt {
        st(StmtKind::Decl {
            mutable: false,
            name: name.to_string(),
            init,
        })
    }
    fn expr_stmt(x: Expr) -> Stmt {
        st(StmtKind::Expr(x))
    }
    fn if_stmt(c: Expr, then: Vec<Stmt>) -> Stmt {
        st(StmtKind::If(if_expr(c, then, None)))
    }
    fn assign_var(name: &str, v: Expr) -> Stmt {
        assign_op(name, AssignOp::Assign, v)
    }
    fn assign_op(name: &str, op: AssignOp, v: Expr) -> Stmt {
        st(StmtKind::Assign {
            target: Lvalue {
                span: sp(),
                base: LvalueBase::Name(name.to_string()),
                path: vec![],
            },
            op,
            value: v,
        })
    }
    fn assign_seg(base: &str, path: Vec<LvalueSegKind>, v: Expr) -> Stmt {
        st(StmtKind::Assign {
            target: Lvalue {
                span: sp(),
                base: LvalueBase::Name(base.to_string()),
                path: path
                    .into_iter()
                    .map(|kind| LvalueSeg { span: sp(), kind })
                    .collect(),
            },
            op: AssignOp::Assign,
            value: v,
        })
    }
    fn fn_decl(name: &str, params: &[&str], body: Body) -> Stmt {
        st(StmtKind::FnDecl(FnDecl {
            span: sp(),
            name: name.to_string(),
            params: params.iter().map(|s| s.to_string()).collect(),
            body,
        }))
    }
    fn field_init(name: &str, value: Expr) -> FieldInit {
        FieldInit {
            span: sp(),
            name: name.to_string(),
            value,
        }
    }
    fn struct_decl(name: &str, members: Vec<StructMember>) -> Stmt {
        st(StmtKind::StructDecl(StructDecl {
            span: sp(),
            name: name.to_string(),
            members,
        }))
    }
    fn lit_struct(name: &str, fields: Vec<FieldInit>) -> Expr {
        e(ExprKind::StructLit(StructLit {
            type_name: Some(name.to_string()),
            fields,
        }))
    }
    fn interp(parts: Vec<StrPart>) -> Expr {
        e(ExprKind::Interp(InterpString { parts }))
    }
    fn text(t: &str) -> StrPart {
        StrPart::Text(t.to_string())
    }
    fn iseg(x: Expr, spec: Option<&str>) -> StrPart {
        StrPart::Expr {
            expr: x,
            format_spec: spec.map(|s| s.to_string()),
        }
    }

    // ---- 运行辅助 ----

    fn run_val(stmts: Vec<Stmt>) -> Value {
        eval_module(&prog(stmts)).expect("求值应成功")
    }
    fn run_str(stmts: Vec<Stmt>) -> String {
        run_val(stmts).to_string()
    }
    fn err_class(stmts: Vec<Stmt>) -> &'static str {
        eval_module(&prog(stmts)).unwrap_err().class_name()
    }

    // ---- 1. 算术 / 比较 / 逻辑 ----

    #[test]
    fn arithmetic_precedence_and_string_concat() {
        assert_eq!(
            run_str(vec![expr_stmt(bin(BinaryOp::Add, int(1), bin(BinaryOp::Mul, int(2), int(3))))]),
            "7"
        );
        assert_eq!(
            run_str(vec![expr_stmt(bin(BinaryOp::Mul, bin(BinaryOp::Add, int(1), int(2)), int(3)))]),
            "9"
        );
        assert_eq!(
            run_str(vec![expr_stmt(bin(BinaryOp::Add, sstr("a"), sstr("b")))]),
            "ab"
        );
        // `/` 恒 float（A3）。
        assert_eq!(
            run_str(vec![expr_stmt(bin(BinaryOp::Div, int(10), int(4)))]),
            "2.5"
        );
        // int/float 混合算术 → 加宽为 float（§4.5.7）。
        assert_eq!(
            run_str(vec![expr_stmt(bin(BinaryOp::Add, int(1), flt(0.5)))]),
            "1.5"
        );
        assert_eq!(run_str(vec![expr_stmt(neg(int(3)))]), "-3");
    }

    #[test]
    fn int_overflow_and_division_by_zero() {
        assert_eq!(
            err_class(vec![expr_stmt(bin(BinaryOp::Add, e(ExprKind::Int(i64::MAX)), int(1)))]),
            "OverflowError"
        );
        assert_eq!(
            err_class(vec![expr_stmt(bin(BinaryOp::Div, int(1), int(0)))]),
            "ZeroDivisionError"
        );
        assert_eq!(
            err_class(vec![expr_stmt(bin(BinaryOp::Rem, int(1), int(0)))]),
            "ZeroDivisionError"
        );
        // 除零含 float（§4.5.6）。
        assert_eq!(
            err_class(vec![expr_stmt(bin(BinaryOp::Div, flt(1.0), flt(0.0)))]),
            "ZeroDivisionError"
        );
    }

    #[test]
    fn modulo_python_semantics() {
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Rem, int(7), int(3)))]), "1");
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Rem, neg(int(7)), int(3)))]), "2");
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Rem, int(7), neg(int(3))))]), "-2");
    }

    #[test]
    fn comparisons_and_nan_ieee() {
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Lt, int(1), int(2)))]), "true");
        // int/float 精确比较（§4.5.7）。
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Eq, int(1), flt(1.0)))]), "true");
        assert_eq!(
            run_str(vec![expr_stmt(bin(
                BinaryOp::Eq,
                e(ExprKind::Int(9_007_199_254_740_993)),
                flt(9_007_199_254_740_992.0)
            ))]),
            "false"
        );
        // IEEE：涉及 NaN 的 `< <= > >=` 均 false；`NaN == NaN` false（§4.5.6）。
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Lt, flt(f64::NAN), int(1)))]), "false");
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Ge, flt(f64::NAN), int(1)))]), "false");
        assert_eq!(
            run_str(vec![expr_stmt(bin(BinaryOp::Eq, flt(f64::NAN), flt(f64::NAN)))]),
            "false"
        );
        // 字符串按 UTF-8 字节序。
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Lt, sstr("Z"), sstr("a")))]), "true");
        // 不可比较 → TypeError。
        assert_eq!(
            err_class(vec![expr_stmt(bin(BinaryOp::Lt, int(1), sstr("a")))]),
            "TypeError"
        );
    }

    #[test]
    fn equality_is_deep_and_cycle_safe() {
        let a = arr(vec![int(1), arr(vec![int(2)])]);
        let b = arr(vec![int(1), arr(vec![int(2)])]);
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Eq, a, b))]), "true");
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Ne, int(1), sstr("1")))]), "true");
    }

    #[test]
    fn logical_short_circuits() {
        // `false && (1/0 == 0)` 不触发除零（短路）。
        let deref = bin(BinaryOp::Eq, bin(BinaryOp::Div, int(1), int(0)), int(0));
        assert_eq!(
            run_str(vec![expr_stmt(logical(LogicalOp::And, bool_(false), deref.clone()))]),
            "false"
        );
        assert_eq!(
            run_str(vec![expr_stmt(logical(LogicalOp::Or, bool_(true), deref))]),
            "true"
        );
        // 非 bool 操作数 → TypeError。
        assert_eq!(
            err_class(vec![expr_stmt(logical(LogicalOp::And, int(1), bool_(true)))]),
            "TypeError"
        );
    }

    // ---- 2. if / while / for ----

    #[test]
    fn if_expression_yields_branch_value() {
        let stmts = vec![
            ldecl(
                "star",
                if_expr(
                    bool_(true),
                    vec![expr_stmt(sstr("yes"))],
                    Some(block(vec![expr_stmt(sstr("no"))])),
                ),
            ),
            expr_stmt(ident("star")),
        ];
        assert_eq!(run_str(stmts), "yes");

        // 条件非 bool → TypeError。
        assert_eq!(
            err_class(vec![expr_stmt(if_expr(int(1), vec![expr_stmt(int(0))], None))]),
            "TypeError"
        );
    }

    #[test]
    fn while_loop_accumulates() {
        let stmts = vec![
            decl("i", int(0)),
            decl("t", int(0)),
            st(StmtKind::While {
                cond: bin(BinaryOp::Lt, ident("i"), int(5)),
                body: block(vec![
                    assign_op("t", AssignOp::AddAssign, ident("i")),
                    assign_op("i", AssignOp::AddAssign, int(1)),
                ]),
            }),
            expr_stmt(ident("t")),
        ];
        assert_eq!(run_str(stmts), "10");
    }

    #[test]
    fn for_loop_with_break_and_continue() {
        // for i in [1..5] { if i == 3 { continue }; if i == 5 { break }; s += i } → 1+2+4 = 7
        let stmts = vec![
            decl("s", int(0)),
            st(StmtKind::For {
                var: "i".to_string(),
                iter: arr(vec![int(1), int(2), int(3), int(4), int(5)]),
                body: block(vec![
                    if_stmt(bin(BinaryOp::Eq, ident("i"), int(3)), vec![st(StmtKind::Continue)]),
                    if_stmt(bin(BinaryOp::Eq, ident("i"), int(5)), vec![st(StmtKind::Break)]),
                    assign_op("s", AssignOp::AddAssign, ident("i")),
                ]),
            }),
            expr_stmt(ident("s")),
        ];
        assert_eq!(run_str(stmts), "7");
    }

    #[test]
    fn for_over_struct_iterates_keys_sorted() {
        // 匿名 struct 的键按 UTF-8 字节序：b, a → 迭代序 a, b。
        let obj = e(ExprKind::StructLit(StructLit {
            type_name: None,
            fields: vec![field_init("b", int(2)), field_init("a", int(1))],
        }));
        let stmts = vec![
            decl("m", obj),
            decl("acc", sstr("")),
            st(StmtKind::For {
                var: "k".to_string(),
                iter: ident("m"),
                body: block(vec![assign_op("acc", AssignOp::AddAssign, ident("k"))]),
            }),
            expr_stmt(ident("acc")),
        ];
        assert_eq!(run_str(stmts), "ab");
        // 不可迭代类型 → TypeError（§4.5.4）。
        assert_eq!(
            err_class(vec![st(StmtKind::For {
                var: "x".to_string(),
                iter: int(1),
                body: block(vec![]),
            })]),
            "TypeError"
        );
    }

    // ---- 3. 函数 / 递归 / 闭包 ----

    #[test]
    fn factorial_recursion() {
        let body = Body::Expr(if_expr(
            bin(BinaryOp::Le, ident("n"), int(1)),
            vec![expr_stmt(int(1))],
            Some(block(vec![expr_stmt(bin(
                BinaryOp::Mul,
                ident("n"),
                call("fact", vec![bin(BinaryOp::Sub, ident("n"), int(1))]),
            ))])),
        ));
        let stmts = vec![
            fn_decl("fact", &["n"], body),
            expr_stmt(call("fact", vec![int(5)])),
        ];
        assert_eq!(run_str(stmts), "120");
    }

    #[test]
    fn closure_counter_shares_cell() {
        let inc = fn_decl(
            "inc",
            &[],
            Body::Block(block(vec![
                assign_op("n", AssignOp::AddAssign, int(1)),
                expr_stmt(ident("n")),
            ])),
        );
        let make = fn_decl(
            "makeCounter",
            &[],
            Body::Block(block(vec![decl("n", int(0)), inc, expr_stmt(ident("inc"))])),
        );
        let stmts = vec![
            make,
            ldecl("c", call("makeCounter", vec![])),
            expr_stmt(call("c", vec![])),
            expr_stmt(call("c", vec![])),
            expr_stmt(call("c", vec![])),
        ];
        // 三次调用共享同一 cell（A2）→ 3。
        assert_eq!(run_str(stmts), "3");
    }

    #[test]
    fn loop_iterations_get_independent_cells() {
        // var fns = []; for i in range(3) { fns = push(fn() => i, fns) }
        // 调用每个闭包应得各自当轮的 i（0,1,2）而非共享的 3（§4.5.3）。
        let mk = lambda(&[], Body::Expr(ident("i")));
        let stmts = vec![
            decl("fns", arr(vec![])),
            st(StmtKind::For {
                var: "i".to_string(),
                iter: call("range", vec![int(3)]),
                body: block(vec![assign_var("fns", call("push", vec![mk, ident("fns")]))]),
            }),
            decl("a", call_expr(index(ident("fns"), int(0)), vec![])),
            decl("b", call_expr(index(ident("fns"), int(1)), vec![])),
            decl("c", call_expr(index(ident("fns"), int(2)), vec![])),
            // a + b*10 + c*100 = 0 + 10 + 200 = 210
            expr_stmt(bin(
                BinaryOp::Add,
                ident("a"),
                bin(
                    BinaryOp::Add,
                    bin(BinaryOp::Mul, ident("b"), int(10)),
                    bin(BinaryOp::Mul, ident("c"), int(100)),
                ),
            )),
        ];
        assert_eq!(run_str(stmts), "210");
    }

    #[test]
    fn user_fn_arity_mismatch_is_type_error() {
        let f = fn_decl(
            "f",
            &["a", "b"],
            Body::Expr(bin(BinaryOp::Add, ident("a"), ident("b"))),
        );
        assert_eq!(
            err_class(vec![f, expr_stmt(call("f", vec![int(1)]))]),
            "TypeError"
        );
    }

    // ---- 4. 数组 / 结构体 / 字段 / 下标 ----

    #[test]
    fn array_index_read_and_negative() {
        assert_eq!(
            run_str(vec![expr_stmt(index(arr(vec![int(1), int(2), int(3)]), int(0)))]),
            "1"
        );
        assert_eq!(
            run_str(vec![expr_stmt(index(arr(vec![int(1), int(2), int(3)]), neg(int(1))))]),
            "3"
        );
        // 越界 → IndexError。
        assert_eq!(
            err_class(vec![expr_stmt(index(arr(vec![int(1)]), int(5)))]),
            "IndexError"
        );
    }

    #[test]
    fn a1_array_write_is_visible_through_alias() {
        let stmts = vec![
            ldecl("a", arr(vec![int(1), int(2), int(3)])),
            ldecl("b", ident("a")),
            assign_seg("b", vec![LvalueSegKind::Index(int(0))], int(99)),
            expr_stmt(bin(
                BinaryOp::Add,
                index(ident("a"), int(0)),
                index(ident("b"), int(0)),
            )),
        ];
        // a 与 b 指向同一 array（A1）：99 + 99 = 198。
        assert_eq!(run_str(stmts), "198");
    }

    #[test]
    fn a1_struct_field_write_through_alias_and_dynamic_add() {
        let stmts = vec![
            ldecl(
                "s",
                e(ExprKind::StructLit(StructLit {
                    type_name: None,
                    fields: vec![field_init("k", int(1))],
                })),
            ),
            ldecl("t", ident("s")),
            assign_seg("t", vec![LvalueSegKind::Field("k".to_string())], int(42)),
            // 动态新增字段（§4.5.8）。
            assign_seg("s", vec![LvalueSegKind::Field("z".to_string())], int(7)),
            expr_stmt(bin(
                BinaryOp::Add,
                field(ident("s"), "k"),
                field(ident("t"), "z"),
            )),
        ];
        assert_eq!(run_str(stmts), "49");
    }

    #[test]
    fn nested_index_write_through_path() {
        let stmts = vec![
            ldecl("m", arr(vec![arr(vec![int(1), int(2)]), arr(vec![int(3), int(4)])])),
            assign_seg(
                "m",
                vec![LvalueSegKind::Index(int(1)), LvalueSegKind::Index(int(0))],
                int(9),
            ),
            expr_stmt(index(index(ident("m"), int(1)), int(0))),
        ];
        assert_eq!(run_str(stmts), "9");
    }

    /// bug-20260924-06 回归（**可运行**部分）：`var` 绑定非 `let`，重绑定**合法**
    /// （§4.5.2 可变性边界：`var` / 形参 / `for` 变量 / `fn` / `struct` 名一律可变）。
    #[test]
    fn var_rebind_is_still_allowed() {
        let stmts = vec![
            decl("b", int(1)),
            assign_var("b", int(2)),
            expr_stmt(ident("b")),
        ];
        assert_eq!(run_str(stmts), "2");
    }

    /// bug-20260924-06 回归：`let` 重绑定 → `TypeError` + 逐字符消息（ADR 2026-09-24 00:30 裁定 1 /
    /// `semantics.md` §4.5.2「`let` 只锁重绑定，不锁内容」）。
    ///
    /// 覆盖两条解析路径：① 顶层 `let`（globals 路径）；② 闭包**捕获**的 `let`（captured cell
    /// 路径，验证捕获时携带的 `mutable = false`）。
    #[test]
    fn let_rebind_is_type_error() {
        // ① 顶层：let a = 1; a = 2 → TypeError
        let top = vec![ldecl("a", int(1)), assign_var("a", int(2))];
        let e = eval_module(&prog(top)).expect_err("let 重绑定应报错");
        assert_eq!(e.class_name(), "TypeError");
        assert_eq!(
            e.message(),
            "不能重新赋值 let 变量 'a'；let 只锁重绑定，不锁内容"
        );

        // ② 闭包捕获：fn outer() { let x = 1; fn inner() { x = 2; } inner(); } outer()
        let cap = vec![
            fn_decl(
                "outer",
                &[],
                Body::Block(block(vec![
                    ldecl("x", int(1)),
                    fn_decl("inner", &[], Body::Block(block(vec![assign_var("x", int(2))]))),
                    expr_stmt(call("inner", vec![])),
                ])),
            ),
            expr_stmt(call("outer", vec![])),
        ];
        let e = eval_module(&prog(cap)).expect_err("闭包内重绑定捕获的 let 应报错");
        assert_eq!(e.class_name(), "TypeError");
        assert_eq!(
            e.message(),
            "不能重新赋值 let 变量 'x'；let 只锁重绑定，不锁内容"
        );
    }

    #[test]
    fn struct_template_method_binds_self() {
        let norm = StructMember::Method(FnDecl {
            span: sp(),
            name: "norm".to_string(),
            params: vec![],
            body: Body::Expr(bin(
                BinaryOp::Add,
                field(self_ref(), "x"),
                field(self_ref(), "y"),
            )),
        });
        let stmts = vec![
            struct_decl(
                "Point",
                vec![
                    StructMember::Field(field_init("x", int(0))),
                    StructMember::Field(field_init("y", int(0))),
                    norm,
                ],
            ),
            ldecl(
                "p",
                lit_struct("Point", vec![field_init("x", int(3)), field_init("y", int(4))]),
            ),
            expr_stmt(call_expr(field(ident("p"), "norm"), vec![])),
        ];
        assert_eq!(run_str(stmts), "7");
    }

    #[test]
    fn struct_method_via_bracket_index_call_binds_self() {
        // bug-20260927-01：`s["k"]()` 与 `s.k()` 必须等价（semantics.md §4.5 L51 / §3.7）——
        // 经下标取到的方法字段被调用时同样绑定 `self`。
        let norm2 = StructMember::Method(FnDecl {
            span: sp(),
            name: "norm2".to_string(),
            params: vec![],
            body: Body::Expr(bin(
                BinaryOp::Add,
                bin(BinaryOp::Mul, field(self_ref(), "x"), field(self_ref(), "x")),
                bin(BinaryOp::Mul, field(self_ref(), "y"), field(self_ref(), "y")),
            )),
        });
        // 写自身字段的方法：每次 `bump()` 令 `self.n += 1` 并返回新值，
        // 证明方括号取到的方法在调用时 `self` 确为原接收者。
        let bump = StructMember::Method(FnDecl {
            span: sp(),
            name: "bump".to_string(),
            params: vec![],
            body: Body::Block(block(vec![
                st(StmtKind::Assign {
                    target: Lvalue {
                        span: sp(),
                        base: LvalueBase::SelfValue,
                        path: vec![LvalueSeg {
                            span: sp(),
                            kind: LvalueSegKind::Field("n".to_string()),
                        }],
                    },
                    op: AssignOp::Assign,
                    value: bin(BinaryOp::Add, field(self_ref(), "n"), int(1)),
                }),
                expr_stmt(field(self_ref(), "n")),
            ])),
        });
        let stmts = vec![
            struct_decl(
                "Point",
                vec![
                    StructMember::Field(field_init("x", int(0))),
                    StructMember::Field(field_init("y", int(0))),
                    StructMember::Field(field_init("n", int(0))),
                    norm2,
                    bump,
                ],
            ),
            ldecl(
                "p",
                lit_struct("Point", vec![field_init("x", int(3)), field_init("y", int(4))]),
            ),
            // 两种取法结果一致（同一 `self` 接收者）。
            ldecl("a", call_expr(field(ident("p"), "norm2"), vec![])),
            ldecl("b", call_expr(index(ident("p"), sstr("norm2")), vec![])),
            // 经方括号与点号各调一次 `bump`：`self.n` 由 0 累计到 2（写自身字段生效）。
            expr_stmt(call_expr(index(ident("p"), sstr("bump")), vec![])),
            expr_stmt(call_expr(field(ident("p"), "bump"), vec![])),
            // 断言：a == b（等价）且 a == 25 且 p["n"] == 2（self 生效）。
            expr_stmt(logical(
                LogicalOp::And,
                bin(BinaryOp::Eq, ident("a"), ident("b")),
                logical(
                    LogicalOp::And,
                    bin(BinaryOp::Eq, ident("a"), int(25)),
                    bin(BinaryOp::Eq, index(ident("p"), sstr("n")), int(2)),
                ),
            )),
        ];
        assert_eq!(run_str(stmts), "true");
    }

    #[test]
    fn struct_template_defaults_are_reevaluated_per_instance() {
        // 默认值 `[]` 每实例各一份、不共享（§4.5.8）。
        let stmts = vec![
            struct_decl(
                "Bag",
                vec![
                    StructMember::Field(field_init("xs", arr(vec![]))),
                    StructMember::Method(FnDecl {
                        span: sp(),
                        name: "put".to_string(),
                        params: vec!["v".to_string()],
                        body: Body::Expr(call("push", vec![ident("v"), field(self_ref(), "xs")])),
                    }),
                ],
            ),
            ldecl("a", lit_struct("Bag", vec![])),
            ldecl("b", lit_struct("Bag", vec![])),
            assign_seg(
                "a",
                vec![LvalueSegKind::Field("xs".to_string())],
                call("push", vec![int(1), field(ident("a"), "xs")]),
            ),
            expr_stmt(call("len", vec![field(ident("b"), "xs")])),
        ];
        // 改 a.xs 不影响 b.xs（各一份默认数组）。
        assert_eq!(run_str(stmts), "0");
    }

    // ---- 5. 内置调用（≥3 个：len / push / str / range） ----

    #[test]
    fn builtins_len_push_str_range() {
        let stmts = vec![
            ldecl("xs", arr(vec![int(1), int(2), int(3)])),
            // push 返回新数组、不改原容器（A1）。
            ldecl("ys", call("push", vec![int(4), ident("xs")])),
            expr_stmt(bin(
                BinaryOp::Add,
                call("len", vec![ident("xs")]),
                bin(BinaryOp::Mul, call("len", vec![ident("ys")]), int(100)),
            )),
        ];
        // len(xs)=3 + len(ys)=4 * 100 = 403
        assert_eq!(run_str(stmts), "403");
        assert_eq!(run_str(vec![expr_stmt(call("str", vec![int(42)]))]), "42");
        assert_eq!(
            run_str(vec![expr_stmt(call("range", vec![int(4)]))]),
            "[0, 1, 2, 3]"
        );
    }

    #[test]
    fn builtin_call_span_is_call_site_and_argcount_checks() {
        // 内置参数个数不符 → TypeError（ArgCount），位置取调用点。
        assert_eq!(err_class(vec![expr_stmt(call("len", vec![]))]), "TypeError");
        // 未定义名字（非内置）→ NameError。
        assert_eq!(err_class(vec![expr_stmt(ident("nope"))]), "NameError");
        // 调用非函数 → TypeError。
        assert_eq!(
            err_class(vec![expr_stmt(call_expr(int(1), vec![]))]),
            "TypeError"
        );
    }

    // ---- 6. 插值 / 格式说明符 ----

    #[test]
    fn interpolation_plain_and_format_spec() {
        let stmts = vec![ldecl("n", int(42)), expr_stmt(interp(vec![iseg(ident("n"), None)]))];
        assert_eq!(run_str(stmts), "42");

        assert_eq!(
            run_str(vec![
                ldecl("n", int(42)),
                expr_stmt(interp(vec![iseg(ident("n"), Some("05d"))]))
            ]),
            "00042"
        );
        assert_eq!(
            run_str(vec![expr_stmt(interp(vec![iseg(flt(3.14159), Some(".2f"))]))]),
            "3.14"
        );
        assert_eq!(
            run_str(vec![
                ldecl("n", int(42)),
                expr_stmt(interp(vec![
                    text("a"),
                    iseg(ident("n"), None),
                    text("b")
                ]))
            ]),
            "a42b"
        );
        // 格式说明符语法非法 → ValueError。
        assert_eq!(
            err_class(vec![expr_stmt(interp(vec![iseg(int(1), Some("zz"))]))]),
            "ValueError"
        );
    }

    // ---- 7. 控制流表达式的块值 ----

    #[test]
    fn function_body_block_value_is_last_expr() {
        // fn f() { 1; 2 } → 2（块值 = 最后一条表达式语句）。
        let f = fn_decl(
            "f",
            &[],
            Body::Block(block(vec![expr_stmt(int(1)), expr_stmt(int(2))])),
        );
        assert_eq!(run_str(vec![f, expr_stmt(call("f", vec![]))]), "2");
        // fn g() { if true { 7 } else { 8 } } → 7（`if` 收尾为块值）。
        let g = fn_decl(
            "g",
            &[],
            Body::Block(block(vec![st(StmtKind::If(if_expr(
                bool_(true),
                vec![expr_stmt(int(7))],
                Some(block(vec![expr_stmt(int(8))])),
            )))])),
        );
        assert_eq!(run_str(vec![g, expr_stmt(call("g", vec![]))]), "7");
    }

    #[test]
    fn return_propagates_out_of_loops_and_branches() {
        let f = fn_decl(
            "find",
            &[],
            Body::Block(block(vec![
                st(StmtKind::For {
                    var: "i".to_string(),
                    iter: arr(vec![int(1), int(2), int(3)]),
                    body: block(vec![if_stmt(
                        bin(BinaryOp::Eq, ident("i"), int(2)),
                        vec![st(StmtKind::Return(Some(ident("i"))))],
                    )]),
                }),
                expr_stmt(int(0)),
            ])),
        );
        assert_eq!(run_str(vec![f, expr_stmt(call("find", vec![]))]), "2");
    }

    // ---- 8. 位置红线：运行时错误必须带节点 span（非 `Span::START`） ----

    #[test]
    fn runtime_errors_carry_node_span() {
        let at = Span::new(5, 3);
        let bad = Spanned::new(
            ExprKind::Binary {
                op: BinaryOp::Add,
                left: Box::new(int(1)),
                right: Box::new(sstr("a")),
            },
            at,
        );
        let err = eval_module(&prog(vec![Spanned::new(StmtKind::Expr(bad), at)])).unwrap_err();
        assert_eq!(err.class_name(), "TypeError");
        assert_eq!(err.span(), Some(at));
    }

    /// bug-20260927-03 同源路径：`string * int` 重复溢出 → 受控
    /// `OverflowError`（`容量溢出：所需容量超出可分配上限`），而非 panic。
    #[test]
    fn string_mul_overflow_is_controlled_overflow_error() {
        let n_bad = 4_611_686_018_427_387_904i64; // 2 * n_bad = 2^63 > isize::MAX
        let err = eval_module(&prog(vec![expr_stmt(bin(
            BinaryOp::Mul,
            sstr("ab"),
            e(ExprKind::Int(n_bad)),
        ))]))
        .unwrap_err();
        assert_eq!(err.class_name(), "OverflowError");
        assert_eq!(err.message(), "容量溢出：所需容量超出可分配上限");
        // 正常 / 非正重复数不受影响。
        assert_eq!(
            run_str(vec![expr_stmt(bin(BinaryOp::Mul, sstr("ab"), int(3)))]),
            "ababab"
        );
        assert_eq!(
            run_str(vec![expr_stmt(bin(BinaryOp::Mul, sstr("ab"), int(0)))]),
            ""
        );
    }

    /// obs-B-03 回归：索引越界写入的插入符位置须与读取一致，指向「最小 AST 节点」的
    /// 首字符 = 基座（`a`），而非下标节 `[`（§8.2）。
    #[test]
    fn index_write_oob_span_points_to_base_like_read() {
        // 写入：Lvalue.span = (5,3)（基座 `a`）；下标节 span = (5,7)（`[`）。
        let at_base = Span::new(5, 3);
        let at_bracket = Span::new(5, 7);
        let write = vec![
            ldecl("a", arr(vec![int(1), int(2), int(3)])),
            st(StmtKind::Assign {
                target: Lvalue {
                    span: at_base,
                    base: LvalueBase::Name("a".to_string()),
                    path: vec![LvalueSeg {
                        span: at_bracket,
                        kind: LvalueSegKind::Index(Spanned::new(ExprKind::Int(5), at_bracket)),
                    }],
                },
                op: AssignOp::Assign,
                value: int(9),
            }),
        ];
        let err = eval_module(&prog(write)).unwrap_err();
        assert_eq!(err.class_name(), "IndexError");
        assert_eq!(err.span(), Some(at_base), "写入越界插入符应指向基座首字符（非 `[`）");

        // 读取：Index 表达式节点 span = 基座起始（parser `parse_postfix` 不变量）。
        let read_base = Span::new(6, 3);
        let read = vec![
            ldecl("a", arr(vec![int(1), int(2), int(3)])),
            expr_stmt(Spanned::new(
                ExprKind::Index {
                    object: Box::new(Spanned::new(ExprKind::Ident("a".to_string()), read_base)),
                    index: Box::new(int(5)),
                },
                read_base,
            )),
        ];
        let err = eval_module(&prog(read)).unwrap_err();
        assert_eq!(err.class_name(), "IndexError");
        assert_eq!(err.span(), Some(read_base), "读取越界插入符指向基座首字符");

        // 中间段字段缺失（read_segment 路径）：错误 span 亦取基座（非 `.`）。
        let at_s = Span::new(8, 2);
        let mid = vec![
            ldecl(
                "s",
                e(ExprKind::StructLit(StructLit {
                    type_name: None,
                    fields: vec![],
                })),
            ),
            st(StmtKind::Assign {
                target: Lvalue {
                    span: at_s,
                    base: LvalueBase::Name("s".to_string()),
                    path: vec![
                        LvalueSeg {
                            span: Span::new(8, 4),
                            kind: LvalueSegKind::Field("b".to_string()),
                        },
                        LvalueSeg {
                            span: Span::new(8, 6),
                            kind: LvalueSegKind::Field("c".to_string()),
                        },
                    ],
                },
                op: AssignOp::Assign,
                value: int(1),
            }),
        ];
        let err = eval_module(&prog(mid)).unwrap_err();
        assert_eq!(err.class_name(), "FieldError");
        assert_eq!(err.span(), Some(at_s), "中间段字段缺失插入符亦应指向基座");
    }

    /// 硬化回归：超大 `width` / `precision` 不得触发分配 abort / `core::fmt` panic，
    /// 须报受控 `ValueError`（`syntax.md` §2.8「非法说明符 → `ValueError`」）。
    #[test]
    fn format_spec_extent_is_bounded_without_panic() {
        // width 超上限（此前会请求 ~100GB 分配并 abort）。
        assert_eq!(
            err_class(vec![expr_stmt(interp(vec![iseg(int(1), Some("99999999999d"))]))]),
            "ValueError"
        );
        // precision 超 `core::fmt` 硬上限 65535（此前 `format!` panic）。
        assert_eq!(
            err_class(vec![expr_stmt(interp(vec![iseg(flt(1.5), Some(".999999999f"))]))]),
            "ValueError"
        );
        assert_eq!(
            err_class(vec![expr_stmt(interp(vec![iseg(flt(1.5), Some(".65536f"))]))]),
            "ValueError"
        );
        // 无类型说明符亦受 width 上界约束。
        assert_eq!(
            err_class(vec![expr_stmt(interp(vec![iseg(int(1), Some("99999999999"))]))]),
            "ValueError"
        );
        // 正常宽度 / 边界内 precision 仍工作。
        assert_eq!(
            run_str(vec![expr_stmt(interp(vec![iseg(int(42), Some("05d"))]))]),
            "00042"
        );
        assert_eq!(
            run_str(vec![expr_stmt(interp(vec![iseg(flt(1.5), Some(".65535f"))]))])
                .chars()
                .count(),
            65537
        );
        // 上限内的较大 width 可用（1000 宽）。
        assert_eq!(
            run_str(vec![expr_stmt(interp(vec![iseg(int(1), Some("1000d"))]))])
                .chars()
                .count(),
            1000
        );
    }

    // =======================================================================
    // P3.8 — §4.5 确定性八项 / A4 / A5 / A6 / Recursion / 旧可见链测试辅助 / traceback
    // =======================================================================

    /// §4.5.1（B1）：二元运算先左后右；赋值先求下标表达式、再求 rhs。用带副作用的 `mark` 观测。
    #[test]
    fn b1_evaluation_order_is_left_to_right() {
        // `fn mark(n) { log = push(n, log); n }`
        let mark = || {
            fn_decl(
                "mark",
                &["n"],
                Body::Block(block(vec![
                    assign_var("log", call("push", vec![ident("n"), ident("log")])),
                    expr_stmt(ident("n")),
                ])),
            )
        };
        // 二元 `mark(1) + mark(2)`：先左后右 → log = [1, 2]。
        let stmts = vec![
            decl("log", arr(vec![])),
            mark(),
            expr_stmt(bin(
                BinaryOp::Add,
                call("mark", vec![int(1)]),
                call("mark", vec![int(2)]),
            )),
            expr_stmt(ident("log")),
        ];
        assert_eq!(run_str(stmts), "[1, 2]");

        // 赋值 `a[mark(0)] = mark(9)`：先求 `a` 与下标 `mark(0)`，再求 rhs `mark(9)` → log = [0, 9]。
        let stmts = vec![
            decl("log", arr(vec![])),
            mark(),
            ldecl("a", arr(vec![int(0), int(0)])),
            assign_seg(
                "a",
                vec![LvalueSegKind::Index(call("mark", vec![int(0)]))],
                call("mark", vec![int(9)]),
            ),
            expr_stmt(ident("log")),
        ];
        assert_eq!(run_str(stmts), "[0, 9]");
    }

    /// §4.5.4（B2）：`for` 迭代开始时取快照，迭代中改长度不影响次数。
    #[test]
    fn b2_for_iterates_over_snapshot() {
        let stmts = vec![
            decl("xs", arr(vec![int(1), int(2), int(3)])),
            decl("s", int(0)),
            st(StmtKind::For {
                var: "v".to_string(),
                iter: ident("xs"),
                body: block(vec![
                    // 首轮改 `xs`（push 返回新数组 → 重绑定），不应影响本次迭代。
                    if_stmt(
                        bin(BinaryOp::Eq, ident("v"), int(1)),
                        vec![assign_var("xs", call("push", vec![int(4), ident("xs")]))],
                    ),
                    assign_op("s", AssignOp::AddAssign, ident("v")),
                ]),
            }),
            // s = 1+2+3 = 6（快照）；迭代后 len(xs) = 4 → 6*10 + 4 = 64
            expr_stmt(bin(
                BinaryOp::Add,
                bin(BinaryOp::Mul, ident("s"), int(10)),
                call("len", vec![ident("xs")]),
            )),
        ];
        assert_eq!(run_str(stmts), "64");
    }

    /// §4.5.4（B3）：struct 键序 = UTF-8 字节序升序（`keys` 与 `for` 一致）。
    #[test]
    fn b3_struct_keys_are_byte_order_sorted() {
        let obj = || {
            e(ExprKind::StructLit(StructLit {
                type_name: None,
                fields: vec![
                    field_init("b", int(2)),
                    field_init("a", int(1)),
                    field_init("A", int(0)),
                ],
            }))
        };
        let stmts = vec![ldecl("m", obj()), expr_stmt(call("keys", vec![ident("m")]))];
        // 'A'(0x41) < 'a'(0x61) < 'b'(0x62)。
        assert_eq!(run_str(stmts), "[\"A\", \"a\", \"b\"]");

        let stmts = vec![
            ldecl("m", obj()),
            decl("acc", sstr("")),
            st(StmtKind::For {
                var: "k".to_string(),
                iter: ident("m"),
                body: block(vec![assign_op("acc", AssignOp::AddAssign, ident("k"))]),
            }),
            expr_stmt(ident("acc")),
        ];
        assert_eq!(run_str(stmts), "Aab");
    }

    /// §4.5.5（B4）：深递归超过 10000 层 → `RecursionError`（不是栈溢出 / `OverflowError`）。
    #[test]
    fn b4_deep_recursion_yields_recursion_error() {
        let f = fn_decl(
            "loop",
            &["n"],
            Body::Block(block(vec![expr_stmt(call("loop", vec![ident("n")]))])),
        );
        let run = eval_module_traced(&prog(vec![
            f,
            expr_stmt(call("loop", vec![int(1)])),
        ]));
        match run.result {
            Ok(v) => panic!("应递归超限，得到 {v}"),
            Err(e) => {
                assert_eq!(e.class_name(), "RecursionError");
                assert_eq!(e.message(), "递归深度超限（超过 10000 层）");
                match e.as_ref() {
                    LzError::Recursion { depth, limit, .. } => {
                        assert_eq!(*limit, RECURSION_LIMIT);
                        assert_eq!(*depth, RECURSION_LIMIT + 1);
                    }
                    other => panic!("应为 Recursion，得到 {}", other.class_name()),
                }
            }
        }
    }

    /// §4.5.6（B6）：IEEE 规则——`NaN` 比较、`±Inf`、除零不产 `Inf`、显示形式。
    #[test]
    fn b6_float_ieee_rules() {
        let nan = || call("float", vec![sstr("nan")]);
        let inf = || call("float", vec![sstr("inf")]);
        // NaN != NaN；涉及 NaN 的 `< <= > >=` 均 false。
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Eq, nan(), nan()))]), "false");
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Ne, nan(), nan()))]), "true");
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Lt, nan(), flt(1.0)))]), "false");
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Ge, nan(), flt(1.0)))]), "false");
        // Inf 比较：+Inf 大于任何有限值；Inf == Inf。
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Gt, inf(), flt(1.0)))]), "true");
        assert_eq!(run_str(vec![expr_stmt(bin(BinaryOp::Eq, inf(), inf()))]), "true");
        // 除零（含 float）→ ZeroDivisionError，不产 Inf。
        assert_eq!(
            err_class(vec![expr_stmt(bin(BinaryOp::Div, flt(1.0), flt(0.0)))]),
            "ZeroDivisionError"
        );
        assert_eq!(
            err_class(vec![expr_stmt(bin(BinaryOp::Rem, flt(1.0), flt(0.0)))]),
            "ZeroDivisionError"
        );
        // 显示：nan / inf / -inf（§3.7）。
        assert_eq!(run_str(vec![expr_stmt(nan())]), "nan");
        assert_eq!(run_str(vec![expr_stmt(inf())]), "inf");
        assert_eq!(
            run_str(vec![expr_stmt(call("float", vec![sstr("-inf")]))]),
            "-inf"
        );
    }

    /// §4.5.8（B7）：struct 实例化 = 平拷贝（可变默认值每实例各一份；覆盖 / 动态新增）。
    #[test]
    fn b7_struct_instantiation_is_flat_copy() {
        let stmts = vec![
            struct_decl(
                "Bag",
                vec![
                    StructMember::Field(field_init("xs", arr(vec![]))),
                    StructMember::Field(field_init("n", int(0))),
                ],
            ),
            // a 覆盖 n=5、动态新增 z=9；b 用默认。
            ldecl(
                "a",
                lit_struct(
                    "Bag",
                    vec![field_init("n", int(5)), field_init("z", int(9))],
                ),
            ),
            ldecl("b", lit_struct("Bag", vec![])),
            // 改 a.xs（push 返回新数组写回）→ b.xs 仍空（默认各一份，不共享）。
            assign_seg(
                "a",
                vec![LvalueSegKind::Field("xs".to_string())],
                call("push", vec![int(1), field(ident("a"), "xs")]),
            ),
            // a.n + a.z + len(b.xs) = 5 + 9 + 0 = 14
            expr_stmt(bin(
                BinaryOp::Add,
                bin(
                    BinaryOp::Add,
                    field(ident("a"), "n"),
                    field(ident("a"), "z"),
                ),
                call("len", vec![field(ident("b"), "xs")]),
            )),
        ];
        assert_eq!(run_str(stmts), "14");
    }

    /// §4.5.7（B13）：`int → float` 加宽是唯一隐式转换；混合算术为 float；精确比较不误判。
    #[test]
    fn b13_int_float_widening_is_the_only_implicit_conversion() {
        assert_eq!(
            run_str(vec![expr_stmt(bin(BinaryOp::Add, int(1), flt(0.5)))]),
            "1.5"
        );
        assert_eq!(
            run_str(vec![expr_stmt(bin(BinaryOp::Mul, int(2), flt(0.25)))]),
            "0.5"
        );
        // 精确比较（§4.5.7）：大整数不因加宽丢精度而误判相等。
        assert_eq!(
            run_str(vec![expr_stmt(bin(
                BinaryOp::Eq,
                e(ExprKind::Int(9_007_199_254_740_993)),
                flt(9_007_199_254_740_992.0)
            ))]),
            "false"
        );
        // 无其它隐式转换：`int + string` → TypeError。
        assert_eq!(
            err_class(vec![expr_stmt(bin(BinaryOp::Add, int(1), sstr("a")))]),
            "TypeError"
        );
    }

    /// §4.5.10（A4）：`check` 非致命（返回 false 且**继续执行**）；`assert` / `fail` 致命。
    #[test]
    fn a4_check_nonfatal_assert_and_fail_fatal() {
        // check(true) → true。
        assert_eq!(
            run_str(vec![expr_stmt(call("check", vec![bool_(true)]))]),
            "true"
        );
        // check(false) → false；后续语句仍执行（继续）。
        assert_eq!(
            run_str(vec![
                ldecl("r", call("check", vec![bool_(false), sstr("soft")])),
                decl("after", int(7)),
                expr_stmt(ident("after")),
            ]),
            "7"
        );
        assert_eq!(
            run_str(vec![
                ldecl("r", call("check", vec![bool_(false)])),
                expr_stmt(ident("r")),
            ]),
            "false"
        );
        // check 非 bool → TypeError。
        assert_eq!(
            err_class(vec![expr_stmt(call("check", vec![int(1)]))]),
            "TypeError"
        );

        // assert(true) → nil（继续）；assert(false) → AssertionError（致命）。
        assert_eq!(
            run_str(vec![expr_stmt(call("assert", vec![bool_(true)]))]),
            "nil"
        );
        let e = eval_module(&prog(vec![expr_stmt(call(
            "assert",
            vec![bool_(false)],
        ))]))
        .unwrap_err();
        assert_eq!(e.class_name(), "AssertionError");
        assert_eq!(e.message(), "断言失败");
        let e = eval_module(&prog(vec![expr_stmt(call(
            "assert",
            vec![bool_(false), sstr("boom")],
        ))]))
        .unwrap_err();
        assert_eq!(e.class_name(), "AssertionError");
        assert_eq!(e.message(), "断言失败：boom");

        // fail() → AssertionError，消息 `fail()`；fail(msg) → `{msg}`。
        let e = eval_module(&prog(vec![expr_stmt(call("fail", vec![]))])).unwrap_err();
        assert_eq!(e.class_name(), "AssertionError");
        assert_eq!(e.message(), "fail()");
        let e = eval_module(&prog(vec![expr_stmt(call("fail", vec![sstr("boom")]))])).unwrap_err();
        assert_eq!(e.message(), "boom");
    }

    /// §4.5.9（A5）：struct 数据面（`len` / `keys` / `has` / display / `==`）**不含**方法字段。
    #[test]
    fn a5_struct_data_plane_excludes_method_fields() {
        let def = || {
            struct_decl(
                "P",
                vec![
                    StructMember::Field(field_init("x", int(0))),
                    StructMember::Method(FnDecl {
                        span: sp(),
                        name: "m".to_string(),
                        params: vec![],
                        body: Body::Expr(int(1)),
                    }),
                ],
            )
        };
        let with_m = || lit_struct("P", vec![field_init("x", int(1))]);
        let anon = || {
            e(ExprKind::StructLit(StructLit {
                type_name: None,
                fields: vec![field_init("x", int(1))],
            }))
        };
        // `==` 忽略方法字段：带方法实例 == 无方法匿名 struct（数据面相同）。
        assert_eq!(
            run_str(vec![
                def(),
                ldecl("a", with_m()),
                ldecl("b", anon()),
                expr_stmt(bin(BinaryOp::Eq, ident("a"), ident("b"))),
            ]),
            "true"
        );
        // len / keys 仅数据字段。
        assert_eq!(
            run_str(vec![
                def(),
                ldecl("a", with_m()),
                expr_stmt(call("len", vec![ident("a")])),
            ]),
            "1"
        );
        assert_eq!(
            run_str(vec![
                def(),
                ldecl("a", with_m()),
                expr_stmt(call("keys", vec![ident("a")])),
            ]),
            "[\"x\"]"
        );
        // display 仅数据字段。
        assert_eq!(
            run_str(vec![def(), ldecl("a", with_m()), expr_stmt(ident("a"))]),
            "{x: 1}"
        );
        // has：方法名 → false；数据字段 → true。
        assert_eq!(
            run_str(vec![
                def(),
                ldecl("a", with_m()),
                expr_stmt(call("has", vec![sstr("m"), ident("a")])),
            ]),
            "false"
        );
        assert_eq!(
            run_str(vec![
                def(),
                ldecl("a", with_m()),
                expr_stmt(call("has", vec![sstr("x"), ident("a")])),
            ]),
            "true"
        );
    }

    /// §4.5.9（A6）：`==` 环安全（重访即相等）+ 身份优先；`!=` 取反；不报错、不死循环。
    #[test]
    fn a6_equality_is_cycle_safe_and_identity_first() {
        // `a = [0]; a[0] = a` → a = [a]（自引用环）；b 同构。
        let mk = |name: &str| -> Vec<Stmt> {
            vec![
                ldecl(name, arr(vec![int(0)])),
                assign_seg(name, vec![LvalueSegKind::Index(int(0))], ident(name)),
            ]
        };
        let mut stmts = mk("a");
        stmts.extend(mk("b"));
        stmts.push(expr_stmt(bin(BinaryOp::Eq, ident("a"), ident("b"))));
        assert_eq!(run_str(stmts), "true");

        // 身份优先：a == a → true；a != a → false。
        assert_eq!(
            run_str(vec![
                ldecl("a", arr(vec![int(1)])),
                expr_stmt(bin(BinaryOp::Eq, ident("a"), ident("a"))),
            ]),
            "true"
        );
        assert_eq!(
            run_str(vec![
                ldecl("a", arr(vec![int(1)])),
                expr_stmt(bin(BinaryOp::Ne, ident("a"), ident("a"))),
            ]),
            "false"
        );
    }

    /// §3.6：`render_dump` 为纯函数；行格式 `名字 ： 值`（全角冒号）；空链 → 空串。
    #[test]
    fn dump_render_is_pure_and_formats_lines() {
        assert_eq!(render_dump(&[]), "");
        let entries = vec![
            (Rc::from("x"), Value::Int(2)),
            (Rc::from("s"), Value::string("hi")),
            (Rc::from("b"), Value::Bool(true)),
        ];
        assert_eq!(render_dump(&entries), "x ： 2\ns ： hi\nb ： true\n");
        // 分隔串 = U+0020 + U+FF1A（全角冒号）+ U+0020，逐字符断言。
        let one = render_dump(&[(Rc::from("k"), Value::Int(1))]);
        let cs: Vec<char> = one.chars().collect();
        assert_eq!(
            cs,
            vec!['k', ' ', '\u{ff1a}', ' ', '1', '\n'],
            "行格式必须是 `<name> ： <value>`"
        );
    }

    /// §3.6：可见链**内→外**、同层**声明序（slot 升序）**、**遮蔽去重**；含捕获与全局。
    #[test]
    fn dump_visible_entries_inner_to_outer_shadow_dedup() {
        let interp = Interp::new();
        interp
            .globals
            .borrow_mut()
            .define_named("x", Value::Int(1), false);
        interp
            .globals
            .borrow_mut()
            .define_named("g", Value::Int(9), false);
        let child = Env::child_after(&interp.globals);
        child.borrow_mut().define_named("x", Value::Int(2), false);
        child.borrow_mut().define_named("y", Value::Int(3), false);
        let cell: Cell = Rc::new(RefCell::new(Value::Int(7)));
        let scope = Scope {
            env: Rc::clone(&child),
            captured: Rc::new(vec![CapturedVar {
                name: Rc::from("z"),
                cell,
                kind: BindingKind::Var,
                home_label: Arc::from("block 1:1"),
            }]),
            self_val: None,
        };
        let entries = interp.visible_entries(&scope);
        let got: Vec<(String, String)> = entries
            .iter()
            .map(|(n, v)| (n.to_string(), v.to_string()))
            .collect();
        // 内层 x（遮蔽全局 x）、内层 y、捕获 z、全局 g；全局 x 被去重。
        assert_eq!(
            got,
            vec![
                ("x".to_string(), "2".to_string()),
                ("y".to_string(), "3".to_string()),
                ("z".to_string(), "7".to_string()),
                ("g".to_string(), "9".to_string()),
            ]
        );
        assert_eq!(render_dump(&entries), "x ： 2\ny ： 3\nz ： 7\ng ： 9\n");
    }

    /// `DebugScope` 可执行、返回体块值；日志渲染由 render_debug 测试覆盖。
    #[test]
    fn debug_scope_runs_and_returns_block_value() {
        let stmts = vec![
            decl("x", int(1)),
            st(StmtKind::DebugScope {
                body: vec![assign_var("x", int(2))],
                close_span: sp(),
            }),
        ];
        assert_eq!(run_str(stmts), "nil");
    }

    /// §10.3（N1）：帧栈自最外层→最内层；进入 Call 先把当前帧 span 更新为调用点，再压新帧。
    #[test]
    fn traceback_frames_follow_call_site_rule() {
        let call_at = |name: &str, at: Span| {
            Spanned::new(
                ExprKind::Call {
                    callee: Box::new(Spanned::new(ExprKind::Ident(name.to_string()), at)),
                    args: vec![],
                },
                at,
            )
        };
        // inner 体内错误节点 `1 / 0` 位于 (30,5)；首节点 span = 该语句 span。
        let inner_body = Body::Block(block(vec![Spanned::new(
            StmtKind::Expr(Spanned::new(
                ExprKind::Binary {
                    op: BinaryOp::Div,
                    left: Box::new(int(1)),
                    right: Box::new(int(0)),
                },
                Span::new(30, 5),
            )),
            Span::new(30, 5),
        )]));
        let outer_body = Body::Block(block(vec![Spanned::new(
            StmtKind::Expr(call_at("inner", Span::new(20, 3))),
            Span::new(20, 3),
        )]));
        let program = prog(vec![
            fn_decl("inner", &[], inner_body),
            fn_decl("outer", &[], outer_body),
            Spanned::new(
                StmtKind::Expr(call_at("outer", Span::new(10, 1))),
                Span::new(10, 1),
            ),
        ]);
        let run = eval_module_traced(&program);
        assert_eq!(
            run.result.as_ref().unwrap_err().class_name(),
            "ZeroDivisionError"
        );
        // 三帧：模块（外层调用点）→ outer（内层调用点）→ inner（错误节点）。
        assert_eq!(run.frames.len(), 3);
        assert_eq!(run.frames[0].span, Span::new(10, 1));
        assert_eq!(run.frames[1].span, Span::new(20, 3));
        assert_eq!(run.frames[2].span, Span::new(30, 5));
        // 帧名（§8.4）。
        assert_eq!(run.frame_name(&run.frames[0]).as_ref(), "<module>");
        assert_eq!(run.frame_name(&run.frames[1]).as_ref(), "outer");
        assert_eq!(run.frame_name(&run.frames[2]).as_ref(), "inner");
        // 模块帧 func_id = 0；函数帧 id 互不相同。
        assert_eq!(run.frames[0].func_id, 0);
        assert_ne!(run.frames[1].func_id, run.frames[2].func_id);
    }

    /// 端到端：`lex` + `parse` + `eval_module`（parser 当前最小子集）。
    #[test]
    fn end_to_end_lex_parse_eval_smoke() {
        assert_eq!(
            eval_src("let x = 1\nx").map(|v| v.to_string()).unwrap(),
            "1"
        );
        assert_eq!(
            eval_src("let s = \"hi\"\ns").map(|v| v.to_string()).unwrap(),
            "hi"
        );
        // 语法错误经 `R` 冒泡（`SyntaxError`）。
        assert_eq!(eval_src("1 2").unwrap_err().class_name(), "SyntaxError");
    }

    // ---- P3.9b 高阶内置：端到端 / 求值器集成 ---------------------------------

    /// P3.9b 端到端（`lex` + `parse` + `eval_module`）：`map` 经求值器**路由到高阶表**；
    /// 回调非函数 → `TypeError`（而非 `NameError`，证明 `is_builtin` / `call_with` 已接通）。
    #[test]
    fn e2e_hof_map_routes_and_rejects_non_function_callback() {
        let e = eval_src("map(1, [1, 2])").unwrap_err();
        assert_eq!(e.class_name(), "TypeError");
        assert_eq!(e.message(), "不可调用：int 不是函数");
    }

    /// P3.9b 端到端（`lex` + `parse` + `eval_module`）：高阶内置的 `data-last` 容器类型与
    /// 参数个数校验（`TypeError`）。
    #[test]
    fn e2e_hof_data_last_and_arg_count_checks() {
        assert_eq!(eval_src("sortBy(nil, [3, 1])").unwrap_err().class_name(), "TypeError");
        assert_eq!(eval_src("each(1)").unwrap_err().class_name(), "TypeError");
        assert_eq!(eval_src("reduce(nil, 0)").unwrap_err().class_name(), "TypeError");
    }

    /// P3.9b：真实用户**闭包**经求值器（`Invoke` 注入）驱动 `map` / `reduce` / 闭包捕获 / `filter`。
    ///
    /// 说明：本机 parser 仍在并行实现 lambda 语法（`core-dev` P3.4/P3.5），故用**程序化 AST**
    /// 构造闭包（`eval_src` 的 lex+parse 路径暂无法产生 lambda）；HOF 的**路由**已由上面两条
    /// `lex+parse+eval` 用例覆盖。本用例端到端验证「闭包捕获 + 调用帧 + 回调注入」全链路。
    #[test]
    fn hof_drives_user_closures_through_evaluator() {
        // map(fn(x) x * 2, [1, 2, 3]) → [2, 4, 6]
        let map_prog = prog(vec![
            ldecl(
                "double",
                lambda(&["x"], Body::Expr(bin(BinaryOp::Mul, ident("x"), int(2)))),
            ),
            expr_stmt(call(
                "map",
                vec![ident("double"), arr(vec![int(1), int(2), int(3)])],
            )),
        ]);
        assert_eq!(eval_module(&map_prog).unwrap().to_string(), "[2, 4, 6]");

        // reduce(fn(a, b) a + b, 0, [1, 2, 3]) → 6
        let reduce_prog = prog(vec![
            ldecl(
                "add",
                lambda(&["a", "b"], Body::Expr(bin(BinaryOp::Add, ident("a"), ident("b")))),
            ),
            expr_stmt(call(
                "reduce",
                vec![ident("add"), int(0), arr(vec![int(1), int(2), int(3)])],
            )),
        ]);
        assert_eq!(eval_module(&reduce_prog).unwrap().to_string(), "6");

        // 闭包捕获外层变量（A2）：k = 10; map(fn(x) x + k, [1, 2]) → [11, 12]
        let cap_prog = prog(vec![
            ldecl("k", int(10)),
            ldecl(
                "addk",
                lambda(&["x"], Body::Expr(bin(BinaryOp::Add, ident("x"), ident("k")))),
            ),
            expr_stmt(call("map", vec![ident("addk"), arr(vec![int(1), int(2)])])),
        ]);
        assert_eq!(eval_module(&cap_prog).unwrap().to_string(), "[11, 12]");

        // filter 谓词经求值器返回非 bool → TypeError（ConditionNotBool）。
        let bad_prog = prog(vec![
            ldecl("bad", lambda(&["x"], Body::Expr(ident("x")))),
            expr_stmt(call("filter", vec![ident("bad"), arr(vec![int(1)])])),
        ]);
        let e = eval_module(&bad_prog).unwrap_err();
        assert_eq!(e.class_name(), "TypeError");
        assert_eq!(e.message(), "条件必须是 bool，得到 int");
    }
}

#[cfg(test)]
mod t12_tests {
    use super::*;
    fn run(src: &str, args: &[&str]) -> R<Value> {
        let tokens = crate::lexer::lex(src, 0)?;
        let program = crate::parser::parse(&tokens)?;
        eval_module_traced_with_args(&program, &args.iter().map(|s| (*s).to_string()).collect::<Vec<_>>()).result
    }
    #[test]
    fn argv_snapshot_identity_alias_closure_hof_and_shadowing() {
        let src = r#"
assert(argv == argv)
assert(type(argv) == "function")
assert(str(argv) == "<fn argv>")
let f = argv
let saved = f()
saved[0] = "changed"
assert(f()[0] == "中")
let store = [f]
assert(store[0]() == f())
let object = {"call": f}
assert(object.call() == f())
fn capture() => f()
assert(capture() == f())
let out = map((x) => f(), [1,2])
assert(out[0] == f())
fn apply(z) => z()
assert(apply(f) == f())
let argv = () => ["shadow"]
assert(argv()[0] == "shadow")
f()
"#;
        assert_eq!(run(src, &["中", "", "--json"]).unwrap().to_string(), r#"["中", "", "--json"]"#);
        assert_eq!(run("argv()", &[]).unwrap().to_string(), "[]");
        assert_eq!(run("argv()", &["fresh"]).unwrap().to_string(), r#"["fresh"]"#);
        assert_eq!(run("argv()", &[]).unwrap().to_string(), "[]");
    }
    #[test]
    fn argv_bad_arity_has_call_site_and_no_added_user_frame() {
        let tokens = crate::lexer::lex("let f = argv\nf(1)\n", 0).unwrap();
        let program = crate::parser::parse(&tokens).unwrap();
        let result = eval_module_traced_with_args(&program, &[]);
        assert_eq!(result.frames.len(), 1);
        let e = result.result.unwrap_err();
        assert_eq!(e.message(), "函数 argv 期待 0 个参数，得到 1");
        assert_eq!(e.span(), Some(Span::new(2, 1)));
    }
}


#[cfg(test)]
mod t12_scope_elision_tests {
    use super::*;
    fn eval(src: &str) -> Value {
        let tokens = crate::lexer::lex(src, 0).unwrap();
        let program = crate::parser::parse(&tokens).unwrap();
        eval_module(&program).unwrap()
    }
    #[test]
    fn declaration_free_loop_closures_share_outer_cell() {
        eval(r#"
fn make() {
    var x = 0
    var i = 0
    let fs = [nil, nil, nil]
    while i < 3 {
        fs[i] = () => x
        x += 1
        i += 1
    }
    fs
}
let fs = make()
assert(fs[0]() == 3)
assert(fs[1]() == 3)
assert(fs[2]() == 3)
"#);
    }
    #[test]
    fn loops_with_decl_fn_or_struct_keep_fresh_bindings() {
        eval(r#"
var i = 0
let fs = [nil, nil, nil]
while i < 3 {
    let current = i
    fs[i] = () => current
    i += 1
}
assert(fs[0]() == 0)
assert(fs[1]() == 1)
assert(fs[2]() == 2)
i = 0
while i < 3 {
    fn f() => f
    fs[i] = f
    i += 1
}
assert(fs[0]() == fs[0])
assert(fs[1]() == fs[1])
assert(fs[0] != fs[1])
i = 0
while i < 3 {
    struct S { n: i }
    fs[i] = S {}
    i += 1
}
assert(fs[0].n == 0)
assert(fs[1].n == 1)
assert(fs[2].n == 2)
"#);
    }
    #[test]
    fn nested_shadowing_and_for_cells_are_unchanged() {
        eval(r#"
let marker = 42
var i = 0
let fs = [nil, nil, nil]
while i < 3 {
    if true { let marker = i
        fs[i] = () => marker }
    i += 1
}
assert(marker == 42)
assert(fs[0]() == 0)
assert(fs[1]() == 1)
assert(fs[2]() == 2)
for n in range(3) { fs[n] = () => n }
assert(fs[0]() == 0)
assert(fs[1]() == 1)
assert(fs[2]() == 2)
"#);
    }
    #[test]
    fn declaration_free_loops_preserve_break_continue_return() {
        assert_eq!(eval(r#"
fn work() {
    var i = 0
    var total = 0
    while i < 10 {
        i += 1
        if i == 2 { continue }
        if i == 5 { return total }
        total += i
    }
    -1
}
assert(work() == 8)
var i = 0
while true {
    i += 1
    if i == 3 { break }
}
i
"#).as_int(), Some(3));
    }
    #[test]
    fn empty_scope_has_identical_visible_dump_order_and_values() {
        let interp = Interp::new();
        interp.globals.borrow_mut().define_named("a", Value::Int(7), true);
        interp.globals.borrow_mut().define_named("b", Value::Int(8), false);
        let scope = Scope { env: Rc::clone(&interp.globals), captured: Rc::new(Vec::new()), self_val: None };
        let outer = scope.child();
        outer.env.borrow_mut().define_named("a", Value::Int(9), true);
        let empty = outer.child();
        let visible = |s: &Scope| render_dump(&interp.visible_entries(s));
        assert_eq!(visible(&outer), "a ： 9\nb ： 8\n");
        assert_eq!(visible(&empty), visible(&outer));
    }
}

#[cfg(test)]
mod t13_call_join_tests {
    use super::*;

    fn run(src: &str) -> R<Value> {
        let tokens = crate::lexer::lex(src, 0)?;
        let program = crate::parser::parse(&tokens)?;
        eval_module(&program)
    }

    #[test]
    fn t13_callback_parameters_keep_fresh_cells_and_reassignment() {
        run(r#"
let fs = map((x) => { x += 10
    () => { x += 1
        x }
}, [1, 2, 3])
assert(fs[0]() == 12)
assert(fs[1]() == 13)
assert(fs[0]() == 13)
assert(fs[2]() == 14)
fn direct(x) { x += 1
    x }
assert(direct(8) == 9)
"#).unwrap();
    }

    #[test]
    fn t13_callbacks_keep_snapshot_container_alias_and_left_to_right() {
        run(r#"
let a = [1]
let b = [2]
let source = [a, b]
var order = ""
let results = map((x) => { order = order + str(x[0])
    x[0] += 10
    source[1] = [99]
    x
}, source)
assert(order == "12")
assert(a[0] == 11)
assert(b[0] == 12)
assert(results[0] == a)
assert(results[1] == b)
assert(source[1][0] == 99)
assert(reduce((acc, x) => acc * 10 + x, 0, [1, 2, 3]) == 123)
"#).unwrap();
    }

    #[test]
    fn t13_callback_keeps_captured_self_and_shadowing() {
        run(r#"
let o = { n: 7, build: () => map((x) => self.n + x, [1, 2]) }
assert(o.build() == [8, 9])
let shadow = (argv) => argv + 1
assert(map(shadow, [2, 3]) == [3, 4])
fn direct(x, y) => x + y
assert(direct(2, 3) == 5)
assert(map((x) => direct(x, 4), [1, 2]) == [5, 6])
"#).unwrap();
    }

    #[test]
    fn t13_callback_arity_error_keeps_call_site_without_pushing_frame() {
        let tokens = crate::lexer::lex("let f = (x, y) => x + y\nmap(f, [1])\n", 0).unwrap();
        let program = crate::parser::parse(&tokens).unwrap();
        let result = eval_module_traced(&program);
        assert_eq!(result.frames.len(), 1);
        let error = result.result.unwrap_err();
        assert_eq!(error.message(), "函数 <fn> 期待 2 个参数，得到 1");
        assert_eq!(error.span(), Some(Span::new(2, 1)));
    }

    #[test]
    fn t13_callback_body_error_keeps_callback_and_module_frames() {
        let tokens = crate::lexer::lex("fn bad(x) => x / 0\nmap(bad, [1])\n", 0).unwrap();
        let program = crate::parser::parse(&tokens).unwrap();
        let result = eval_module_traced(&program);
        assert_eq!(result.result.as_ref().unwrap_err().class_name(), "ZeroDivisionError");
        assert_eq!(result.frames.len(), 2);
        assert_eq!(result.frames[0].span, Span::new(2, 1));
        assert_eq!(result.frame_name(&result.frames[1]).as_ref(), "bad");
    }

    #[test]
    fn t13_join_keeps_unicode_empty_elements_and_source_alias() {
        run(r#"
let xs = ["", "中", "🦀", ""]
let alias = xs
let text = join("::", xs)
assert(text == "::中::🦀::")
assert(join("", ["中", "🦀"]) == "中🦀")
assert(join("/", []) == "")
assert(join("/", [""]) == "")
alias[1] = "changed"
assert(text == "::中::🦀::")
assert(xs[1] == "changed")
"#).unwrap();
    }

    #[test]
    fn t13_join_error_type_order_and_exact_span_are_unchanged() {
        let span = Span::new(9, 7);
        let error = builtins::call("join", &[Value::Int(1), Value::Nil], span).unwrap_err();
        assert_eq!(error.class_name(), "TypeError");
        assert!(error.message().contains("int"));
        assert_eq!(error.span(), Some(span));
        let items = Value::array(vec![Value::string("ok"), Value::Int(1), Value::Bool(true)]);
        let error = builtins::call("join", &[Value::string(","), items], span).unwrap_err();
        assert_eq!(error.class_name(), "TypeError");
        assert!(error.message().contains("int"));
        assert!(!error.message().contains("bool"));
        assert_eq!(error.span(), Some(span));
    }
}

#[cfg(test)]
mod t15_attempt_tests {
    use super::*;
    fn run(src: &str) -> R<Value> {
        let tokens = crate::lexer::lex(src, 0)?;
        let program = crate::parser::parse(&tokens)?;
        eval_module(&program)
    }
    #[test]
    fn t15_attempt_success_and_recovered_json() {
        run(r#"
let good = attempt(() => jsonParse("{\"n\":3}"))
assert(good.ok && good.value.n == 3 && good.error == nil)
let bad = attempt(() => jsonParse("{"))
assert(!bad.ok && bad.value == nil && bad.error["class"] == "ValueError")
assert(attempt(() => nil).ok)
"#).unwrap();
    }
    #[test]
    fn t15_many_failures_nesting_and_future_trace() {
        run(r#"
var i = 0
while i < 15000 {
 let r = attempt(() => 1/0)
 assert(!r.ok)
 i += 1
}
assert(attempt(() => attempt(() => fail("nested"))).value.ok == false)
fn sum(n) { if n == 0 { 0 } else { n + sum(n-1) } }
assert(sum(20) == 210)
"#).unwrap();
        let tokens=crate::lexer::lex("attempt(() => 1/0)\nfn fresh() => missing\nfresh()",0).unwrap();
        let p=crate::parser::parse(&tokens).unwrap();
        let outcome=eval_module_traced(&p);
        assert_eq!(outcome.result.unwrap_err().class_name(), "NameError");
        assert_eq!(outcome.frames.len(),2);
    }
    #[test]
    fn t15_alias_side_effects_and_escaped_closure_ids() {
        run(r#"
let xs=[0]
var escaped=()=>0
let bad=attempt(() => {
 xs[0]=7
 let local=8
 escaped=()=>local
 fail("after write")
})
assert(!bad.ok && xs[0] == 7 && escaped() == 8)
let good=attempt(()=>xs)
good.value[0]=9
assert(xs[0] == 9)
let f=attempt(() => (()=>42))
assert(f.value() == 42)
"#).unwrap();
    }
    #[test]
    fn t15_boundary_validation_and_shadowing() {
        for source in ["attempt()", "attempt(1)", "attempt((x)=>x)", "attempt(unknown)", "attempt(()=>1,2)"] {
            let e=run(source).unwrap_err();
            assert!(matches!(e.class_name(), "TypeError"|"NameError"));
        }
        run(r#"
assert(attempt(() => attempt(1)).error["class"] == "TypeError")
assert(attempt(argv).ok)
fn attempt(x)=>x+2
assert(attempt(3)==5)
"#).unwrap();
    }
    #[test]
    fn t15_recoverable_error_classes_and_json_data() {
        for (body, class) in [
            ("missing", "NameError"), ("1+true", "TypeError"),
            ("[1][9]", "IndexError"), ("({}).missing", "FieldError"),
            ("1/0", "ZeroDivisionError"), ("int(\"bad\")", "ValueError"),
            ("readFile(\"Temp/T15-runtime/not-existing-input.xyz\")", "IOError"),
            ("fail(\"x\")", "AssertionError"),
            ("9223372036854775807+1", "OverflowError")
        ] {
            let src=format!("let r=attempt(() => {body})\nassert(!r.ok && r.error[\"class\"] == \"{class}\")\njsonStringify(r)");
            assert!(run(&src).unwrap().as_str().is_some(),"{body}");
        }
    }
    #[test]
    fn t15_nonrecoverable_classification_and_preserved_state() {
        let span=Span::new(9,4);
        let errors=[LzError::Recursion {depth:10001,limit:10000,span},
            LzError::Overflow {span,msg:OverflowMsg::Capacity},
            LzError::CosmosAnswer {span},
            LzError::Syntax {span,msg:crate::error::SyntaxMsg::IncompleteExpr}];
        for error in errors { assert!(!Interp::attempt_recoverable(&error)); }
        let f=run("()=>1").unwrap();
        let mut interp=Interp::new();
        interp.depth=RECURSION_LIMIT;
        interp.trace.push(TraceFrame {func_id:0,span});
        let before=interp.trace.clone();
        assert_eq!(interp.attempt_call(&[f],span).unwrap_err().class_name(),"RecursionError");
        assert_eq!(interp.trace,before);
        assert_eq!(interp.depth,RECURSION_LIMIT);
    }
    #[test]
    fn t15_restores_complete_callers_span_on_success_and_failure() {
        for source in ["()=>1", "()=>1/0"] {
            let f=run(source).unwrap();
            let mut interp=Interp::new();
            let saved=TraceFrame {func_id:0,span:Span::new(33,9)};
            interp.trace.push(saved);
            let result=interp.attempt_call(&[f],Span::new(7,2)).unwrap();
            assert!(result.as_struct().is_some());
            assert_eq!(interp.trace, vec![saved]);
            assert_eq!(interp.depth,0);
        }
    }

}

#[cfg(test)]
mod t16_a_origin_tests {
    use super::*;
    use crate::source::{ModuleId, SourceId, SourceMap, SourceMetadataError as E, SourceRecord};
    fn run(text: &str) -> TracedRun {
        let tokens = crate::lexer::lex(text, 0).unwrap();
        let program = crate::parser::parse(&tokens).unwrap();
        eval_module_traced(&program)
    }
    fn sources() -> Rc<SourceMap> {
        let mut map = SourceMap::new();
        for name in ["entry.lfz", "lib.lfz"] {
            map.insert(SourceRecord { identity: None, display_path: name.into(), loaded: None }).unwrap();
        }
        Rc::new(map)
    }
    fn attach_error(run: &mut TracedRun) {
        run.attach_origins(sources(), vec![SourceId(0); run.frames.len()], Some(SourceId(0))).unwrap();
    }
    fn retained(run: &TracedRun) {
        assert_eq!(run.error_source().unwrap().display_path, "entry.lfz");
        assert_eq!(run.frame_source(0).unwrap().display_path, "entry.lfz");
    }
    #[test]
    fn t16_a_legacy_origins_are_absent() {
        for text in ["1", "missing", "fn f() => 1/0\nf()"] {
            let out = run(text);
            assert!(out.origins.is_none());
            assert!(out.frame_source(0).is_none());
            assert!(out.error_source().is_none());
        }
    }
    #[test]
    fn t16_a_home_module_is_integer_entry_for_all_legacy_closures() {
        for text in ["() => 1", "fn f() => 1\nf", "fn outer() => () => 1\nouter()"] {
            let out = run(text);
            let Value::Func(f) = out.result.unwrap() else { panic!("expected closure") };
            assert_eq!(f.user.as_ref().unwrap().home_module, ModuleId::ENTRY);
        }
        assert_eq!(Interp::new().active_module, ModuleId::ENTRY);
    }
    #[test]
    fn t16_a_valid_sources_use_frame_indices_and_can_replace_atomically() {
        let mut out = run("fn f() => 1/0\nf()");
        assert_eq!(out.frames.len(), 2);
        out.attach_origins(sources(), vec![SourceId(0), SourceId(1)], Some(SourceId(1))).unwrap();
        assert_eq!(out.frame_source(0).unwrap().display_path, "entry.lfz");
        assert_eq!(out.frame_source(1).unwrap().display_path, "lib.lfz");
        assert_eq!(out.error_source().unwrap().display_path, "lib.lfz");
        assert!(out.frame_source(2).is_none());
        assert!(out.frame_source(usize::MAX).is_none());
        attach_error(&mut out);
        retained(&out);
    }
    #[test]
    fn t16_a_rejected_error_metadata_preserves_old_sidecar_and_order() {
        let mut out = run("fn f() => 1/0\nf()");
        attach_error(&mut out);
        assert_eq!(out.attach_origins(sources(), vec![SourceId(99)], None), Err(E::FrameCount { expected: 2, actual: 1 }));
        retained(&out);
        assert_eq!(out.attach_origins(sources(), vec![SourceId(99), SourceId(98)], None), Err(E::UnknownSource { id: SourceId(99) }));
        retained(&out);
        assert_eq!(out.attach_origins(sources(), vec![SourceId(0), SourceId(1)], None), Err(E::MissingErrorSource));
        retained(&out);
        assert_eq!(out.attach_origins(sources(), vec![SourceId(0), SourceId(1)], Some(SourceId(99))), Err(E::UnknownSource { id: SourceId(99) }));
        retained(&out);
    }
    #[test]
    fn t16_a_success_metadata_rejects_error_source_before_its_lookup() {
        let mut out = run("1");
        out.attach_origins(sources(), vec![SourceId(1)], None).unwrap();
        assert_eq!(out.attach_origins(sources(), vec![SourceId(0)], Some(SourceId(99))), Err(E::UnexpectedErrorSource));
        assert_eq!(out.frame_source(0).unwrap().display_path, "lib.lfz");
        assert!(out.error_source().is_none());
    }
    #[test]
    fn t16_a_host_mutation_and_missing_loaded_text_remain_safe() {
        let mut out = run("missing");
        attach_error(&mut out);
        assert!(out.frame_source(0).unwrap().loaded.is_none());
        out.frames.clear();
        assert!(out.frame_source(0).is_none());
        out.result = Ok(Value::Nil);
        assert!(out.error_source().is_none());
        let mut out = run("1");
        out.attach_origins(sources(), vec![SourceId(0)], None).unwrap();
        out.result = Err(type_error(TypeMsg::NotCallable { t: "nil".into() }, Span::new(1, 1)));
        assert!(out.error_source().is_none());
    }
    #[test]
    fn t16_a_attempt_keeps_entry_and_fixed_old_record_shape() {
        let tokens = crate::lexer::lex("() => 1/0", 0).unwrap();
        let program = crate::parser::parse(&tokens).unwrap();
        let mut interp = Interp::new();
        let scope = Scope { env: Rc::clone(&interp.globals), captured: Rc::new(Vec::new()), self_val: None };
        let Flow::Value(f) = interp.exec_stmts(&program.stmts, &scope).unwrap() else { panic!("closure") };
        let saved = TraceFrame { func_id: 0, span: Span::new(9, 3) };
        interp.trace.push(saved);
        let result = interp.attempt_call(&[f], Span::new(5, 2)).unwrap();
        assert_eq!(interp.active_module, ModuleId::ENTRY);
        assert_eq!(interp.trace, vec![saved]);
        assert_eq!(interp.depth, 0);
        let json = crate::json_codec::stringify(&result, Span::new(1, 1)).unwrap();
        assert!(!json.contains("file"));
        run(r#"let r = attempt(() => 1/0)
assert(keys(r) == ["error", "ok", "value"])
assert(keys(r.error) == ["class", "col", "line", "message", "traceback"])
assert(keys(r.error.traceback[0]) == ["col", "func", "line"])
"#).result.unwrap();
    }
}

#[cfg(test)]
mod t16_b_execution_guard_tests {
    use super::*;
    fn parse(text: &str) -> Program {
        crate::parser::parse(&crate::lexer::lex(text, 0).unwrap()).unwrap()
    }
    fn check_error(error: &LzError, span: Span) {
        assert_eq!(error.class_name(), "SyntaxError");
        assert_eq!(error.message(), "模块执行尚未启用");
        assert_eq!(error.span(), Some(span));
    }
    #[test]
    fn t16_b_all_old_evaluation_entrypoints_preflight_entire_root() {
        let p = parse("let x = 1\nexport x");
        let at = Span::new(2, 1);
        check_error(&eval_module(&p).unwrap_err(), at);
        check_error(&run(&p).unwrap_err(), at);
        for out in [eval_module_traced(&p), eval_module_traced_with_args(&p, &["a".into()]),
            on_eval_stack(|| eval_module_traced_on_thread(&p)),
            on_eval_stack(|| eval_module_traced_on_thread_with_args(&p, &["a".into()]))] {
            check_error(out.result.as_ref().unwrap_err(), at);
            assert_eq!(out.frames, vec![TraceFrame { func_id: 0, span: at }]);
            assert_eq!(out.frame_name(&out.frames[0]).as_ref(), "<module>");
            assert!(out.frame_source(0).is_none());
        }
    }
    #[test]
    fn t16_b_late_export_cannot_overwrite_file_or_execute_earlier_failure() {
        let dir = std::path::Path::new("Temp/T16-B-runtime");
        std::fs::create_dir_all(dir).unwrap();
        let path = dir.join("preflight-sentinel.txt");
        std::fs::write(&path, b"original\0bytes").unwrap();
        let text = "writeFile(\"Temp/T16-B-runtime/preflight-sentinel.txt\", \"changed\")\nlet x=1\nexport x";
        let out = eval_module_traced(&parse(text));
        check_error(out.result.as_ref().unwrap_err(), Span::new(3, 1));
        assert_eq!(std::fs::read(&path).unwrap(), b"original\0bytes");
        let out = eval_module_traced(&parse("missing_name\nexport missing_name"));
        check_error(out.result.as_ref().unwrap_err(), Span::new(2, 1));
    }
    #[test]
    fn t16_b_first_declaration_determines_guard_without_loading_dependency() {
        let p = parse("import a from \"./does-not-exist.lfz\"\nexport a");
        check_error(eval_module_traced(&p).result.as_ref().unwrap_err(), Span::new(1, 1));
        let p = parse("let export = 2\nexport + 1");
        assert_eq!(eval_module(&p).unwrap().to_string(), "3");
    }
}

#[cfg(test)]
mod t16_c_tests {
 use super::*;
 use crate::modules::*;
 use crate::source::*;
 pub(super) fn graph(texts:&[&str]) -> ModuleGraph {
  let mut sources=SourceMap::new();let mut units=vec![];
  for (i,text) in texts.iter().enumerate(){
   let loaded=crate::loader::load_source(text).unwrap();let p=crate::parser::parse(&crate::lexer::lex(&loaded.text,0).unwrap()).unwrap();
   let sid=sources.insert(SourceRecord{identity:None,display_path:format!("m{i}.lfz"),loaded:Some(loaded)}).unwrap();
   let imports=p.stmts.iter().filter_map(|s|if let StmtKind::ImportDecl(d)=&s.node{Some(ResolvedImport{alias:d.alias.clone(),alias_span:d.alias_span,path_span:d.path_span,target:ModuleId(1),span:s.span})}else{None}).collect();
   let exports=p.stmts.iter().flat_map(|s|if let StmtKind::ExportDecl(d)=&s.node{d.names.iter().map(|n|ExportBinding{name:n.name.clone(),span:n.span}).collect::<Vec<_>>()}else{vec![]}).collect();
   units.push(ModuleUnit{id:ModuleId(i as u32),source_id:sid,program:p,imports,exports});
  }
  ModuleGraph{sources:Rc::new(sources),initialization_order:(0..texts.len()).rev().map(|i|ModuleId(i as u32)).collect(),entry:ModuleId::ENTRY,units}
 }
 #[test] fn t16_c_module_globals_and_session_isolation(){
  for _ in 0..2 {on_eval_stack(|| { let g=graph(&["import lib from \"./lib.lfz\"\nlet n=100\nassert(lib.inc()==4)\nassert(lib.inc()==5)","var n=3\nfn inc(){n+=1\n n}\nexport inc"]);
  eval_graph_traced_on_thread_with_args(&g,&[]).unwrap().result.unwrap(); });}
 }

 #[test] fn t16_c_defaults_use_home_and_capture_while_overrides_use_caller(){on_eval_stack(||{
  let g=graph(&["import lib from \"./lib.lfz\"\nlet n=100\nlet P=lib.P\nassert(P{}.x==7)\nassert(P{x:n}.x==100)\nlet maker=lib.maker\nlet Q=maker(9)\nassert(Q{}.x==9)","let n=7\nstruct P {x:n}\nfn maker(v){struct Q{x:v}\n Q}\nexport P,maker"]);
  eval_graph_traced_on_thread_with_args(&g,&[]).unwrap().result.unwrap();
 });}
 #[test] fn t16_c_attempt_restores_module_source_and_keeps_escaped_function_id(){on_eval_stack(||{
  let g=graph(&["import lib from \"./lib.lfz\"\nlet n=90\nlet r=attempt(()=>lib.bad())\nassert(!r.ok)\nassert(n==90)\nassert(lib.saved[0]()==8)\nmissing_final","let n=8\nlet saved=[nil]\nfn bad(){saved[0]=()=>n\n 1/0}\nexport bad,saved"]);
  let out=eval_graph_traced_on_thread_with_args(&g,&[]).unwrap();
  assert_eq!(out.result.as_ref().unwrap_err().class_name(),"NameError");
  assert_eq!(out.frames.len(),1);assert_eq!(out.error_source().unwrap().display_path,"m0.lfz");
 });}
 #[test] fn t16_c_error_and_default_frames_have_definition_source(){on_eval_stack(||{
  for (root,dep,expected) in [
   ("import lib from \"./lib.lfz\"\nlib.bad()","fn bad()=>1/0\nexport bad","bad"),
   ("import lib from \"./lib.lfz\"\nlet P=lib.P\nP{}","struct P{x:1/0}\nexport P","P::<defaults>")
  ]{
   let g=graph(&[root,dep]);let out=eval_graph_traced_on_thread_with_args(&g,&[]).unwrap();
   assert_eq!(out.result.as_ref().unwrap_err().class_name(),"ZeroDivisionError");
   assert_eq!(out.error_source().unwrap().display_path,"m1.lfz");
   assert_eq!(out.frame_source(0).unwrap().display_path,"m0.lfz");
   assert_eq!(out.frame_source(1).unwrap().display_path,"m1.lfz");
   assert_eq!(out.frame_name(&out.frames[1]).as_ref(),expected);
  }
 });}
 #[test] fn t16_c_alias_snapshot_self_and_argv_are_shared_per_session(){on_eval_stack(||{
  let g=graph(&["import lib from \"./lib.lfz\"\nlet same=lib\nassert(lib.a==1)\nassert(lib.inc()==2)\nassert(lib.a==1)\nsame.a=50\nassert(lib.a==50)\nassert(lib.arg()[0]==\"x\")\nassert(lib.method()==50)","var a=1\nfn inc(){a+=1\n a}\nfn arg()=>argv()\nfn method()=>self.a\nexport a,inc,arg,method"]);
  eval_graph_traced_on_thread_with_args(&g,&["x".into()]).unwrap().result.unwrap();
 });}
 #[test] fn t16_c_invalid_graphs_are_rejected_before_initialization(){on_eval_stack(||{
  for mutation in 0..7{
   let mut g=graph(&["import lib from \"./lib.lfz\"\nmissing_root","missing_dep\nexport missing_dep"]);
   match mutation{
    0=>g.entry=ModuleId(99),1=>g.units[1].id=ModuleId(0),2=>g.units[1].source_id=g.units[0].source_id,
    3=>g.initialization_order=vec![ModuleId(0),ModuleId(1)],4=>g.units[0].imports[0].alias="changed".into(),
    5=>g.units[1].exports[0].name="changed".into(),_=>g.units[0].imports[0].target=ModuleId(99)
   }
   assert!(matches!(eval_graph_traced_on_thread_with_args(&g,&[]),Err(GraphExecutionError::InvalidGraph{..})));
  }
 });}
 #[test] fn t16_c_initialization_failure_never_runs_entry(){on_eval_stack(||{
  let g=graph(&["import lib from \"./lib.lfz\"\nfail(\"entry must not execute\")","missing_dependency"]);
  let out=eval_graph_traced_on_thread_with_args(&g,&[]).unwrap();
  assert_eq!(out.result.as_ref().unwrap_err().class_name(),"NameError");
  assert_eq!(out.frames.len(),1);assert_eq!(out.error_source().unwrap().display_path,"m1.lfz");
 });}

 #[test] fn t16_c_defaults_resource_check_precedes_home_switch(){on_eval_stack(||{
  let g=graph(&["struct P{x:1}\nP"]);
  let value=eval_graph_traced_on_thread_with_args(&g,&[]).unwrap().result.unwrap();
  let mut i=Interp::new();i.globals.borrow_mut().define_named("P",value,false);
  i.modules=Some(vec![ModuleInstance{env:Rc::clone(&i.globals),namespace:None,state:ModuleState::Ready,source:SourceId(0)}]);
  let scope=Scope{env:Rc::clone(&i.globals),captured:Rc::new(vec![]),self_val:None};
  let p=crate::parser::parse(&crate::lexer::lex("P{}",0).unwrap()).unwrap();
  let StmtKind::Expr(expr)=&p.stmts[0].node else{panic!("expression")};
  let saved=TraceFrame{func_id:0,span:Span::new(11,7)};
  i.trace.push(saved);i.trace_sources.push(SourceId(0));i.depth=RECURSION_LIMIT;
  let error=match i.eval_expr(expr,&scope){Err(e)=>e,Ok(_)=>panic!("expected resource error")};assert_eq!(error.class_name(),"RecursionError");
  assert_eq!(i.depth,RECURSION_LIMIT);assert_eq!(i.trace.len(),1);assert_eq!(i.trace_sources,vec![SourceId(0)]);
  assert_eq!(i.active_module,ModuleId::ENTRY);
 });}
 #[test] fn t16_c_default_return_propagates_to_enclosing_function(){on_eval_stack(||{
  let g=graph(&["fn build(){struct P{x:if true {return 7}}\n P{}\n 99}\nassert(build()==7)"]);
  eval_graph_traced_on_thread_with_args(&g,&[]).unwrap().result.unwrap();
 });}
}

#[cfg(test)]
mod t17_tests {
 use super::*;
 #[test] fn t17_api_boundary() {
  let p=crate::parser::parse(&crate::lexer::lex("1",0).unwrap()).unwrap();
  let r=eval_module_traced_with_args_and_limits(&p,&[],EvalLimits{max_steps:Some(2),..Default::default()});
  assert!(r.result.is_ok());
 }
}

#[cfg(test)]
mod t17_boundaries {
 use super::*;
 use std::sync::{Arc,atomic::{AtomicBool,Ordering}};
 use std::time::{Instant,Duration};
 fn run(text:&str,l:EvalLimits)->TracedRun {on_eval_stack(move || {
  let p=crate::parser::parse(&crate::lexer::lex(text,0).unwrap()).unwrap();
  eval_module_traced_on_thread_with_args_and_limits(&p,&[],l)
 })}
 fn budget(n:u64)->EvalLimits{EvalLimits{max_steps:Some(n),..Default::default()}}
 fn reason(r:TracedRun,want:crate::error::ExecutionLimitReason){assert!(matches!(*r.result.unwrap_err(),LzError::ExecutionLimit{reason,..} if reason==want));}
 #[test] fn exact_steps_and_no_final_poll(){
  use crate::error::ExecutionLimitReason::StepBudget;
  for _ in 0..3 {reason(run("1",budget(0)),StepBudget);reason(run("1",budget(1)),StepBudget);
   assert!(run("1",budget(2)).result.is_ok());assert!(run("let x=1\nx",budget(4)).result.is_ok());
   reason(run("let x=1\nx",budget(3)),StepBudget);assert!(run("1",budget(u64::MAX)).result.is_ok());}
 }
 #[test] fn empty_has_no_poll_and_cancel_priority(){
  let token=Arc::new(AtomicBool::new(true));let l=EvalLimits{max_steps:Some(0),deadline:Some(Instant::now()),cancel:Some(token.clone())};
  assert!(run("",l.clone()).result.is_ok());reason(run("1",l.clone()),crate::error::ExecutionLimitReason::Cancelled);
  reason(run("1",l),crate::error::ExecutionLimitReason::Cancelled);
  assert!(token.load(Ordering::Acquire));assert!(run("1",Default::default()).result.is_ok());
 }
 #[test] fn deadline_priority_and_future(){
  reason(run("1",EvalLimits{deadline:Some(Instant::now()),..budget(0)}),crate::error::ExecutionLimitReason::Deadline);
  assert!(run("1",EvalLimits{deadline:Some(Instant::now()+Duration::from_secs(60)),..budget(2)}).result.is_ok());
 }
 #[test] fn loops_recursion_hof_and_nested_attempt_stop(){
  for text in ["while true {}","fn f(){f()}\nf()","map((x)=>x+1,range(100))","attempt(()=>attempt(()=>{while true {}}))","while true {attempt(()=>1/0)}"] {
   reason(run(text,budget(40)),crate::error::ExecutionLimitReason::StepBudget);
  }
 }
 #[test] fn cancellation_between_nodes_and_late_flag(){
  let token=Arc::new(AtomicBool::new(false));let mut i=Interp::new();i.limits.cancel=Some(token.clone());
  i.poll(Span::new(1,1)).unwrap();token.store(true,Ordering::Release);
  assert!(matches!(*i.poll(Span::new(1,1)).unwrap_err(),LzError::ExecutionLimit{reason:crate::error::ExecutionLimitReason::Cancelled,..}));
  let r=run("1",Default::default());token.store(true,Ordering::Release);assert!(r.result.is_ok());
 }
 #[test] fn graph_budget_and_fault_source(){on_eval_stack(||{
  let g=super::t16_c_tests::graph(&["import m from \"./m.lfz\"\nm.f()","fn f(){while true {}}\nexport f"]);
  let r=eval_graph_traced_on_thread_with_args_and_limits(&g,&[],budget(40)).unwrap();
  assert_eq!(r.error_source().unwrap().display_path,"m1.lfz");reason(r,crate::error::ExecutionLimitReason::StepBudget);
 });}
 #[test] fn cross_thread_cancel_after_session_has_executed_and_run_isolation(){
  // 在真实LFZ首语句完成后握手；取消者是另一OS线程，不依赖sleep。
  let token=Arc::new(AtomicBool::new(false));
  let (started_tx,started_rx)=std::sync::mpsc::sync_channel(0);
  let (cancelled_tx,cancelled_rx)=std::sync::mpsc::sync_channel(0);
  let writer=token.clone();
  let host=std::thread::spawn(move || {started_rx.recv().unwrap();writer.store(true,Ordering::Release);cancelled_tx.send(()).unwrap();});
  on_eval_stack(move || {
   let p=crate::parser::parse(&crate::lexer::lex("var x=1\nwhile true {x+=1}",0).unwrap()).unwrap();
   let mut i=Interp::new();i.limits=EvalLimits{cancel:Some(token),..budget(100)};
   let scope=Scope{env:i.globals.clone(),captured:Rc::new(vec![]),self_val:None};
   assert!(i.exec_stmt(&p.stmts[0],&scope).is_ok());
   assert_eq!(i.globals.borrow().get_local(0).unwrap().as_int(),Some(1));
   started_tx.send(()).unwrap();cancelled_rx.recv().unwrap();
   let e=match i.exec_stmt(&p.stmts[1],&scope){Err(e)=>e,Ok(_)=>panic!("cancel must stop next statement")};
   assert!(matches!(*e,LzError::ExecutionLimit{reason:crate::error::ExecutionLimitReason::Cancelled,span} if span==p.stmts[1].span));
  });
  host.join().unwrap();
  assert!(run("1",EvalLimits{cancel:Some(Arc::new(AtomicBool::new(false))),..Default::default()}).result.is_ok());
 }
 #[test] fn all_seven_hofs_propagate_callback_limits_through_attempt(){
  for name in crate::builtins::HOF_NAMES {
   let args=if *name=="reduce" {"(a,x)=>{while true {}},0,[1]"} else {"(x)=>{while true {}},[1]"};
   let text=format!("attempt(()=>{name}({args}))");
   let r=run(&text,budget(50));
   assert!(r.frames.len()>=3,"{name}: callback frame must survive");
   reason(r,crate::error::ExecutionLimitReason::StepBudget);
  }
 }
 #[test] fn diamond_counts_shared_dependency_once_and_has_one_session_budget(){on_eval_stack(||{
  use crate::source::ModuleId;
  let mut g=super::t16_c_tests::graph(&[
   "import left from \"./left.lfz\"\nimport right from \"./right.lfz\"\n1",
   "import leaf from \"./leaf.lfz\"\nexport leaf",
   "import leaf from \"./leaf.lfz\"\nexport leaf",
   "let x=1\nexport x"]);
  g.units[0].imports[1].target=ModuleId(2);
  g.units[1].imports[0].target=ModuleId(3);g.units[2].imports[0].target=ModuleId(3);
  assert!(eval_graph_traced_on_thread_with_args_and_limits(&g,&[],budget(11)).unwrap().result.is_ok());
  let r=eval_graph_traced_on_thread_with_args_and_limits(&g,&[],budget(10)).unwrap();
  assert_eq!(r.error_source().unwrap().display_path,"m0.lfz");
  reason(r,crate::error::ExecutionLimitReason::StepBudget);
 });}
 #[test] fn template_default_limit_preserves_definition_source_and_frame(){on_eval_stack(||{
  let g=super::t16_c_tests::graph(&[
   "import lib from \"./lib.lfz\"\nlet P=lib.P\nattempt(()=>P{})",
   "struct P{x:if true {while true {}}}\nexport P"]);
  let r=eval_graph_traced_on_thread_with_args_and_limits(&g,&[],budget(50)).unwrap();
  assert_eq!(r.error_source().unwrap().display_path,"m1.lfz");
  let last=r.frames.len()-1;
  assert_eq!(r.frame_source(last).unwrap().display_path,"m1.lfz");
  assert!(r.func_names[r.frames[last].func_id as usize].as_ref().unwrap().contains("<defaults>"));
  assert_eq!(r.result.as_ref().unwrap_err().span().unwrap().line,1);
  reason(r,crate::error::ExecutionLimitReason::StepBudget);
 });}

}
#[cfg(test)]
mod t18_runtime_tests {
 use super::*;
 use crate::process_control::*;
 fn args()->Vec<Value>{let exe=if cfg!(windows){"C:\\test.exe"}else{"/bin/true"};vec![Value::array(vec![Value::string(exe)]),Value::Int(10),Value::Int(0)]}
 #[test] fn executable_validation_uses_backend_platform_rules_without_spawn(){
  let paths=if cfg!(windows){vec![(r"C:\test.exe",true),(r"\\server\share\tool.EXE",true),(r"C:test.exe",false),(r"\\?\C:\test.exe",false),(r"C:\tool.cmd",false)]}
   else {vec![("/bin/true",true),("/tmp/空 格",true),("bin/true",false),("",false)]};
  for (path,valid) in paths {
   let mut a=args();a[0]=Value::array(vec![Value::string(path)]);
   assert_eq!(crate::process_control::executable_valid(path),valid,"backend {path}");
   assert_eq!(validate_exec(&a,Span::START).is_ok(),valid,"runtime {path}");
  }
 }
 #[test] fn exec_validation_order_and_disabled_without_spawn(){
  let at=Span::START;let mut a=args();
  assert!(validate_exec(&a,at).is_ok());
  a[0]=Value::array(vec![Value::string("bad\0"),Value::Int(1)]);
  assert_eq!(validate_exec(&a,at).unwrap_err().class_name(),"TypeError");
  a[0]=Value::array(vec![]);assert_eq!(validate_exec(&a,at).unwrap_err().message(),"子进程 argv 不能为空");
  a=args();a[1]=Value::Int(0);a[2]=Value::Nil;
  assert_eq!(validate_exec(&a,at).unwrap_err().class_name(),"TypeError");
  for path in ["test.exe","C:foo.exe","C:\\foo.cmd","\\\\?\\C:\\foo.exe"] {
   a=args();a[0]=Value::array(vec![Value::string(path)]);
   assert_eq!(validate_exec(&a,at).unwrap_err().message(),"子进程程序必须是绝对可执行文件路径");
  }
  let mut i=Interp::new();assert_eq!(i.exec_process(&args(),at).unwrap_err().message(),"子进程能力未启用");
  assert_eq!(builtins::call("exec",&args(),at).unwrap_err().message(),"子进程能力未启用");
 }
 #[test] fn report_utf8_and_unsigned_exit_mapping(){
  let mut i=Interp::new();let at=Span::START;
  let value=i.consume_process_report(ProcessReport{result:Ok(ProcessOutput{stdout:b"ok".to_vec(),stderr:vec![],exit_code:Some(4294967295),signal:None}),diagnostics:vec![]},at).unwrap();
  assert_eq!(value.as_struct().unwrap().borrow().data_len(),4);
  let error=i.consume_process_report(ProcessReport{result:Ok(ProcessOutput{stdout:vec![255],stderr:vec![],exit_code:Some(0),signal:None}),diagnostics:vec![]},at).unwrap_err();
  assert_eq!(error.message(),"子进程输出不是合法 UTF-8");
 }
 #[test] fn global_termination_and_cleanup_diagnostics_are_not_business_result(){
  for failure in [ProcessFailure::Cancelled,ProcessFailure::Deadline]{
   let mut i=Interp::new();let error=i.consume_process_report(ProcessReport{result:Err(failure),diagnostics:vec!["cleanup witness".into()]},Span::START).unwrap_err();
   assert_eq!(error.class_name(),"ExecutionLimitError");assert!(!Interp::attempt_recoverable(&error));
   assert_eq!(i.host_diagnostics,vec!["cleanup witness"]);
  }
 }
 #[test] fn attempt_preserves_cleanup_diagnostics_and_context_defaults_off(){on_eval_stack(||{
  let p=crate::parser::parse(&crate::lexer::lex("attempt(()=>1/0)",0).unwrap()).unwrap();
  let mut i=Interp::new();
  let e=i.consume_process_report(ProcessReport{result:Err(ProcessFailure::Io{operation:"回收".into(),message:"injected".into()}),diagnostics:vec!["injected cleanup".into()]},Span::START).unwrap_err();
  assert!(Interp::attempt_recoverable(&e));
  let scope=Scope{env:i.globals.clone(),captured:Rc::new(vec![]),self_val:None};
  assert!(i.exec_stmts(&p.stmts,&scope).is_ok());assert_eq!(i.host_diagnostics,vec!["injected cleanup"]);
  assert!(!EvalContext::default().capabilities.subprocess);
  assert!(eval_module_traced_on_thread(&p).host_diagnostics().is_empty());
 });}
}

#[cfg(test)]
mod t18b_runtime_tests {
 use super::*;
 use crate::http_control::*;
 fn args()->Vec<Value>{vec![Value::string("GET"),Value::string("http://127.0.0.1/"),Value::array(vec![]),Value::string(""),Value::Int(100),Value::Int(1000)]}
 #[test] fn validation_order_and_shared_helpers_without_network(){
  let mut a=args();assert!(validate_http(&a,Span::START).is_ok());
  a[0]=Value::string("invalid");a[5]=Value::Nil;
  assert_eq!(validate_http(&a,Span::START).unwrap_err().class_name(),"TypeError");
  a=args();a[0]=Value::string("invalid");a[2]=Value::array(vec![Value::array(vec![Value::Int(1),Value::string("x")])]);
  assert_eq!(validate_http(&a,Span::START).unwrap_err().class_name(),"TypeError");
  a=args();a[0]=Value::string("get");a[1]=Value::string("invalid");
  assert_eq!(validate_http(&a,Span::START).unwrap_err().message(),"HTTP method 不受支持");
  a=args();a[2]=Value::array(vec![Value::array(vec![Value::string("Host"),Value::string("x")])]);
  assert_eq!(validate_http(&a,Span::START).unwrap_err().message(),"HTTP headers 非法或超出上限");
  a=args();a[3]=Value::string("x");assert_eq!(validate_http(&a,Span::START).unwrap_err().message(),"HTTP body 非法或超出上限");
  a=args();a[2]=Value::array(vec![Value::array(vec![Value::string("X-Test"),Value::string(" \tx\t ")])]);
  assert_eq!(validate_http(&a,Span::START).unwrap().headers,vec![("X-Test".into(),"x".into())]);
 }
 #[test] fn disabled_and_context_capabilities_are_independent(){
  for subprocess in [false,true]{
   let mut i=Interp::new();i.capabilities=EvalCapabilities{subprocess,http:false};
   assert_eq!(i.http_request(&args(),Span::START).unwrap_err().message(),"HTTP 能力未启用");
  }
  assert!(!EvalContext::default().capabilities.http);
  assert_eq!(builtins::call("httpRequest",&args(),Span::START).unwrap_err().message(),"HTTP 能力未启用");
 }
 #[test] fn non_success_http_status_is_value_duplicate_headers_and_strict_utf8(){
  let mut i=Interp::new();
  let value=i.consume_http_report(HttpReport{result:Ok(HttpResponse{status:404,headers:vec![("set-cookie".into(),"a".into()),("set-cookie".into(),"b".into())],body:b"not found".to_vec()}),diagnostics:vec![]},Span::START).unwrap();
  let object=value.as_struct().unwrap().borrow();
  assert_eq!(object.raw_fields().iter().map(|(k,_)|k.as_str()).collect::<Vec<_>>(),vec!["status","headers","body"]);
  assert_eq!(object.get("status").unwrap().as_int(),Some(404));
  assert_eq!(object.get("headers").unwrap().as_array().unwrap().borrow().len(),2);
  let e=i.consume_http_report(HttpReport{result:Ok(HttpResponse{status:200,headers:vec![],body:vec![255]}),diagnostics:vec![]},Span::START).unwrap_err();
  assert_eq!(e.message(),"HTTP 响应 body 不是合法 UTF-8");assert!(Interp::attempt_recoverable(&e));
 }
 #[test] fn http_diagnostics_survive_attempt_and_global_terminal_reports(){on_eval_stack(||{
  let mut i=Interp::new();i.host_diagnostics.push("process".into());
  let e=i.consume_http_report(HttpReport{result:Err(HttpFailure::Io{operation:"关闭".into(),message:"injected".into()}),diagnostics:vec!["http cleanup".into()]},Span::START).unwrap_err();
  assert!(Interp::attempt_recoverable(&e));assert_eq!(e.span(),Some(Span::START));
  let p=crate::parser::parse(&crate::lexer::lex("attempt(()=>1/0)",0).unwrap()).unwrap();
  let scope=Scope{env:i.globals.clone(),captured:Rc::new(vec![]),self_val:None};assert!(i.exec_stmts(&p.stmts,&scope).is_ok());
  assert_eq!(i.host_diagnostics,vec!["process"]);assert_eq!(i.http_diagnostics,vec!["http cleanup"]);
  for f in [HttpFailure::Cancelled,HttpFailure::Deadline]{let e=i.consume_http_report(HttpReport{result:Err(f),diagnostics:vec![]},Span::START).unwrap_err();assert_eq!(e.class_name(),"ExecutionLimitError");assert!(!Interp::attempt_recoverable(&e));}
  assert!(eval_module_traced_on_thread(&p).http_diagnostics().is_empty());
 });}
}

#[cfg(test)]
mod t19_runtime_tests {
 use super::*;
 use std::path::PathBuf;
 use std::sync::atomic::{AtomicU64,Ordering};
 static NEXT:AtomicU64=AtomicU64::new(0);
 fn fixture(bytes:&[u8])->PathBuf{
  let dir=std::env::current_dir().unwrap().join("Temp/T19-runtime/tests");std::fs::create_dir_all(&dir).unwrap();
  let path=dir.join(format!("{}-{}.txt",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));std::fs::write(&path,bytes).unwrap();path
 }
 fn literal(path:&std::path::Path)->String{format!("{:?}",path.to_string_lossy().replace('\\',"/"))}
 fn run(text:&str,limits:EvalLimits)->TracedRun{on_eval_stack(move||{
  let p=crate::parser::parse(&crate::lexer::lex(text,0).unwrap()).unwrap();eval_module_traced_on_thread_with_args_and_limits(&p,&[],limits)
 })}
 fn released(path:&std::path::Path){
  #[cfg(windows)]{use std::os::windows::fs::OpenOptionsExt;let file=std::fs::OpenOptions::new().read(true).share_mode(0).open(path).unwrap();drop(file);}
  std::fs::remove_file(path).unwrap();
 }
 #[test] fn native_poll_does_not_charge_steps_and_contextless_is_rejected(){
  let mut i=Interp::new();i.limits.max_steps=Some(0);i.line_native_poll(Span::START).unwrap();assert_eq!(i.limits.max_steps,Some(0));
  let e=builtins::call("forEachLine",&[],Span::START).unwrap_err();assert_eq!(e.class_name(),"TypeError");assert!(e.message().contains("evaluator context"));
 }
 #[test] fn early_false_skips_bad_utf8_and_releases_in_living_host(){
  let path=fixture(b"ok\n\xff\n");let text=format!("let r=forEachLine((s,n)=>false,2,{})\nassert(r.lines==1)\nassert(r.stopped)",literal(&path));
  run(&text,Default::default()).result.unwrap();released(&path);
 }
 #[test] fn json_recovery_and_error_outcomes_release_before_host_returns(){
  let path=fixture(b"bad\n1\n\n2\n");let text=format!("var good=0\nvar bad=0\nlet r=forEachLine((s,n)=>{{let r=attempt(()=>jsonParse(s))\nif r.ok {{good+=1}} else {{bad+=1}}\ntrue}},32,{})\nassert(good==2)\nassert(bad==2)\nassert(r.lines==4)\nassert(!r.stopped)",literal(&path));
  run(&text,Default::default()).result.unwrap();released(&path);
  for callback in ["(s,n)=>1","(s,n)=>1/0","(s,n)=>{while true {}}"]{
   let path=fixture(b"x\n");let text=format!("forEachLine({callback},2,{})",literal(&path));
   let r=run(&text,EvalLimits{max_steps:Some(50),..Default::default()});assert!(r.result.is_err());released(&path);
  }
 }
 #[test] fn arity_is_checked_before_open_even_empty_missing_path(){
  let p=fixture(b"");let text=format!("forEachLine(()=>true,1,{})",literal(&p));
  assert_eq!(run(&text,Default::default()).result.unwrap_err().class_name(),"TypeError");released(&p);
  let r=run("forEachLine(()=>true,1,\"missing-before-arity\")",Default::default());assert_eq!(r.result.unwrap_err().class_name(),"TypeError");
 }
 #[test] fn active_cross_thread_cancellation_releases_before_living_host_probe(){
  use std::sync::{Arc,atomic::AtomicBool};use std::time::{Instant,Duration};
  let path=fixture(b"x\n");let marker=fixture(b"");std::fs::remove_file(&marker).unwrap();
  let token=Arc::new(AtomicBool::new(false));let writer=token.clone();let watch=marker.clone();
  let cancel=std::thread::spawn(move||{let end=Instant::now()+Duration::from_secs(5);let mut observed=false;
   while Instant::now()<end{if watch.exists(){observed=true;break;}std::thread::yield_now();}
   writer.store(true,Ordering::Release);observed
  });
  let text=format!("forEachLine((s,n)=>{{writeFile({},\"ready\")\nwhile true {{}}\ntrue}},4,{})",literal(&marker),literal(&path));
  let r=run(&text,EvalLimits{cancel:Some(token),deadline:Some(Instant::now()+Duration::from_secs(10)),..Default::default()});
  assert!(cancel.join().unwrap(),"callback checkpoint must be observed");
  assert!(matches!(*r.result.unwrap_err(),LzError::ExecutionLimit{reason:crate::error::ExecutionLimitReason::Cancelled,..}));
  released(&path);released(&marker);
 }
}

#[cfg(test)]
mod t20_session_tests {
 use super::*;
 fn cell(s:&mut ReplSession,text:&str)->TracedRun{s.eval_cell(text).unwrap().unwrap()}
 #[test] fn persistent_globals_partial_effects_and_dynamic_name_lookup(){on_eval_stack(||{
  let mut s=ReplSession::new(Default::default()).unwrap();
  cell(&mut s,"var calls=0\nfn bump(){calls+=1\n calls}\nlet n=1\nfn read()=>n").result.unwrap();
  cell(&mut s,"bump()").result.unwrap();cell(&mut s,"let n=2").result.unwrap();
  assert_eq!(cell(&mut s,"read()").result.unwrap().as_int(),Some(2));
  let r=cell(&mut s,"calls+=1\nfn saved()=>calls\nmissing");assert!(r.result.is_err());
  assert_eq!(cell(&mut s,"saved()").result.unwrap().as_int(),Some(2));
  assert_eq!(s.interp.depth,0);assert!(s.interp.trace.is_empty());assert!(s.interp.fault_source.is_none());
 });}
 #[test] fn old_function_and_default_sources_and_snapshot_survive_reset(){on_eval_stack(||{
  let mut s=ReplSession::new(Default::default()).unwrap();
  cell(&mut s,"fn old()=>1/0\nstruct P{x:1/0}").result.unwrap();
  let function=cell(&mut s,"old()");assert_eq!(function.error_source().unwrap().display_path,"<repl:1>");
  let defaults=cell(&mut s,"P{}");assert_eq!(defaults.error_source().unwrap().display_path,"<repl:1>");
  assert_eq!(defaults.frame_source(defaults.frames.len()-1).unwrap().display_path,"<repl:1>");
  s.reset();assert_eq!(function.error_source().unwrap().display_path,"<repl:1>");
  assert_eq!(cell(&mut s,"old()").result.unwrap_err().class_name(),"NameError");
 });}
 #[test] fn compile_and_import_failure_do_not_execute_cell_prefix(){on_eval_stack(||{
  let mut s=ReplSession::new(Default::default()).unwrap();
  assert!(s.eval_cell(" // blank\n").unwrap().is_none());assert_eq!(s.cells,0);
  let bad=cell(&mut s,"let =");assert!(bad.result.is_err());assert!(bad.frames.is_empty());assert_eq!(bad.error_source().unwrap().display_path,"<repl:1>");
  cell(&mut s,"var n=0").result.unwrap();
  // 非法import顺序先由正式parser拒绝，REPL不覆盖既有语法错误。
  let r=cell(&mut s,"n=9\nimport lib from \"./missing.lfz\"");
  assert!(matches!(*r.result.unwrap_err(),LzError::Syntax{msg:crate::error::SyntaxMsg::ImportOrder,..}));
  assert_eq!(cell(&mut s,"n").result.unwrap().as_int(),Some(0));
  // 合法声明布局整cell预检，既不加载依赖，也不执行赋值。
  for text in ["import lib from \"./missing.lfz\"\nn=9","n=9\nexport n"] {
   let r=cell(&mut s,text);
   assert!(matches!(*r.result.unwrap_err(),LzError::Syntax{msg:crate::error::SyntaxMsg::ReplModuleUnsupported,..}));
   assert_eq!(cell(&mut s,"n").result.unwrap().as_int(),Some(0));
  }
 });}
 #[test] fn cell_budget_restarts_but_absolute_token_survives_reset(){on_eval_stack(||{
  use std::sync::{Arc,atomic::{AtomicBool,Ordering}};
  let token=Arc::new(AtomicBool::new(false));
  let cfg=ReplConfig{context:EvalContext{limits:EvalLimits{max_steps:Some(2),cancel:Some(token.clone()),..Default::default()},..Default::default()},..Default::default()};
  let mut s=ReplSession::new(cfg).unwrap();
  for _ in 0..3{assert_eq!(cell(&mut s,"1").result.unwrap().as_int(),Some(1));}
  token.store(true,Ordering::Release);s.reset();
  assert!(matches!(*cell(&mut s,"1").result.unwrap_err(),LzError::ExecutionLimit{reason:crate::error::ExecutionLimitReason::Cancelled,..}));
  let mut timed=ReplSession::new(ReplConfig{timeout_ms:Some(0),..Default::default()}).unwrap();
  assert!(matches!(*cell(&mut timed,"1").result.unwrap_err(),LzError::ExecutionLimit{reason:crate::error::ExecutionLimitReason::Deadline,..}));
 });}
 #[test] fn func_capacity_is_terminal_not_attempt_business_error_and_reset_unlocks(){on_eval_stack(||{
  let mut s=ReplSession::new(Default::default()).unwrap();
  cell(&mut s,"var n=0").result.unwrap();
  s.interp.repl_func_limit=Some(s.interp.next_func_id);
  let r=cell(&mut s,"n=5\nattempt(()=>{()=>1})");
  assert!(matches!(*r.result.unwrap_err(),LzError::ExecutionLimit{reason:crate::error::ExecutionLimitReason::ReplCapacity,..}));
  assert!(matches!(s.eval_cell("n"),Err(ReplHostError::Poisoned)));assert_eq!(s.interp.depth,0);
  assert_eq!(s.interp.globals.borrow().get_local(0).unwrap().as_int(),Some(5));
  s.reset();assert_eq!(cell(&mut s,"1").result.unwrap().as_int(),Some(1));
 });}
 #[test] fn admission_bounds_do_not_change_session_metadata(){on_eval_stack(||{
  let mut s=ReplSession::new(Default::default()).unwrap();
  assert!(matches!(s.eval_cell(&"x".repeat(1048577)),Err(ReplHostError::Capacity{kind,..}) if kind=="cell bytes"));
  assert_eq!(s.sources.len(),0);
  s.cells=4096;assert!(matches!(s.eval_cell("1"),Err(ReplHostError::Capacity{kind,..}) if kind=="cells"));assert_eq!(s.sources.len(),0);
  s.cells=0;s.raw_bytes=16777216;assert!(matches!(s.eval_cell("1"),Err(ReplHostError::Capacity{kind,..}) if kind=="source bytes"));assert_eq!(s.sources.len(),0);
 });}
 #[test] fn cleanup_diagnostics_poison_both_lists_without_changing_permissions(){on_eval_stack(||{
  let mut s=ReplSession::new(ReplConfig{context:EvalContext{capabilities:EvalCapabilities{subprocess:true,http:false},..Default::default()},args:vec!["kept".into()],..Default::default()}).unwrap();
  s.interp.host_diagnostics.push("process".into());s.interp.http_diagnostics.push("http".into());
  let r=cell(&mut s,"1");assert_eq!(r.host_diagnostics(),&[String::from("process")]);assert_eq!(r.http_diagnostics(),&[String::from("http")]);
  assert!(matches!(s.eval_cell("2"),Err(ReplHostError::Poisoned)));
  s.reset();assert!(s.interp.capabilities.subprocess);assert!(!s.interp.capabilities.http);
  assert_eq!(cell(&mut s,"argv()[0]").result.unwrap().as_str(),Some("kept"));
 });}
}

#[cfg(test)]
mod t28_push_reuse_tests {
    use super::*;

    fn run(text: &str, max_steps: Option<u64>) -> TracedRun {
        on_eval_stack(move || {
            let tokens = crate::lexer::lex(text, 0).unwrap();
            let program = crate::parser::parse(&tokens).unwrap();
            eval_module_traced_on_thread_with_args_and_limits(&program, &[], EvalLimits { max_steps, ..Default::default() })
        })
    }

    #[test]
    fn push_reuses_vec_in_a_distinct_container_only_without_observers() {
        let mut items = Vec::with_capacity(8);
        items.push(Value::Int(1));
        let binding = RefCell::new(Value::array(items));
        let original = binding.borrow().as_array().unwrap().as_ref().borrow().as_ptr();
        let old_identity = Rc::as_ptr(binding.borrow().as_array().unwrap());
        let array = binding.borrow().as_array().unwrap().clone();
        PendingAssignment::Push { element: Value::Int(2), array }.store(
            || Some(binding.borrow().clone()), |value| *binding.borrow_mut() = value,
        );
        let value = binding.borrow();
        let result = value.as_array().unwrap();
        assert_ne!(Rc::as_ptr(result), old_identity);
        assert_eq!(result.borrow().as_ptr(), original);
        assert_eq!(value.to_string(), "[1, 2]");
    }

    #[test]
    fn weak_and_strong_aliases_prevent_buffer_reuse() {
        for weak_only in [true, false] {
            let binding = RefCell::new(Value::array(vec![Value::Int(1)]));
            let array = binding.borrow().as_array().unwrap().clone();
            let weak = Rc::downgrade(&array);
            let strong = if weak_only { None } else { Some(array.clone()) };
            PendingAssignment::Push { element: Value::Int(2), array }.store(
                || Some(binding.borrow().clone()), |value| *binding.borrow_mut() = value,
            );
            if let Some(old) = strong {
                assert_eq!(old.borrow().len(), 1);
                assert!(!Rc::ptr_eq(&old, binding.borrow().as_array().unwrap()));
            } else {
                assert!(weak.upgrade().is_none());
            }
        }
    }

    #[test]
    fn push_assignment_preserves_alias_shadow_capture_and_rebinding() {
        for source in [
            "var a=[1]\nlet old=a\na=push(2,a)\nassert(old==[1])\nassert(a==[1,2])",
            "var a=[1]\nfn push(x,xs)=>[9]\na=push(2,a)\nassert(a==[9])",
            "fn build(){var a=[]\n fn add(x){a=push(x,a)\n a}\n add}\nlet add=build()\nassert(add(1)==[1])\nassert(add(2)==[1,2])",
            "var a=[1]\nfn element(){a=[7]\n8}\na=push(element(),a)\nassert(a==[7,8])",
            "var a=[]\na=push(a,a)\nassert(len(a)==1)\nassert(a[0]==[])",
            "var a=[1]\nvar b=[]\nb=push(2,a)\nassert(a==[1])\nassert(b==[1,2])",
            "let a=1\nlet r=attempt(()=>{a=push(2,a)})\nlet plain=attempt(()=>push(2,a))\nassert(r.error.message==plain.error.message)",
        ] {
            let result = run(source, None);
            assert!(result.result.is_ok(), "{source}: {:?}", result.result);
        }
    }

    #[test]
    fn push_assignment_keeps_ast_budget_and_does_not_mutate_on_failure() {
        let source = "var a=[]\na=push(1,a)\na";
        assert_eq!(run(source, Some(8)).result.unwrap().to_string(), "[1]");
        assert_eq!(run(source, Some(7)).result.unwrap_err().class_name(), "ExecutionLimitError");
        let result = run("let a=[1]\nlet r=attempt(()=>{a=push(2,a)})\nassert(!r.ok)\nassert(a==[1])", None);
        assert!(result.result.is_ok());
    }
}

#[cfg(test)]
mod t29_frame_tests {
    use super::*;

    fn run(text: &str) -> TracedRun {
        on_eval_stack(move || {
            let program = crate::parser::parse(&crate::lexer::lex(text, 0).unwrap()).unwrap();
            eval_module_traced_on_thread(&program)
        })
    }

    #[test]
    fn escaping_parameter_cells_and_rebindings_are_independent() {
        for text in [
            "let functions=map((x)=>()=>x,[1,2,3])\nassert(map((f)=>f(),functions)==[1,2,3])",
            "let functions=map((x)=>{x+=10\n()=>x},[1,2,3])\nassert(map((f)=>f(),functions)==[11,12,13])",
            "let functions=map((x)=>{let x=x+10\n()=>x},[1,2])\nassert(map((f)=>f(),functions)==[11,12])",
            "assert(map((x)=>map((y)=>x+y,[10,20]),[1,2])==[[11,21],[12,22]])",
        ] {
            let result = run(text);
            assert!(result.result.is_ok(), "{text}: {:?}", result.result);
        }
    }

    #[test]
    fn errors_release_frames_and_preserve_attempt_side_effects() {
        let result = run("var seen=[]\nlet r=attempt(()=>map((x)=>{seen=push(x,seen)\n1/(x-2)},[1,2,3]))\nassert(!r.ok)\nassert(seen==[1,2])\nassert(map((x)=>x+1,[4,5])==[5,6])");
        assert!(result.result.is_ok(), "{:?}", result.result);
    }

    #[test]
    fn module_callback_fault_keeps_definition_source() {
        on_eval_stack(|| {
            let graph=super::t16_c_tests::graph(&["import lib from \"./lib.lfz\"\nmap(lib.bad,[1,2])", "fn bad(x)=>1/(x-2)\nexport bad"]);
            let result=eval_graph_traced_on_thread_with_args(&graph,&[]).unwrap();
            assert_eq!(result.result.as_ref().unwrap_err().class_name(), "ZeroDivisionError");
            assert_eq!(result.error_source().unwrap().display_path,"m1.lfz");
            assert_eq!(result.frame_source(result.frames.len()-1).unwrap().display_path,"m1.lfz");
        });
    }

    #[test]
    fn empty_cached_frames_drop_values_and_detach_captured_cells() {
        let parent=Env::root();
        let frame=Env::child_after(&parent);
        frame.borrow_mut().prepare_call(&parent,&["x".into()],Arc::from("fn f"));
        let array=Value::array(vec![Value::Int(1)]);
        let weak=Rc::downgrade(array.as_array().unwrap());
        frame.borrow_mut().define(array);
        assert!(frame.borrow_mut().release_call(1));
        assert!(weak.upgrade().is_none());
        frame.borrow_mut().prepare_call(&parent,&["x".into()],Arc::from("fn f"));
        frame.borrow_mut().define(Value::Int(10));
        let captured=frame.borrow_mut().capture_local(0).unwrap();
        assert!(frame.borrow_mut().release_call(1));
        frame.borrow_mut().prepare_call(&parent,&["x".into()],Arc::from("fn f"));
        frame.borrow_mut().define(Value::Int(20));
        assert_eq!(captured.borrow().as_int(),Some(10));
        assert_eq!(frame.borrow().get_local(0).unwrap().as_int(),Some(20));
    }
}

struct CsvGroupConfig {
    where_field:String,equals:String,group_field:String,sum_field:String,
}
fn csv_bad_type(name:&str,v:&Value,expected:&str,span:Span)->Box<LzError>{
    type_error(TypeMsg::BadOperands{op:name.into(),lt:v.type_name().into(),rt:expected.into()},span)
}
fn csv_data_error(at:crate::csv::CsvPos,reason:String,span:Span)->Box<LzError>{
    value_error(ValueMsg::CsvData{offset:at.offset,line:at.line,column:at.column,
        record:at.record,field:at.field,reason},span)
}
fn csv_decimal_i64(text:&str)->Option<i64>{
    let text=text.trim();
    let digits=text.strip_prefix('+').or_else(||text.strip_prefix('-')).unwrap_or(text);
    if digits.is_empty()||!digits.bytes().all(|b|b.is_ascii_digit()){return None;}
    text.parse::<i64>().ok()
}

#[cfg(test)]
mod t30_csv_builtin_tests {
    use super::*;
    use std::sync::{Arc, atomic::{AtomicBool, Ordering as AtomicOrdering}};
    use std::time::{Duration, Instant};
    fn run(src: &str) -> TracedRun {
        on_eval_stack(move || eval_module_traced_on_thread(
            &crate::parser::parse(&crate::lexer::lex(src, 0).unwrap()).unwrap()))
    }
    fn fixture(name: &str, bytes: &[u8]) -> String {
        let path = std::env::current_dir().unwrap().join("Temp/T30").join(name);
        std::fs::write(&path, bytes).unwrap();
        path.to_string_lossy().replace('\\', "/")
    }
    #[test]
    fn csv_both_builtins_execute_real_records_and_json() {
        let path=fixture("csv-builtin-positive.csv", "region,amount,status\n东,12,paid\n西,not-an-int,void\n东,-2,paid\n".as_bytes());
        let src=format!(r#"let rows=csvRead("{path}")
let {{region:string,amount:string,status:string}}=rows[0]
assert(region=="东" && int(amount)==12 && status=="paid")
let totals=csvGroupSum({{whereField:"status",equals:"paid",groupField:"region",sumField:"amount"}},"{path}")
assert(jsonStringify(totals)=="{{\"东\":10}}")
"#);
        let result=run(&src);
        assert!(result.result.is_ok(),"{:?}",result.result.err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn csv_empty_header_only_quoted_multiline_and_json_order() {
        let path=fixture("csv-builtin-empty.csv",b"");
        let read=format!("csvRead(\"{path}\")");
        let err=run(&read).result.unwrap_err();
        assert_eq!(err.class_name(),"ValueError");
        assert_eq!(err.span(),Some(Span::new(1,1)));
        assert!(err.message().ends_with("缺少标题记录"));
        std::fs::write(&path,b"g,v,s\n").unwrap();
        let src=format!("assert(csvRead(\"{path}\")==[])\nassert(jsonStringify(csvGroupSum({{whereField:\"s\",equals:\"yes\",groupField:\"g\",sumField:\"v\"}},\"{path}\"))==\"{{}}\")");
        assert!(run(&src).result.is_ok());
        std::fs::write(&path,"g,v,s\n\"b\nx\",0,yes\n,1,yes\na,-1,yes\n".as_bytes()).unwrap();
        let src=format!(r#"let rows=csvRead("{path}")
assert(len(rows)==3 && rows[0].g=="b\nx")
let result=csvGroupSum({{whereField:"s",equals:"yes",groupField:"g",sumField:"v"}},"{path}")
        assert(jsonStringify(result)=="{{\"\":1,\"a\":-1,\"b\\nx\":0}}")"#);
        assert!(run(&src).result.is_ok(),"{:?}",run(&src).result.err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn csv_config_preflight_order_template_methods_and_context() {
        let path=fixture("csv-builtin-config.csv",b"");
        for (src,class,part) in [
            ("csvRead()","TypeError","期待 1 个参数"),
            ("csvGroupSum({x:1},123)","TypeError","string"),
            ("csvGroupSum({},\"missing.csv\")","ValueError","缺少字段：whereField"),
            ("csvGroupSum({whereField:\"a\",equals:\"b\",groupField:\"c\",sumField:\"d\",z:1,a:2},\"missing.csv\")","ValueError","含多余字段：a"),
            ("csvGroupSum({whereField:1,equals:2,groupField:\"c\",sumField:\"d\"},\"missing.csv\")","TypeError","'whereField'"),
            ("csvRead","NameError","csvRead"),
            ("csvGroupSum","NameError","csvGroupSum"),
            ("let csvRead=1\ncsvRead(\"bad\")","TypeError","不可调用"),
            ("let csvGroupSum=1\ncsvGroupSum({},\"bad\")","TypeError","不可调用"),
            ("struct C {whereField:\"a\"}\ncsvGroupSum(C,\"bad\")","TypeError","struct instance"),
        ] {
            let err=run(src).result.unwrap_err();
            assert_eq!(err.class_name(),class,"{src}: {err}");
            assert!(err.message().contains(part),"{src}: {err}");
        }
        for src in [
            "csvRead(\"bad\0path\")",
            "csvGroupSum({whereField:\"a\",equals:\"b\",groupField:\"c\",sumField:\"d\"},\"bad\0path\")",
        ] {
            let err=run(src).result.unwrap_err();
            assert_eq!(err.class_name(),"ValueError");
            assert!(err.message().contains("路径不能包含 NUL"));
        }
        let src=format!("assert(len(csvRead(\"{path}\"))==0)");
        assert!(run(&src).result.unwrap_err().message().contains("缺少标题"));
        let span=Span::new(8,3);
        for name in ["csvRead","csvGroupSum"] {
            for err in [
                builtins::call(name,&[],span).unwrap_err(),
                builtins::call_with(name,&[],span,&mut |_,_,_|Ok(Value::Nil)).unwrap_err(),
            ]{
                assert_eq!(err.span(),Some(span));
                assert!(err.message().contains("evaluator context"));
            }
        }
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn csv_data_errors_preserve_byte_position_and_script_span() {
        let path=fixture("csv-builtin-errors.csv",b"");
        let config="{whereField:\"s\",equals:\"yes\",groupField:\"g\",sumField:\"v\"}";
        for (bytes,part,pos) in [
            (b"g,g\n".as_slice(),"标题重复","记录 1，行 1，字节列 3，字段 2，字节偏移 2"),
            (b"g,\n".as_slice(),"标题不能为空","记录 1，行 1，字节列 3，字段 2，字节偏移 2"),
            (b"g,v,s\nx\n".as_slice(),"字段数不匹配：期待 3，得到 1","记录 2，行 2，字节列 1，字段 1，字节偏移 6"),
            (b"g,v,s\n\"x\" ,1,yes\n".as_slice(),"闭合引号后只能是逗号","记录 2，行 2，字节列 4，字段 1，字节偏移 9"),
            (b"g,v,s\nx,\xff,yes\n".as_slice(),"不是合法 UTF-8","记录 2，行 2，字节列 3，字段 2，字节偏移 8"),
            (b"g,v,s\n\"x\nz".as_slice(),"引号字段未闭合","记录 2，行 3，字节列 2"),
        ] {
            std::fs::write(&path,bytes).unwrap();
            for src in [format!("csvRead(\"{path}\")"),format!("csvGroupSum({config},\"{path}\")")] {
                let e=run(&src).result.unwrap_err();
                assert_eq!(e.class_name(),"ValueError","{src}: {e}");
                assert_eq!(e.span(),Some(Span::new(1,1)));
                assert!(e.message().contains(part) && e.message().contains(pos),"{e}");
            }
        }
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn csv_group_sum_numeric_edges_and_attempt_boundary() {
        let path=fixture("csv-builtin-amount.csv",b"g,v,s\nx,no,skip\nx,\xc2\xa0+0007\xc2\xa0,yes\nx,-7,yes\n");
        let config="{whereField:\"s\",equals:\"yes\",groupField:\"g\",sumField:\"v\"}";
        let src=format!("assert(jsonStringify(csvGroupSum({config},\"{path}\"))==\"{{\\\"x\\\":0}}\")");
        assert!(run(&src).result.is_ok());
        for (amount,valid) in [("-9223372036854775808",true),("9223372036854775807",true),
            ("9223372036854775808",false),("1_0",false),("١",false),("",false)] {
            std::fs::write(&path,format!("g,v,s\nx,{amount},yes\n")).unwrap();
            let src=format!("csvGroupSum({config},\"{path}\")");
            let result=run(&src).result;
            if valid {assert!(result.is_ok(),"{amount}: {result:?}");}
            else {
                let err=result.unwrap_err();
                assert_eq!(err.class_name(),"ValueError");
                assert!(err.message().contains("字段不是合法 i64 十进制整数"));
            }
        }
        std::fs::write(&path,b"g,v,s\nx,9223372036854775807,yes\nx,1,yes\nx,-1,yes\n").unwrap();
        let src=format!("let r=attempt(()=>csvGroupSum({config},\"{path}\"))\nassert(!r.ok && r.error[\"class\"]==\"OverflowError\")");
        assert!(run(&src).result.is_ok(),"{:?}",run(&src).result.err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn csv_pipeline_shadowing_argument_order_and_wide_group_result() {
        let path=fixture("csv-builtin-pipeline.csv",b"g,v,s\nx,1,yes\n");
        let src=format!(r#"let rows="{path}" |> csvRead()
assert(rows[0].v=="1")
let sum="{path}" |> csvGroupSum({{whereField:"s",equals:"yes",groupField:"g",sumField:"v"}})
assert(sum.x==1)
var hit=0
fn once(x){{hit+=1
x}}
let bad=attempt(()=>csvRead(once("{path}"),once(1)))
assert(!bad.ok && hit==2 && bad.error["class"]=="TypeError")
fn f(){{let csvRead=(p)=>42
csvRead("irrelevant")}}
assert(f()==42)"#);
        let result=run(&src);
        assert!(result.result.is_ok(),"{:?}",result.result.err());
        std::fs::remove_file(path).unwrap();
        let path=fixture("csv-builtin-wide.csv",b"g,v,s\n");
        let mut data=b"g,v,s\n".to_vec();
        for n in 0..8193 {data.extend_from_slice(format!("k{n},1,yes\n").as_bytes());}
        std::fs::write(&path,data).unwrap();
        let src=format!("let r=csvGroupSum({{whereField:\"s\",equals:\"yes\",groupField:\"g\",sumField:\"v\"}},\"{path}\")\nassert(len(r)==8193)\nassert(r.k0==1 && r.k8192==1)");
        let result=run(&src);
        assert!(result.result.is_ok(),"{:?}",result.result.err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn csv_native_poll_does_not_consume_ast_steps_and_terminal_attempt_cannot_swallow() {
        on_eval_stack(||{
            let path=fixture("csv-builtin-steps.csv",b"g,v,s\nx,1,yes\n");
            let token=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let mut interp=Interp::new();
            interp.limits.max_steps=Some(0);
            let control=interp.limits.max_steps;
            assert!(interp.csv_read(&[Value::string(&path)],Span::START).is_ok());
            let config=Value::object(vec![
                ("whereField".into(),Value::string("s")),("equals".into(),Value::string("yes")),
                ("groupField".into(),Value::string("g")),("sumField".into(),Value::string("v"))]);
            assert!(interp.csv_group_sum(&[config.clone(),Value::string(&path)],Span::START).is_ok());
            assert_eq!(interp.limits.max_steps,control);
            interp.limits.cancel=Some(token.clone());
            token.store(true,std::sync::atomic::Ordering::Release);
            for result in [interp.csv_read(&[Value::string(&path)],Span::START),
                interp.csv_group_sum(&[config,Value::string(&path)],Span::START)] {
                let error=result.unwrap_err();
                assert_eq!(error.class_name(),"ExecutionLimitError");
                assert!(!Interp::attempt_recoverable(&error));
            }
            std::fs::remove_file(path).unwrap();
        });
    }
    #[cfg(windows)]
    #[test]
    fn csv_builtin_releases_handle_after_success_and_failure_in_same_host() {
        use std::os::windows::fs::OpenOptionsExt;
        let path=fixture("csv-builtin-release.csv",b"g,v,s\nx,1,yes\n");
        let open=||std::fs::OpenOptions::new().read(true).share_mode(0).open(&path);
        let held=std::fs::File::open(&path).unwrap();
        assert!(open().is_err(),"negative control: live handle blocks exclusive reopen");
        drop(held);
        assert!(open().is_ok(),"positive control: live host can reopen");
        let cfg="{whereField:\"s\",equals:\"yes\",groupField:\"g\",sumField:\"v\"}";
        for src in [format!("csvRead(\"{path}\")"),format!("csvGroupSum({cfg},\"{path}\")")] {
            assert!(run(&src).result.is_ok());
            assert!(open().is_ok(),"success must release owned reader");
        }
        std::fs::write(&path,b"g,v,s\nbad\n").unwrap();
        for src in [format!("csvRead(\"{path}\")"),format!("csvGroupSum({cfg},\"{path}\")")] {
            assert_eq!(run(&src).result.unwrap_err().class_name(),"ValueError");
            assert!(open().is_ok(),"error must release owned reader");
        }
        std::fs::remove_file(path).unwrap();
    }

    // =====================================================================
    // 05D resource evidence: end-to-end mid-run cancel/deadline and release.
    //
    // The witness is the cfg(test) thread-local allocator witness in
    // `crate::csv::tests`. It observes only exact-size allocations made on the
    // arming thread, so it can be armed on the evaluator big-stack thread and
    // fire at the Nth matching allocation. We flag 257-byte allocations: the
    // final object builder copies each key via `String::with_capacity(key.len())`,
    // which is exactly 257 bytes for a 257-ASCII-byte CSV group key.
    // =====================================================================

    fn parse_program(src: &str) -> Program {
        crate::parser::parse(&crate::lexer::lex(src, 0).unwrap()).unwrap()
    }

    // Run a real LFZ program on the evaluator big-stack thread with caller limits,
    // arming the allocation witness on that same thread. Returns the run and the
    // number of matching-size allocations observed before the guard dropped.
    fn run_armed<F>(src: String, limits: EvalLimits, arm: F) -> (TracedRun, usize)
    where
        F: FnOnce() -> crate::csv::tests::WitnessGuard + Send,
    {
        on_eval_stack(move || {
            let program = parse_program(&src);
            let guard = arm();
            let run = eval_module_traced_on_thread_with_args_and_limits(&program, &[], limits);
            let copies = guard.copies();
            drop(guard);
            (run, copies)
        })
    }

    // One 257-byte ASCII key per group; every row matches the filter with sum 1.
    fn group_csv(path: &str, groups: usize) {
        let mut data = String::with_capacity(groups * 262 + 8);
        data.push_str("g,v,s\n");
        for n in 0..groups {
            data.push_str(&format!("{n:0257}"));
            data.push_str(",1,yes\n");
        }
        std::fs::write(path, data.as_bytes()).unwrap();
    }

    fn group_sum_src(path: &str) -> String {
        // `csvGroupSum` starts at line 2, col 19: the Call node / LFZ call span.
        format!(
            "let cfg={{whereField:\"s\",equals:\"yes\",groupField:\"g\",sumField:\"v\"}}\n\
             let r=attempt(()=>csvGroupSum(cfg,\"{path}\"))\nassert(false)\n0"
        )
    }

    // Count 257-byte allocations without firing. Construction is the final `groups`
    // per-key copies, so `total - groups` is the reader+aggregation prefix.
    fn group_sum_prefix(path: &str, groups: usize) -> (String, usize) {
        let src = group_sum_src(path);
        let token = Arc::new(AtomicBool::new(false));
        let (_run, total) = run_armed(
            src.clone(),
            EvalLimits { cancel: Some(token.clone()), ..Default::default() },
            {
                let t = token.clone();
                move || crate::csv::tests::WitnessGuard::record_cancel_on_allocation_at(257, t, usize::MAX)
            },
        );
        assert!(!token.load(AtomicOrdering::Acquire), "counter mode must never fire");
        assert_eq!(total, 4 * groups,
            "allocation model (reader+aggregation+construction = 4/group) drifted: {total}");
        (src, total - groups)
    }

    #[test]
    fn csv_group_sum_cancel_inside_final_index_construction_stops_at_internal_poll() {
        let path = fixture("csv-builtin-construct-cancel.csv", b"");
        let groups = 10_000usize;
        group_csv(&path, groups);
        let (src, pre) = group_sum_prefix(&path, groups);

        let token = Arc::new(AtomicBool::new(false));
        let (run, copies) = run_armed(
            src,
            EvalLimits { cancel: Some(token.clone()), ..Default::default() },
            {
                let t = token.clone();
                move || crate::csv::tests::WitnessGuard::record_cancel_on_allocation_at(257, t, pre + 1)
            },
        );
        // `attempt` is non-recoverable for ExecutionLimit, so the whole program
        // stops here: `assert(false)` is never reached and no value is published.
        let err = run.result.expect_err("cancel inside construction must not be swallowed by attempt");
        assert_eq!(err.class_name(), "ExecutionLimitError");
        assert!(matches!(*err, LzError::ExecutionLimit {
            reason: crate::error::ExecutionLimitReason::Cancelled, ..
        }), "{err}");
        assert_eq!(err.span(), Some(Span::new(2, 19)), "LFZ call span");
        // Prefix (reader+header+aggregation) completed; the first final-construction
        // key copy fired. The builder polls its cumulative 8192-byte accumulator
        // inside the index loop (257-byte keys reach it after 32 copies), so the
        // internal check must stop here. An implementation that skips the internal
        // polls would copy all `groups` keys before any outward poll.
        assert!(copies > pre, "witness fired before final construction: {copies} <= {pre}");
        assert!(copies <= pre + 8192,
            "{} construction key copies exceed one internal poll window", copies - pre);
        assert!(copies < pre + groups,
            "skipping the internal polls would copy all {groups} keys");
        println!("[05D-construct] groups={groups} prefix={pre} copies={copies} total={} \
                  construction_copies={}", pre + groups, copies - pre);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn csv_group_sum_cancel_at_last_aggregation_copy_never_enters_construction() {
        let path = fixture("csv-builtin-preconstruct-cancel.csv", b"");
        let groups = 10_000usize;
        group_csv(&path, groups);
        let (src, pre) = group_sum_prefix(&path, groups);

        let token = Arc::new(AtomicBool::new(false));
        let (run, copies) = run_armed(
            src,
            EvalLimits { cancel: Some(token.clone()), ..Default::default() },
            {
                let t = token.clone();
                move || crate::csv::tests::WitnessGuard::record_cancel_on_allocation_at(257, t, pre)
            },
        );
        let err = run.result.expect_err("last aggregation cancel must terminate");
        assert_eq!(err.class_name(), "ExecutionLimitError");
        assert!(matches!(*err, LzError::ExecutionLimit {
            reason: crate::error::ExecutionLimitReason::Cancelled, ..
        }), "{err}");
        assert_eq!(err.span(), Some(Span::new(2, 19)));
        // Firing on the last pre-construction allocation means the per-row poll
        // aborts before `try_object_with_poll` is entered: zero construction copies.
        assert_eq!(copies, pre, "no construction key copy may follow the last aggregation copy");
        println!("[05D-last-agg] groups={groups} prefix={pre} copies={copies} construction_copies=0");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn csv_read_cancel_mid_record_decode_after_open_terminates_before_publish() {
        let key = "a".repeat(257);
        let path = fixture("csv-builtin-read-cancel.csv",
            format!("g,v,s\n{key},1,yes\n").as_bytes());
        let src = format!("let r=attempt(()=>csvRead(\"{path}\"))\nassert(false)\n0");
        let token = Arc::new(AtomicBool::new(false));
        let (run, copies) = run_armed(
            src,
            EvalLimits { cancel: Some(token.clone()), ..Default::default() },
            {
                let t = token.clone();
                move || crate::csv::tests::WitnessGuard::record_cancel_on_allocation_at(257, t, 1)
            },
        );
        // `CsvReader::open` already succeeded; the first 257-byte allocation is this
        // row's decoded group field, so the cancel lands mid-decode, not at entry.
        let err = run.result.expect_err("mid-decode cancel must not be swallowed by attempt");
        assert_eq!(err.class_name(), "ExecutionLimitError");
        assert!(matches!(*err, LzError::ExecutionLimit {
            reason: crate::error::ExecutionLimitReason::Cancelled, ..
        }), "{err}");
        assert_eq!(err.span(), Some(Span::new(1, 19)), "LFZ call span");
        assert_eq!(copies, 1, "first 257-byte allocation is the decoded record field");
        println!("[05D-read] key_len=257 copies={copies} (first 257-byte alloc = decoded field)");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn csv_group_sum_deadline_inside_final_index_construction() {
        let path = fixture("csv-builtin-construct-deadline.csv", b"");
        let groups = 10_000usize;
        group_csv(&path, groups);
        let (src, pre) = group_sum_prefix(&path, groups);

        let deadline = Instant::now() + Duration::from_millis(1000);
        assert!(Instant::now() < deadline, "deadline must be future at entry");
        let (run, copies) = run_armed(
            src,
            EvalLimits { deadline: Some(deadline), ..Default::default() },
            move || crate::csv::tests::WitnessGuard::record_deadline_on_allocation_at(257, deadline, pre + 1),
        );
        let err = run.result.expect_err("deadline inside construction must terminate");
        assert_eq!(err.class_name(), "ExecutionLimitError");
        assert!(matches!(*err, LzError::ExecutionLimit {
            reason: crate::error::ExecutionLimitReason::Deadline, ..
        }), "{err}");
        assert_eq!(err.span(), Some(Span::new(2, 19)));
        assert!(copies > pre && copies <= pre + 8192 && copies < pre + groups,
            "deadline must stop at the internal poll: {copies} vs prefix {pre}");
        println!("[05D-deadline] groups={groups} prefix={pre} copies={copies} construction_copies={}",
            copies - pre);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn csv_group_sum_cancel_precedes_deadline_at_the_same_construction_event() {
        let path = fixture("csv-builtin-priority.csv", b"");
        let groups = 10_000usize;
        group_csv(&path, groups);
        let (src, pre) = group_sum_prefix(&path, groups);

        let token = Arc::new(AtomicBool::new(false));
        let deadline = Instant::now() + Duration::from_millis(1000);
        assert!(Instant::now() < deadline, "deadline must be future at entry");
        let (run, copies) = run_armed(
            src,
            EvalLimits { cancel: Some(token.clone()), deadline: Some(deadline), ..Default::default() },
            {
                let t = token.clone();
                move || crate::csv::tests::WitnessGuard::record_cancel_and_deadline_on_allocation(
                    257, t, deadline, pre + 1)
            },
        );
        // Both stop conditions become true at the same allocation; the consumer's
        // cancel-first check must report Cancelled, never Deadline.
        let err = run.result.expect_err("combined stop must terminate");
        assert_eq!(err.class_name(), "ExecutionLimitError");
        assert!(matches!(*err, LzError::ExecutionLimit {
            reason: crate::error::ExecutionLimitReason::Cancelled, ..
        }), "cancel must take priority over deadline: {err}");
        assert_eq!(err.span(), Some(Span::new(2, 19)));
        assert!(copies > pre && copies <= pre + 8192 && copies < pre + groups);
        println!("[05D-priority] groups={groups} prefix={pre} copies={copies} reason=Cancelled");
        std::fs::remove_file(path).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn csv_group_sum_cancel_holds_and_releases_real_host_file_during_same_call() {
        use std::os::windows::fs::OpenOptionsExt;
        let path = fixture("csv-builtin-live-release.csv", b"");
        let groups = 10_000usize;
        group_csv(&path, groups);
        let (src, pre) = group_sum_prefix(&path, groups);
        let open = || std::fs::OpenOptions::new().read(true).share_mode(0).open(&path);

        // Live-host controls: an external handle blocks share_mode(0), dropping it
        // makes the same live host reopen succeed.
        let held = std::fs::File::open(&path).unwrap();
        assert!(open().is_err(), "negative control: a live host handle blocks exclusive reopen");
        drop(held);
        assert!(open().is_ok(), "positive control: the same live host can reopen");

        let token = Arc::new(AtomicBool::new(false));
        let entered = Arc::new(AtomicBool::new(false));
        let release = Arc::new(AtomicBool::new(false));
        let src2 = src.clone();
        let (token2, entered2, release2) = (token.clone(), entered.clone(), release.clone());
        std::thread::scope(|s| {
            let handle = s.spawn(move || {
                on_eval_stack(move || {
                    let program = parse_program(&src2);
                    let limits = EvalLimits { cancel: Some(token2.clone()), ..Default::default() };
                    let guard = crate::csv::tests::WitnessGuard::record_cancel_and_pause_on_allocation(
                        257, token2, entered2, release2, pre + 1);
                    let run = eval_module_traced_on_thread_with_args_and_limits(&program, &[], limits);
                    let copies = guard.copies();
                    drop(guard);
                    let err = run.result.expect_err("paused cancel must terminate the builtin");
                    assert_eq!(err.class_name(), "ExecutionLimitError");
                    assert!(matches!(*err, LzError::ExecutionLimit {
                        reason: crate::error::ExecutionLimitReason::Cancelled, ..
                    }), "{err}");
                    assert_eq!(err.span(), Some(Span::new(2, 19)));
                    assert!(copies > pre && copies <= pre + 8192 && copies < pre + groups,
                        "internal poll: {copies} vs prefix {pre}");
                })
            });
            let start = Instant::now();
            while !entered.load(AtomicOrdering::Acquire) {
                if start.elapsed() > Duration::from_secs(10) { break; }
                std::thread::yield_now();
            }
            let saw = entered.load(AtomicOrdering::Acquire);
            // Probe the live host while the builtin is paused inside construction.
            // Record only, release first, then assert (a failed assert must not hang
            // the paused worker waiting for `release`).
            let mid_ok = saw.then(|| open().is_ok());
            release.store(true, AtomicOrdering::Release);
            handle.join().unwrap();
            assert!(saw, "witness never reached final construction");
            assert_eq!(mid_ok, Some(false),
                "negative control: builtin must hold the real file mid-call");
            println!("[05D-live] groups={groups} prefix={pre} mid_call_exclusive_open_ok={mid_ok:?}");
        });
        // After the terminal return the owned reader is finished, so the same live
        // host can take an exclusive handle on the file.
        assert!(open().is_ok(), "positive control: terminal return releases the OS handle");
        std::fs::remove_file(path).unwrap();
    }
}

#[cfg(test)]
mod t30_record_tests {
    use super::*;
    use crate::ast::{RecordBinding, RecordType};
    use std::sync::{Arc, atomic::{AtomicBool, Ordering as AtomicOrdering}};

    fn parsed(src: &str) -> Program {
        crate::parser::parse(&crate::lexer::lex(src, 0).unwrap()).unwrap()
    }
    fn run(src: &str) -> TracedRun {
        on_eval_stack(move || eval_module_traced_on_thread(&parsed(src)))
    }
    fn binding(name: &str, expected: RecordType, line: u32, col: u32) -> RecordBinding {
        RecordBinding { name: name.into(), name_span: Span::new(line, col),
            type_span: Span::new(line, col + name.len() as u32 + 2), expected }
    }
    fn eval_src(src: &str) -> R<Value> {
        eval_module(&parsed(src))
    }
    #[test]
    fn record_executes_four_types_and_preserves_global_and_local_capture() {
        let source = "let x=1\nfn old()=>x\nlet {x:int, f:float, s:string, b:bool}={x:2,f:1.5,s:\"ok\",b:true}\nassert(old()==2)\nfn localCase(){let x=1\nfn oldLocal()=>x\nlet {x:int}={x:2}\nassert(oldLocal()==1)\nx}\nassert(localCase()==2)\nassert(f==1.5 && s==\"ok\" && b)\nx";
        assert_eq!(run(source).result.unwrap().to_string(), "2");
    }
    #[test]
    fn record_missing_and_wrong_field_have_name_span_and_source_has_let_span() {
        for (source, class, span, message) in [
            ("let {x:int,y:bool}={x:1}", "FieldError", Span::new(1,12), "y"),
            ("let {x:int,y:bool}={x:1,y:2}", "TypeError", Span::new(1,12), "bool"),
            ("let {x:int}=1", "TypeError", Span::new(1,1), "struct"),
            ("struct X{}\nlet {x:int}=X", "TypeError", Span::new(2,1), "struct definition"),
        ] {
            let r=run(source); let e=r.result.unwrap_err();
            assert_eq!(e.class_name(),class,"{source}: {e}");
            assert_eq!(e.span(),Some(span),"{source}: {e}");
            assert!(e.message().contains(message),"{source}: {e}");
        }
    }
    #[test]
    fn hand_built_invalid_pattern_does_not_evaluate_rhs() {
        on_eval_stack(|| {
            for bindings in [vec![], vec![binding("x",RecordType::Int,2,6),
                binding("x",RecordType::Bool,2,12)]] {
                let mut p=parsed("var n=0\nlet {x:int}={x:1}");
                let StmtKind::RecordDecl{bindings: slot,..}=&mut p.stmts[1].node else {panic!()};
                *slot=bindings;
                let mut i=Interp::new();
                let scope=Scope{env:Rc::clone(&i.globals),captured:Rc::new(Vec::new()),self_val:None};
                assert!(i.exec_stmt(&p.stmts[0],&scope).is_ok());
                assert!(i.exec_stmt(&p.stmts[1],&scope).is_err());
                assert!(i.lookup(&scope,"x").is_none());
            }
        });
    }
    #[test]
    fn record_attempt_does_not_publish_partial_targets_and_rhs_runs_once() {
        let src="var n=0\nfn bump(){n+=1\nn}\nlet x=9\nlet r=attempt(()=>{let {x:int,y:bool}={x:bump(),y:1}})\nassert(!r.ok)\nassert(n==1 && x==9)\nlet {x:int,y:bool}={x:2,y:true}\nassert(x==2 && y)\n1";
        assert_eq!(run(src).result.unwrap().to_string(),"1");
    }
    #[test]
    fn record_precommit_cancel_and_deadline_leave_old_binding_untouched() {
        on_eval_stack(|| {
            for deadline in [false,true] {
                let token=Arc::new(AtomicBool::new(false));
                let mut i=Interp::new();
                i.limits.cancel=Some(token.clone());
                let p=parsed("let {x:int}={x:2}");
                let scope=Scope{env:Rc::clone(&i.globals),captured:Rc::new(Vec::new()),self_val:None};
                scope.env.borrow_mut().define_named("x",Value::Int(1),false);
                // This is a control for the non-publishing path; integration tests
                // exercise cancellation after the RHS independently.
                if deadline { i.limits.deadline=Some(std::time::Instant::now()); }
                else { token.store(true,AtomicOrdering::Release); }
                let Err(e)=i.exec_stmt(&p.stmts[0],&scope) else {panic!("expected limit")};
                assert_eq!(e.class_name(),"ExecutionLimitError");
                assert_eq!(i.lookup(&scope,"x").unwrap().to_string(),"1");
            }
        });
    }
    #[test]
    fn record_precommit_stop_after_rhs_and_field_validation_never_publishes() {
        use crate::csv::tests::WitnessGuard;
        use std::time::{Duration, Instant};
        on_eval_stack(|| {
            // Only binding.name.clone() in the successful field-validation path
            // requests this exact 257-byte allocation. Parsing, row creation,
            // declaration and old-cell capture finish before arming the witness.
            let name="p".repeat(257);
            let program=parsed(&format!(
                "var side=0\nfn make(){{side+=1\nrow}}\nlet {{{name}:int}}=make()"));
            for deadline_case in [false,true] {
                let mut interp=Interp::new();
                let root=Scope{env:interp.globals.clone(),captured:Rc::new(vec![]),self_val:None};
                assert!(interp.exec_stmts(&program.stmts[..2],&root).is_ok());
                root.env.borrow_mut().define_named("row",
                    Value::object(vec![(name.clone(),Value::Int(42))]),false);
                let scope=root.child();
                let old_slot=scope.env.borrow_mut().define_named(&name,Value::Int(9),false);
                let old_cell=scope.env.borrow_mut().capture_local(0).unwrap();
                let old_slots=scope.env.borrow().slot_count();
                let token=Arc::new(AtomicBool::new(false));
                let deadline=Instant::now()+Duration::from_secs(1);
                interp.limits.cancel=Some(token.clone());
                interp.limits.deadline=deadline_case.then_some(deadline);

                // Negative control: real RHS evaluation on the same interpreter,
                // under the same 257-byte witness, cannot trip it. Reset the
                // RHS side effect before exercising the whole statement.
                let StmtKind::RecordDecl{init,..}=&program.stmts[2].node else {panic!()};
                let rhs_guard=WitnessGuard::record_cancel_on_allocation(name.len(),token.clone());
                let rhs=interp.eval_expr(init,&scope);
                assert!(matches!(rhs,Ok(Flow::Value(Value::Struct(_)))));
                assert_eq!(rhs_guard.copies(),0,"RHS must not trigger witness");
                assert!(!token.load(AtomicOrdering::Acquire));
                drop(rhs_guard);
                assert_eq!(interp.lookup(&root,"side").unwrap().as_int(),Some(1));
                assert!(root.env.borrow_mut().set_local(0,Value::Int(0)));

                assert!(!token.load(AtomicOrdering::Acquire));
                assert!(Instant::now()<deadline,"deadline must be future at statement entry");
                let guard=if deadline_case {
                    WitnessGuard::record_deadline_on_allocation(name.len(),deadline)
                } else {
                    WitnessGuard::record_cancel_on_allocation(name.len(),token.clone())
                };
                let result=interp.exec_stmt(&program.stmts[2],&scope);
                let hits=guard.copies();
                drop(guard);
                let Err(error)=result else {panic!("without precommit poll the new slot is published")};
                assert_eq!(hits,1,"only the validated binding clone should trigger");
                assert_eq!(error.class_name(),"ExecutionLimitError");
                assert_eq!(error.span(),Some(program.stmts[2].span));
                assert!(matches!(*error,LzError::ExecutionLimit{
                    reason:crate::error::ExecutionLimitReason::Deadline,..}) == deadline_case,
                    "{error}");
                assert!(matches!(*error,LzError::ExecutionLimit{
                    reason:crate::error::ExecutionLimitReason::Cancelled,..}) != deadline_case,
                    "{error}");
                assert_eq!(interp.lookup(&root,"side").unwrap().as_int(),Some(1),
                    "the RHS side effect is not rolled back");
                assert_eq!(scope.env.borrow().slot_count(),old_slots);
                assert_eq!(scope.env.borrow().local_index(&name),Some(0));
                assert_eq!(scope.env.borrow().get_local(0).unwrap().as_int(),Some(9));
                assert_eq!(old_cell.borrow().as_int(),Some(9));
                assert_eq!(old_slot,scope.env.borrow().first_slot());
            }
        });
    }
    #[test]
    fn record_allocation_witness_ignores_foreign_thread_and_disarms() {
        use crate::csv::tests::WitnessGuard;
        let token=Arc::new(AtomicBool::new(false));
        let guard=WitnessGuard::record_cancel_on_allocation(257,token.clone());
        std::thread::spawn(|| unsafe {
            let layout=std::alloc::Layout::from_size_align(257,1).unwrap();
            let p=std::hint::black_box(std::alloc::alloc(layout));
            assert!(!p.is_null());
            std::ptr::write_volatile(p,7);
            assert_eq!(std::ptr::read_volatile(p),7);
            std::alloc::dealloc(p,layout);
        }).join().unwrap();
        assert_eq!(guard.copies(),0);
        assert!(!token.load(AtomicOrdering::Acquire));
        drop(guard);
        unsafe {
            let layout=std::alloc::Layout::from_size_align(257,1).unwrap();
            let p=std::hint::black_box(std::alloc::alloc(layout));
            assert!(!p.is_null());
            std::ptr::write_volatile(p,9);
            assert_eq!(std::ptr::read_volatile(p),9);
            std::alloc::dealloc(p,layout);
        }
        assert!(!token.load(AtomicOrdering::Acquire));
    }
    #[test]
    fn record_method_field_is_visible_and_new_closure_sees_new_local_slot() {
        let source="fn local(){let x=1\nfn old()=>x\nlet {x:int}={x:2}\nfn fresh()=>x\nassert(old()==1 && fresh()==2)\nold()+fresh()}\nassert(local()==3)\nstruct Box {fn read()=>1}\nlet {read:int}=Box{}\n";
        let result=run(source);
        let err=result.result.unwrap_err();
        assert_eq!(err.class_name(),"TypeError");
        assert!(err.message().contains("function"),"{err}");
    }
    #[test]
    fn record_while_iterations_escape_without_leaking_binding() {
        let src="var i=0\nvar fs=[]\nwhile i<3 {let {x:int}={x:i}\nfs=push(()=>x,fs)\ni+=1}\nassert(map((f)=>f(),fs)==[0,1,2])\nlet r=attempt(()=>x)\nassert(!r.ok)";
        let result=run(src);assert!(result.result.is_ok(),"{:?}",result.result);
    }
    #[test]
    fn record_repl_rebinding_and_error_recovery() {
        on_eval_stack(||{
            let mut repl=ReplSession::new(ReplConfig::default()).unwrap();
            for src in ["let x=1","fn old()=>x","let {x:int}={x:2}"] {
                assert!(repl.eval_cell(src).unwrap().unwrap().result.is_ok(),"{src}");
            }
            assert_eq!(repl.eval_cell("old()").unwrap().unwrap().result.unwrap().to_string(),"2");
            assert_eq!(repl.eval_cell("let {x:int,y:bool}={x:3,y:4}")
                .unwrap().unwrap().result.unwrap_err().class_name(),"TypeError");
            assert_eq!(repl.eval_cell("x").unwrap().unwrap().result.unwrap().to_string(),"2");
        });
    }
    #[test]
    fn record_graph_all_names_export_and_invalid_patterns_preflight() {
        on_eval_stack(||{
            let mut g=super::t16_c_tests::graph(&[
                "import lib from \"./lib.lfz\"\nassert(lib.x==2 && lib.y==true)",
                "let {x:int,y:bool}={x:2,y:true}\nexport x,y"]);
            let out=eval_graph_traced_on_thread_with_args(&g,&[]).unwrap();
            assert!(out.result.is_ok(),"{:?}",out.result);
            for invalid in 0..2 {
                let StmtKind::RecordDecl{bindings,..}=&mut g.units[1].program.stmts[0].node else {panic!()};
                if invalid==0 { bindings.clear(); }
                else { *bindings=vec![binding("x",RecordType::Int,1,6),binding("x",RecordType::Bool,1,12)]; }
                assert!(matches!(eval_graph_traced_on_thread_with_args(&g,&[]),
                    Err(GraphExecutionError::InvalidGraph{..})));
            }
        });
    }
    #[test]
    fn record_exact_type_and_ordered_dump_visible_chain() {
        let result=run("let {z:int,a:string}={z:1,a:\"s\"}\nassert(z==1 && a==\"s\")");
        assert!(result.result.is_ok(),"{:?}",result.result);
        let err=run("let {v:float}={v:1}").result.unwrap_err();
        assert_eq!(err.class_name(),"TypeError");
        assert!(err.message().contains("float"));
        on_eval_stack(||{
            let p=parsed("let x=0\nlet {z:int,a:string}={z:1,a:\"s\"}");
            let mut i=Interp::new();
            let scope=Scope{env:i.globals.clone(),captured:Rc::new(vec![]),self_val:None};
            assert!(i.exec_stmts(&p.stmts,&scope).is_ok());
            assert_eq!(render_dump(&i.visible_entries(&scope)),
                "x ： 0\nz ： 1\na ： s\n");
        });
    }
    #[test]
    fn hand_built_invalid_bindings_precede_effectful_rhs() {
        on_eval_stack(|| {
            for duplicate in [false,true] {
                let mut p=parsed("var n=0\nfn bump(){n+=1\n{x:1}}\nlet {x:int}=bump()");
                let StmtKind::RecordDecl{bindings,..}=&mut p.stmts[2].node else {panic!()};
                if duplicate {bindings.push(binding("x",RecordType::Bool,4,12));}
                else {bindings.clear();}
                let mut i=Interp::new();
                let scope=Scope{env:i.globals.clone(),captured:Rc::new(vec![]),self_val:None};
                assert!(i.exec_stmts(&p.stmts[..2],&scope).is_ok());
                let err=match i.exec_stmt(&p.stmts[2],&scope){Err(e)=>e,Ok(_)=>panic!("must reject")};
                assert_eq!(err.class_name(),"SyntaxError");
                if duplicate {assert_eq!(err.span(),Some(Span::new(4,12)));}
                assert_eq!(i.lookup(&scope,"n").unwrap().to_string(),"0");
            }
        });
    }
    #[test]
    fn graph_defense_rejects_record_second_name_import_collision() {
        on_eval_stack(||{
            let mut g=super::t16_c_tests::graph(&[
                "import lib from \"./lib.lfz\"\nlet {x:int,y:int}={x:1,y:2}\n1",
                "let n=1"]);
            let StmtKind::RecordDecl{bindings,..}=&mut g.units[0].program.stmts[1].node else {panic!()};
            bindings[1].name="lib".into();
            assert!(matches!(eval_graph_traced_on_thread_with_args(&g,&[]),
                Err(GraphExecutionError::InvalidGraph{..})));
        });
    }
    #[test]
    fn record_module_global_rebinding_and_inherited_local_capture() {
        on_eval_stack(|| {
            let g=super::t16_c_tests::graph(&[
                "import lib from \"./lib.lfz\"\nassert(lib.old()==2)",
                "let x=1\nfn old()=>x\nlet {x:int}={x:2}\nexport old"]);
            let result=eval_graph_traced_on_thread_with_args(&g,&[]).unwrap();
            assert!(result.result.is_ok(),"{:?}",result.result);
        });
        let result=run("fn outer(){let x=1\nfn mid(){fn inner()=>x\ninner}\nlet old=mid()\nlet {x:int}={x:2}\nassert(old()==1)\nold}\nlet f=outer()\nassert(f()==1)");
        assert!(result.result.is_ok(),"{:?}",result.result);
    }
    #[test]
    fn attempt_only_recovers_csvsum_not_capacity_or_execution_limits() {
        let span=Span::new(1,1);
        assert!(Interp::attempt_recoverable(&overflow(span,OverflowMsg::CsvSum{
            offset:0,line:1,column:1,record:1,field:1})));
        assert!(!Interp::attempt_recoverable(&crate::error::execution_limit(
            crate::error::ExecutionLimitReason::StepBudget,span)));
    }

    // =====================================================================
    // V2 runtime：enum / switch / 命名实参 / 调试范围
    // =====================================================================

    fn eval_err(src: &str) -> Box<LzError> {
        eval_src(src).expect_err("应报错")
    }

    fn parse_err(src: &str) -> Box<LzError> {
        crate::parser::parse(&crate::lexer::lex(src, 0).unwrap()).expect_err("应报语法错")
    }

    #[test]
    fn v2_enum_value_operations_and_errors() {
        assert_eq!(eval_src("enum E { A = \"a\", B }\nE.A").unwrap().to_string(), "a");
        assert_eq!(eval_src("enum E { A = \"a\", B }\nE[\"A\"]").unwrap().to_string(), "a");
        assert_eq!(eval_src("enum E { A = \"a\", B }\nlen(E)").unwrap().to_string(), "2");
        assert_eq!(eval_src("enum E { A = \"a\", B }\nhas(\"B\", E)").unwrap().to_string(), "true");
        assert_eq!(eval_src("enum E { A = \"a\", B }\nE").unwrap().to_string(), "<enum E>");
        assert_eq!(eval_src("enum E { A = \"a\", B }\nE == E").unwrap().to_string(), "true");
        assert_eq!(eval_src("enum E { A = \"a\", B }\nE == \"a\"").unwrap().to_string(), "false");
        assert_eq!(eval_src("enum E { A = \"a\", B }\njsonStringify(E.A)").unwrap().to_string(), "\"a\"");
        assert_eq!(eval_src("enum E { A = \"a\", B }\nfor x in E { x }").unwrap_err().class_name(), "TypeError");
        assert_eq!(eval_src("enum E { A = \"a\", B }\njsonStringify(E)").unwrap_err().class_name(), "ValueError");
        assert_eq!(eval_src("enum E { A = \"a\", B }\nkeys(E)").unwrap_err().class_name(), "TypeError");
        assert_eq!(eval_src("enum E { A = \"a\", B }\nE[0]").unwrap_err().class_name(), "TypeError");
        assert!(eval_err("enum E { A = \"a\", B }\nE[0]").message().contains("与 string"));
        assert_eq!(eval_src("enum E { A = \"a\", B }\nE.A = \"x\"").unwrap_err().message(), "枚举 'E' 的成员不可修改");
        assert_eq!(eval_src("enum E { A = \"a\", B }\nE = 1").unwrap_err().message(), "不能重新赋值枚举 'E'");
        assert_eq!(eval_src("enum E { A = \"a\", B }\nE.Nope").unwrap_err().message(), "枚举 'E' 没有成员 'Nope'");
    }

    #[test]
    fn v2_switch_order_control_scope_and_errors() {
        let base = "enum S { A = \"a\", B = \"b\" }\nfn f(x) {\nswitch x {\ncase S.A { 1 }\ncase S.B { 2 }\ndefault { 0 }\n}\n}\n";
        assert_eq!(eval_src(&format!("{base}f(\"a\")")).unwrap().to_string(), "1");
        assert_eq!(eval_src(&format!("{base}f(\"b\")")).unwrap().to_string(), "2");
        assert_eq!(eval_src(&format!("{base}f(\"z\")")).unwrap().to_string(), "0");
        assert_eq!(eval_src("switch \"z\" { case \"a\" { 1 } }").unwrap_err().class_name(), "ValueError");
        assert_eq!(eval_src("switch [1] { case 1 { 1 } }").unwrap_err().class_name(), "TypeError");
        assert_eq!(eval_src("switch \"a\" { }").unwrap_err().class_name(), "ValueError");
        assert_eq!(eval_src("switch \"a\" { case Nope.X { 1 } }").unwrap_err().class_name(), "NameError");
        assert_eq!(eval_src("let X = 1\nswitch \"a\" { case X.Y { 1 } }").unwrap_err().class_name(), "TypeError");
        let dup = eval_src("switch \"a\" {\ncase \"a\" { 1 }\ncase \"a\" { 2 }\n}").unwrap_err();
        assert_eq!(dup.class_name(), "ValueError");
        assert!(dup.message().contains("case 值重复"));
        assert_eq!(dup.span().map(|s| s.line), Some(3));
        assert_eq!(
            eval_src("switch 1 {\ncase 1 { 10 }\ncase true { 20 }\ndefault { 0 }\n}")
                .unwrap().to_string(),
            "10"
        );
        // 全部标签先求值：首匹配后仍有未定义枚举基名标签，必须报 NameError。
        assert_eq!(
            eval_src("enum S { A = \"a\" }\nswitch \"a\" {\ncase S.A { 1 }\ncase Nope.X { 2 }\n}")
                .unwrap_err().class_name(),
            "NameError"
        );
        assert_eq!(
            eval_src("fn f(x) {\nswitch x {\ncase 1 { let y = 2\n y * 10 }\ndefault { 0 }\n}\n}\nf(1)")
                .unwrap().to_string(),
            "20"
        );
        assert_eq!(
            eval_src("var s = 0\nfor i in range(3) {\nswitch i {\ncase 1 { continue }\ndefault { s += 1 }\n}\n}\ns")
                .unwrap().to_string(),
            "2"
        );
    }

    #[test]
    fn v2_named_args_and_pipe_binding() {
        assert_eq!(eval_src("fn f(a, b) { a * 10 + b }\nf(b: 2, a: 1)").unwrap().to_string(), "12");
        assert_eq!(eval_src("((a, b) => a * 10 + b)(b: 2, a: 1)").unwrap().to_string(), "12");
        assert_eq!(eval_src("struct P { a: 1, fn add(x) { self.a + x } }\nP{}.add(x: 2)").unwrap().to_string(), "3");
        let missing = eval_src("fn f(a, b) { a + b }\nf(a: 1)").unwrap_err();
        assert_eq!(missing.class_name(), "TypeError");
        assert!(missing.message().contains("缺少：b"));
        assert_eq!(eval_src("fn f(a, b) { a + b }\nf(c: 1)").unwrap_err().class_name(), "TypeError");
        assert_eq!(eval_src("fn f(a, b) { a + b }\nf(1, a: 2)").unwrap_err().class_name(), "TypeError");
        assert_eq!(eval_src("len(x: 1)").unwrap_err().message(), "内置函数 len 不支持命名参数");
        assert_eq!(eval_src("fn f(a, b) { a * 10 + b }\n1 |> f(a: 2)").unwrap().to_string(), "21");
        assert_eq!(eval_src("fn f(a, b) { a * 10 + b }\n1 |> f(1)").unwrap().to_string(), "11");
        assert_eq!(eval_src("fn g(a) { a }\n1 |> g()").unwrap().to_string(), "1");
        assert_eq!(eval_src("fn h() { 0 }\n1 |> h()").unwrap_err().class_name(), "TypeError");
        assert_eq!(
            eval_src("fn f(a, b) { a * 10 + b }\n1 |> f(b: 2)").unwrap_err().message(),
            "管道注入的参数 'b' 已被显式指定"
        );
        assert_eq!(
            eval_src("fn f(a, b) { a * 10 + b }\n1 |> f(_, a: 2)").unwrap_err().class_name(),
            "TypeError"
        );
        assert_eq!(eval_src("fn f(a) { a }\n\"${f(a: 1)}\"").unwrap().to_string(), "1");
        assert_eq!(parse_err("struct P { a: 1, fn m() { self.a } }\nP{}.m(self: 1)").class_name(), "SyntaxError");
    }

    #[test]
    fn v2_render_debug_order_dedup_and_repl_file() {
        let mut journal = Journal::new(debug_file("<repl:3>"));
        assert_eq!(journal.file.as_ref(), "<repl>");
        let top = Arc::from("top");
        journal.write("x", &Value::Int(1), &top);
        journal.write("y", &Value::string("hi"), &top);
        journal.write("x", &Value::Int(2), &top);
        assert_eq!(
            render_debug(&journal.entries()),
            "<repl>.(top).x: 2\n<repl>.(top).y: hi\n"
        );
        assert_eq!(debug_file("/a/b/report.lfz").as_ref(), "report.lfz");
    }

    #[test]
    fn v2_debug_capability_scan_covers_nested_scopes() {
        assert!(!program_has_debug_scope(&parsed("var x = 1\nfn f() { x + 1 }\nf()")));
        assert!(program_has_debug_scope(&parsed("fn f() {\n;\n1\n;\n}\nf()")));
        assert!(program_has_debug_scope(&parsed("let f = () => {\n;\n1\n;\n}\nf()")));
        assert!(program_has_debug_scope(&parsed("switch 1 {\ncase 1 {\n;\n1\n;\n}\ndefault { 0 }\n}")));
        assert!(program_has_debug_scope(&parsed("struct S { x: if true {\n;\n1\n;\n} }")));
    }

    #[test]
    fn v2_attempt_captures_enum_missing_member_as_field_error() {
        let result = eval_src(
            "enum Status { A = \"a\" }\nlet r = attempt(() => Status[\"Missing\"])\nr",
        )
        .expect("enum missing member must be captured by attempt");
        let object = result.as_struct().expect("attempt result is struct").borrow();
        assert_eq!(object.get("ok").and_then(Value::as_bool), Some(false));
        assert!(matches!(object.get("value"), Some(Value::Nil)));
        let error = object
            .get("error")
            .and_then(Value::as_struct)
            .expect("error payload")
            .borrow();
        assert_eq!(error.get("class").and_then(Value::as_str), Some("FieldError"));
        assert_eq!(error.get("message").and_then(Value::as_str), Some("枚举 'Status' 没有成员 'Missing'"));
    }

    #[test]
    fn v2_attempt_classification_for_enum_and_import_rebinds() {
        for body in ["E = 1", "E.A = \"x\""] {
            let source = format!("enum E {{ A = \"a\" }}\nlet r = attempt(() => {{ {body} }})\nr");
            let result = eval_src(&source).expect("TypeError from enum rebind is recoverable");
            let object = result.as_struct().expect("attempt result").borrow();
            assert_eq!(object.get("ok").and_then(Value::as_bool), Some(false));
            let error = object.get("error").and_then(Value::as_struct).expect("error").borrow();
            assert_eq!(error.get("class").and_then(Value::as_str), Some("TypeError"));
        }
        let span = Span::START;
        assert!(Interp::attempt_recoverable(&type_error(
            TypeMsg::ImportRebind { name: "m".into() }, span
        )));
        // 负控：全局终止/容量/递归仍不可吞。
        assert!(!Interp::attempt_recoverable(&crate::error::execution_limit(
            crate::error::ExecutionLimitReason::StepBudget, span
        )));
        assert!(!Interp::attempt_recoverable(&overflow(span, OverflowMsg::Capacity)));
        assert!(!Interp::attempt_recoverable(&recursion(10001, RECURSION_LIMIT, span)));
    }

    #[test]
    fn v2_named_arg_edge_counts_and_shadowing() {
        let too_many = eval_src("fn f(a) { a }\nf(1, 2, a: 3)").unwrap_err();
        assert_eq!(too_many.class_name(), "TypeError");
        assert!(too_many.message().contains("得到 2"));
        assert_eq!(eval_src("fn len(x) { x * 2 }\nlen(x: 3)").unwrap().to_string(), "6");
        let pipe_missing = eval_src("fn f(a, b, c) { a + b + c }\n1 |> f(a: 2)").unwrap_err();
        assert_eq!(pipe_missing.class_name(), "TypeError");
        assert!(pipe_missing.message().contains("得到 2"));
        assert_eq!(
            eval_src("let x = 1\n1 |> x(a: 1)").unwrap_err().class_name(),
            "TypeError"
        );
    }

    #[test]
    fn v2_named_args_evaluate_positional_then_pipe_then_named() {
        assert_eq!(
            eval_src("var log = []\nfn tag(t) { log = push(t, log)\n t }\nfn f(a, c) { 0 }\nf(tag(\"p\"), c: tag(\"n\"))\nlog")
                .unwrap().to_string(),
            "[\"p\", \"n\"]"
        );
        assert_eq!(
            eval_src("var log = []\nfn tag(t) { log = push(t, log)\n t }\nfn f(c, b) { 0 }\ntag(\"p\") |> f(c: tag(\"n\"))\nlog")
                .unwrap().to_string(),
            "[\"p\", \"n\"]"
        );
    }

    #[test]
    fn v2_switch_scrutinee_once_and_pipe_rhs_error() {
        assert_eq!(
            eval_src("var n = 0\nfn next() { n += 1\n n }\nswitch next() {\ncase 1 { 10 }\ndefault { 0 }\n}\nn")
                .unwrap().to_string(),
            "1"
        );
        let err = eval_src("let x = 1\n1 |> x(a: 1)").unwrap_err();
        assert_eq!(err.class_name(), "TypeError");
        assert_eq!(err.message(), "管道右侧必须是函数，得到 int");
    }

    #[test]
    fn v2_graph_defense_recurses_debug_scope_and_enum_export() {
        on_eval_stack(|| {
            let g = super::t16_c_tests::graph(&[";\nlet x = 1\n;\nexport x"]);
            let out = eval_graph_traced_on_thread_with_args(&g, &[]).unwrap();
            assert!(out.result.is_ok());
            let g = super::t16_c_tests::graph(&["enum E { A = \"a\" }\nexport E"]);
            let out = eval_graph_traced_on_thread_with_args(&g, &[]).unwrap();
            assert!(out.result.is_ok());
            let g = super::t16_c_tests::graph(&["enum E { A = \"a\" }\nE.A"]);
            let out = eval_graph_traced_on_thread_with_args(&g, &[]).unwrap();
            assert_eq!(out.result.unwrap().to_string(), "a");
            let g = super::t16_c_tests::graph(&[
                "import lib from \"./lib.lfz\"\n;\nlet lib = 1\n;\n1",
                "let n = 1",
            ]);
            assert!(matches!(
                eval_graph_traced_on_thread_with_args(&g, &[]),
                Err(GraphExecutionError::InvalidGraph { .. })
            ));
        });
    }

    #[test]
    fn v2_debug_scope_does_not_consume_extra_step() {
        let program = parsed(";\n;");
        let limits = EvalLimits { max_steps: Some(0), ..EvalLimits::default() };
        let out = eval_module_traced_on_thread_with_args_and_limits(&program, &[], limits);
        assert!(out.result.is_ok(), "{:?}", out.result);
    }

    #[test]
    fn v2_debug_scope_value_a1_and_barrier_stack() {
        assert_eq!(eval_src(";\n1\n;").unwrap().to_string(), "1");
        assert_eq!(
            eval_src("var seen = 0\nwhile seen < 1 {\n;\nlet t = 1\n;\nseen += 1\n}\nt")
                .unwrap_err().class_name(),
            "NameError"
        );
        let mut interp = Interp::new();
        let journal = Rc::new(RefCell::new(Journal::new(Rc::from("x.lfz"))));
        interp.debug.push(DebugEntry::Region(Rc::clone(&journal)));
        interp.debug.push(DebugEntry::Barrier);
        interp.debug_write("x", &Value::Int(1), &Arc::from("top"));
        assert!(journal.borrow().order.is_empty());
        interp.debug.pop();
        interp.debug_write("x", &Value::Int(1), &Arc::from("top"));
        assert_eq!(journal.borrow().order.len(), 1);
    }
}
