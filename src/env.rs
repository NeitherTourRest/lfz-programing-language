//! 作用域 / cell 捕获（A2）+ V2 调试标签 / 绑定种类；旧 `ScopeDebug` 可见链表仅保留为测试辅助。
//!
//! 依据（只读消费）：
//! - `docs/spec/semantics.md` §3.6（`; … ;` 调试范围：写入日志、静态范围、Region/Barrier）、
//!   §4.5.2（A1 引用语义）、§4.5.3（A2 闭包**按 cell 引用**捕获）。
//! - `docs/spec/interface-contract.md` §10.5 / §31（作用域标签、`BindingKind`、写入日志）。
//!
//! 本模块分两块，职责分离、互不干扰：
//!
//! 1. **运行时** [`Env`]：作用域链 + 变量槽位 + A2 cell 升级 + 只读 `label` / `BindingKind`。
//!    热路径（`get` / `set` / `capture`）**只**在槽位上操作，**不**触碰写入日志。
//! 2. **旧调试可见链** [`ScopeDebugTable`] / [`ScopeDebug`] / [`ScopeChain`] / [`NameInterner`]：
//!    编译期一次性构造、构造后只读；V2 已由 `; … ;` 的 Region/Barrier 写入日志取代，
//!    这些类型仅供遗留单测与 `Closure.def_scope` 占位，**不**作为调试打印来源。

use crate::value::Value;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

// ===========================================================================
// 运行时：作用域链 + 槽位 + A2 cell
// ===========================================================================

/// A2 **共享可变单元**：被闭包捕获的局部变量升级为它；闭包与定义作用域共享同一 `Rc`。
///
/// 外部后续修改对闭包可见，闭包内修改对外部亦可见（§4.5.3）。
pub type Cell = Rc<RefCell<Value>>;

/// 绑定的声明种类（v2.0.1，`V2-contract.md` §4.1 / interface §10.5）。
///
/// `Self` 保留在枚举中以满足契约九种；`self` 是方法帧隐式绑定，**不占 Env 槽**。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BindingKind {
    Let,
    Var,
    Param,
    For,
    Fn,
    Struct,
    Enum,
    Import,
    /// `self`（方法帧隐式绑定；**不占 Env 槽**；Rust 关键字不能作变体名）。
    SelfBinding,
}

impl BindingKind {
    /// 该 kind 是否可重绑定（Let/Enum/Import 不可变；其余可变）。
    #[must_use]
    pub fn is_mutable(self) -> bool {
        !matches!(self, Self::Let | Self::Enum | Self::Import | Self::SelfBinding)
    }

    /// 写日志是否记录该 kind 的**显式写入**（只记 Let/Var/Param/For）。
    #[must_use]
    pub fn is_logged(self) -> bool {
        matches!(self, Self::Let | Self::Var | Self::Param | Self::For)
    }
}

/// 静态 `top` 标签（`Arc<str>` 可 `static`，且 clone 为原子计数）。
fn top_label() -> Arc<str> {
    static TOP: OnceLock<Arc<str>> = OnceLock::new();
    Arc::clone(TOP.get_or_init(|| Arc::from("top")))
}

/// 变量槽位。
///
/// - 未被捕获的局部直接存 [`Value`]（热路径零额外分配）；
/// - 一旦被闭包捕获，**原地升级**为 [`Cell`]（A2），此后读写都经该共享单元。
#[derive(Clone, Debug)]
enum Slot {
    Direct(Value),
    Shared(Cell),
}

/// 运行时词法作用域：作用域链 + 变量槽位 + `名字 → 槽位` 表（P3.7 运行时查名）。
///
/// 槽位下标为**绝对下标** = `first_slot + 本作用域内偏移`，与旧 [`ScopeDebug::first_slot`]
/// 同一编号空间（测试辅助）。V2 调试日志按 `Env.label` + `BindingKind` 记录写入，
/// 不再由 `; … ;` 读取可见槽位。读写沿作用域链**内→外**查找（内层遮蔽外层）。
///
/// `names` 为 P3.7 求值器新增的 **per-scope 名字表**（`(名字, 绝对槽位, 是否可变)`，
/// 按声明序）。它支撑 **运行时查名**：求值器沿链查找名字 → 得本作用域槽位下标 →
/// 经 [`Env::get_local`] / [`Env::set_local`] / [`Env::capture_local`] **直读本作用域槽位**，
/// 不再依赖「按绝对槽位沿链走」的旧路径（避免不同作用域 `first_slot` 区间重叠时的歧义）。
/// 未使用 `define_named` 的作用域（既有测试）`names` 为空，行为与旧版一致。
#[derive(Debug)]
pub struct Env {
    /// 作用域标签（v2.0.0）：`top` / `fn <名>` / `fn <anonymous>` / `block L:C`。
    /// `None` 仅用于整程序无 `;` 的 no-debug 快速路径，此时日志永不读取标签。
    label: Option<Arc<str>>,
    first_slot: u32,
    slots: Vec<Slot>,
    /// `(名字, 绝对槽位, 绑定种类)`，按声明序。
    names: Vec<(String, u32, BindingKind)>,
    parent: Option<Rc<RefCell<Env>>>,
}

impl Env {
    /// 新建**顶层**作用域（无父）。
    #[must_use]
    pub fn root() -> Rc<RefCell<Env>> {
        Rc::new(RefCell::new(Env {
            label: Some(top_label()),
            first_slot: 0,
            slots: Vec::new(),
            names: Vec::new(),
            parent: None,
        }))
    }

    /// 新建子作用域，`first_slot` 显式给定（块 / 循环体 / 函数调用帧）。
    #[must_use]
    pub fn child(parent: &Rc<RefCell<Env>>, first_slot: u32) -> Rc<RefCell<Env>> {
        Self::child_labeled(parent, first_slot, top_label())
    }

    /// 新建带标签的子作用域（标签由 parser/Closure 预计算，运行期只 clone）。
    #[must_use]
    pub fn child_labeled(
        parent: &Rc<RefCell<Env>>,
        first_slot: u32,
        label: Arc<str>,
    ) -> Rc<RefCell<Env>> {
        Rc::new(RefCell::new(Env {
            label: Some(label),
            first_slot,
            slots: Vec::new(),
            names: Vec::new(),
            parent: Some(Rc::clone(parent)),
        }))
    }

    /// 新建**无标签**子作用域（整程序无 `;` 的 no-debug 快速路径；不 clone `Arc`）。
    #[must_use]
    pub fn child_unlabeled(parent: &Rc<RefCell<Env>>, first_slot: u32) -> Rc<RefCell<Env>> {
        Rc::new(RefCell::new(Env {
            label: None,
            first_slot,
            slots: Vec::new(),
            names: Vec::new(),
            parent: Some(Rc::clone(parent)),
        }))
    }

    /// 在 `parent` 之后新建子作用域（`first_slot` = 父作用域末槽 + 1）。
    ///
    /// 循环体可**复用**同一 `first_slot` 反复新建子作用域：每次迭代是**新绑定**、**各自新的 cell**
    /// （§4.5.3），已捕获的 cell 由闭包独立持有，互不影响。
    #[must_use]
    pub fn child_after(parent: &Rc<RefCell<Env>>) -> Rc<RefCell<Env>> {
        Self::child_after_labeled(parent, top_label())
    }

    /// 在 `parent` 之后新建**带标签**的子作用域（块 / 循环体 / 函数调用帧）。
    #[must_use]
    pub fn child_after_labeled(
        parent: &Rc<RefCell<Env>>,
        label: Arc<str>,
    ) -> Rc<RefCell<Env>> {
        let first_slot = {
            let p = parent.borrow();
            p.first_slot + p.slots.len() as u32
        };
        Self::child_labeled(parent, first_slot, label)
    }

    /// 在 `parent` 之后新建**无标签**子作用域（no-debug 快速路径）。
    #[must_use]
    pub fn child_after_unlabeled(parent: &Rc<RefCell<Env>>) -> Rc<RefCell<Env>> {
        let first_slot = {
            let p = parent.borrow();
            p.first_slot + p.slots.len() as u32
        };
        Self::child_unlabeled(parent, first_slot)
    }

    /// Start a fresh callback binding set while retaining compatible parameter names.
    // 每次回调重新建立 Direct 参数槽，旧捕获 cell 独立存活，参数名相同才保留名称存储。
    pub(crate) fn prepare_call(
        &mut self,
        parent: &Rc<RefCell<Env>>,
        params: &[String],
        label: impl Into<Option<Arc<str>>>,
    ) {
        self.slots.clear();
        self.label = label.into();
        self.first_slot = { let parent = parent.borrow(); parent.first_slot + parent.slots.len() as u32 };
        self.parent = Some(Rc::clone(parent));
        let same_names = self.names.len() == params.len()
            && self.names.iter().zip(params).all(|((name, _, _), param)| name == param);
        if !same_names {
            self.names.clear();
            self.names.extend(params.iter().enumerate().map(|(index, name)|
                (name.clone(), self.first_slot + index as u32, BindingKind::Param)));
        } else {
            for (index, (_, slot, kind)) in self.names.iter_mut().enumerate() {
                *slot = self.first_slot + index as u32;
                *kind = BindingKind::Param;
            }
        }
    }

    /// Discard every value and shared-cell reference before retaining a small empty frame.
    // 立即释放参数和局部值，仅缓存容量受限的空帧，避免跨回调保留大对象。
    pub(crate) fn release_call(&mut self, parameter_count: usize) -> bool {
        self.slots.clear();
        self.names.truncate(parameter_count);
        self.slots.capacity() <= 64 && self.names.capacity() <= 64
            && self.names.iter().map(|(name, _, _)| name.capacity()).sum::<usize>() <= 4096
    }

    /// 在**当前作用域**分配一个新槽位，返回其绝对下标。
    pub fn define(&mut self, value: Value) -> u32 {
        let slot = self.first_slot + self.slots.len() as u32;
        self.slots.push(Slot::Direct(value));
        slot
    }

    // =======================================================================
    // P3.7：per-scope 名字表（运行时查名）
    // =======================================================================

    /// 在**当前作用域**定义具名绑定（`let`/`var`/参数/`fn`/`struct` 名），返回绝对槽位。
    ///
    /// 同名可重复定义（同作用域内**后者遮蔽前者**，见 [`Env::local_index`]）。
    pub fn define_named(&mut self, name: &str, value: Value, mutable: bool) -> u32 {
        let kind = if mutable { BindingKind::Var } else { BindingKind::Let };
        self.define_named_kind(name, value, kind)
    }

    /// 在**当前作用域**定义具名绑定并记录 `BindingKind`（v2.0.1）。
    pub fn define_named_kind(&mut self, name: &str, value: Value, kind: BindingKind) -> u32 {
        let slot = self.define(value);
        self.names.push((name.to_string(), slot, kind));
        slot
    }

    /// Commit prevalidated, distinct bindings to this scope in declaration order.
    pub(crate) fn define_immutable_batch(&mut self, bindings: Vec<(String, Value)>) {
        for (name, value) in bindings {
            self.define_named_kind(&name, value, BindingKind::Let);
        }
    }

    /// 在当前作用域按名查找槽位**下标**（`0` 起，作用域内偏移）。
    ///
    /// **从后往前**搜索，使同作用域内后定义的绑定遮蔽先定义的（重定义语义）。
    #[must_use]
    pub fn local_index(&self, name: &str) -> Option<usize> {
        self.local_binding(name).map(|(index, _)| index)
    }

    /// Resolve the latest named binding and its mutability in one search.
    // 同一次反向查找同时得到槽位和可写性，匿名槽及重复声明仍按原槽号处理。
    pub(crate) fn local_binding(&self, name: &str) -> Option<(usize, bool)> {
        self.local_binding_kind(name)
            .map(|(index, kind)| (index, kind.is_mutable()))
    }

    /// Resolve the latest named binding and its kind in one search (v2.0.1).
    pub(crate) fn local_binding_kind(&self, name: &str) -> Option<(usize, BindingKind)> {
        self.names
            .iter()
            .rev()
            .find(|(binding, _, _)| binding == name)
            .map(|(_, slot, kind)| ((slot - self.first_slot) as usize, *kind))
    }

    /// 槽位 `idx` 的绑定是否可变（`var` = `true`）；不存在 → `None`。
    #[must_use]
    pub fn local_mutable(&self, idx: usize) -> Option<bool> {
        self.local_kind(idx).map(BindingKind::is_mutable)
    }

    /// 槽位 `idx` 的绑定种类；不存在 → `None`。
    #[must_use]
    pub fn local_kind(&self, idx: usize) -> Option<BindingKind> {
        self.names
            .iter()
            .find(|(_, slot, _)| (slot - self.first_slot) as usize == idx)
            .map(|(_, _, kind)| *kind)
    }

    /// 按**下标**读本作用域槽位（不做链式回落；调用方自行沿链查找）。
    #[must_use]
    pub fn get_local(&self, idx: usize) -> Option<Value> {
        self.slots.get(idx).map(|s| match s {
            Slot::Direct(v) => v.clone(),
            Slot::Shared(c) => c.borrow().clone(),
        })
    }

    /// 按**下标**写本作用域槽位（**原地**；`Shared` 则写共享 cell）。返回是否找到。
    pub fn set_local(&mut self, idx: usize, value: Value) -> bool {
        match self.slots.get_mut(idx) {
            Some(Slot::Direct(v)) => {
                *v = value;
                true
            }
            Some(Slot::Shared(c)) => {
                *c.borrow_mut() = value;
                true
            }
            None => false,
        }
    }

    /// 把**下标** `idx` 的槽位**原地升级**为共享 [`Cell`] 并返回（A2）；已共享则返回同一 cell。
    ///
    /// 与 [`Env::capture`] 的区别：本方法**只在本作用域内**操作（不做链式查找），
    /// 由求值器在「已知名字属于哪个作用域」时直接调用，避免绝对槽位跨作用域歧义。
    pub fn capture_local(&mut self, idx: usize) -> Option<Cell> {
        let value = match self.slots.get(idx)? {
            Slot::Shared(c) => return Some(Rc::clone(c)),
            Slot::Direct(v) => v.clone(),
        };
        let cell: Cell = Rc::new(RefCell::new(value));
        self.slots[idx] = Slot::Shared(Rc::clone(&cell));
        Some(cell)
    }

    /// 本作用域具名绑定的**声明序**（= slot 升序）快照：`(名字, 作用域内下标)`。
    ///
    /// 仅供旧可见链测试辅助按声明序遍历；V2 `; … ;` 日志使用“首次写入序”，
    /// 不读取本快照。与 [`Env::named_indices`]（**后定义者在前**，供闭包捕获）方向相反。
    #[must_use]
    pub fn bindings(&self) -> Vec<(String, usize)> {
        self.names
            .iter()
            .map(|(n, slot, _)| (n.clone(), (slot - self.first_slot) as usize))
            .collect()
    }

    /// 本作用域**具名绑定的下标**列表（**后定义者在前**），供闭包按「内层 / 后者优先」捕获。
    #[must_use]
    pub fn named_indices(&self) -> Vec<(String, usize)> {
        self.names
            .iter()
            .rev()
            .map(|(n, slot, _)| (n.clone(), (slot - self.first_slot) as usize))
            .collect()
    }

    /// 本作用域**具名绑定 + kind**（后定义者在前），供闭包捕获 kind/home_label。
    #[must_use]
    pub fn named_bindings(&self) -> Vec<(String, usize, BindingKind)> {
        self.names
            .iter()
            .rev()
            .map(|(n, slot, kind)| (n.clone(), (slot - self.first_slot) as usize, *kind))
            .collect()
    }

    /// 本作用域只读标签（v2.0.0）。
    #[must_use]
    pub fn label(&self) -> Arc<str> {
        self.label.clone().unwrap_or_else(top_label)
    }

    /// 读取槽位（沿链内→外；已升级为 cell 的槽位读其当前值）。
    #[must_use]
    pub fn get(&self, slot: u32) -> Option<Value> {
        if slot >= self.first_slot {
            let idx = (slot - self.first_slot) as usize;
            if let Some(s) = self.slots.get(idx) {
                return Some(match s {
                    Slot::Direct(v) => v.clone(),
                    Slot::Shared(c) => c.borrow().clone(),
                });
            }
        }
        self.parent.as_ref().and_then(|p| p.borrow().get(slot))
    }

    /// 写入槽位（**原地**；沿链内→外查找）。返回是否找到。
    pub fn set(&mut self, slot: u32, value: Value) -> bool {
        if slot >= self.first_slot {
            let idx = (slot - self.first_slot) as usize;
            if idx < self.slots.len() {
                match &mut self.slots[idx] {
                    Slot::Direct(v) => *v = value,
                    Slot::Shared(c) => *c.borrow_mut() = value,
                }
                return true;
            }
        }
        match &self.parent {
            Some(p) => p.borrow_mut().set(slot, value),
            None => false,
        }
    }

    /// 把槽位**原地升级**为共享 [`Cell`] 并返回（A2）；再次调用返回**同一** cell。
    ///
    /// 沿链内→外查找（闭包创建时捕获外层自由变量用）。未被捕获的局部在首次捕获时才装箱。
    pub fn capture(&mut self, slot: u32) -> Option<Cell> {
        if slot >= self.first_slot {
            let idx = (slot - self.first_slot) as usize;
            if idx < self.slots.len() {
                let value = match &self.slots[idx] {
                    Slot::Shared(c) => return Some(Rc::clone(c)),
                    Slot::Direct(v) => v.clone(),
                };
                let cell: Cell = Rc::new(RefCell::new(value));
                self.slots[idx] = Slot::Shared(Rc::clone(&cell));
                return Some(cell);
            }
        }
        self.parent.as_ref().and_then(|p| p.borrow_mut().capture(slot))
    }

    /// 本作用域首个槽位的绝对下标。
    #[must_use]
    pub fn first_slot(&self) -> u32 {
        self.first_slot
    }

    /// 本作用域槽位数。
    #[must_use]
    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    /// 父作用域（顶层为 `None`）。
    #[must_use]
    pub fn parent(&self) -> Option<Rc<RefCell<Env>>> {
        self.parent.clone()
    }
}

// ===========================================================================
// 旧调试：per-scope ScopeDebug 可见链（测试辅助；V2 打印使用写入日志）
// ===========================================================================

/// 名字在 interned 表中的下标（旧可见链表；仅供测试/报错辅助，不服务 V2 写入日志）。
pub type FuncNameId = u32;

/// 作用域在旧 [`ScopeDebugTable`] 中的下标（测试辅助；V2 `DebugScope` 不使用 ScopeId）。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScopeId(pub u32);

/// 单个作用域的调试信息（§10.5，**字段与语义照契约**）。
///
/// - `first_slot`：本作用域首个局部槽位的**绝对下标**（与 [`Env`] 槽位同编号空间）。
/// - `names`：`slot → 名字`（按**声明序**；名字 interned）。
/// - `parent`：词法可见链的上一层（最外层为 `None`）。**不是**动态调用链。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ScopeDebug {
    /// 本作用域首个局部槽位的绝对下标。
    pub first_slot: u32,
    /// `slot → 名字`（按声明序）。
    pub names: Vec<FuncNameId>,
    /// 词法可见链的上一层（最外层为 `None`）。
    pub parent: Option<ScopeId>,
}

impl ScopeDebug {
    /// 构造一个作用域调试条目。
    #[must_use]
    pub fn new(first_slot: u32, names: Vec<FuncNameId>, parent: Option<ScopeId>) -> Self {
        Self {
            first_slot,
            names,
            parent,
        }
    }

    /// 本作用域声明的名字数量（= 槽位数）。
    #[must_use]
    pub fn len(&self) -> usize {
        self.names.len()
    }

    /// 本作用域是否无绑定。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

/// 名字 interner（旧可见链表测试辅助）：标识符只在解析期哈希一次，供测试/报错辅助反查。
#[derive(Clone, Debug, Default)]
pub struct NameInterner {
    names: Vec<Rc<str>>,
    index: HashMap<Rc<str>, FuncNameId>,
}

impl NameInterner {
    /// 新建空表。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 取名字的 [`FuncNameId`]；首次出现时登记。
    pub fn intern(&mut self, name: &str) -> FuncNameId {
        if let Some(&id) = self.index.get(name) {
            return id;
        }
        let id = self.names.len() as FuncNameId;
        let rc: Rc<str> = Rc::from(name);
        self.names.push(Rc::clone(&rc));
        self.index.insert(rc, id);
        id
    }

    /// 反查名字（仅供旧可见链测试辅助/报错辅助调用）。
    #[must_use]
    pub fn resolve(&self, id: FuncNameId) -> Option<Rc<str>> {
        self.names.get(id as usize).map(Rc::clone)
    }

    /// 已登记的名字数量。
    #[must_use]
    pub fn len(&self) -> usize {
        self.names.len()
    }

    /// 是否为空。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

/// 逐作用域调试表（arena）：编译期一次性构造，之后**只读**，可由多个闭包 `Rc` 共享（§10.5）。
#[derive(Clone, Debug, Default)]
pub struct ScopeDebugTable {
    scopes: Vec<ScopeDebug>,
}

impl ScopeDebugTable {
    /// 新建空表。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 追加一个作用域，返回其 [`ScopeId`]。
    pub fn push(&mut self, scope: ScopeDebug) -> ScopeId {
        let id = ScopeId(self.scopes.len() as u32);
        self.scopes.push(scope);
        id
    }

    /// 按下标取作用域。
    #[must_use]
    pub fn get(&self, id: ScopeId) -> Option<&ScopeDebug> {
        self.scopes.get(id.0 as usize)
    }

    /// 作用域数量。
    #[must_use]
    pub fn len(&self) -> usize {
        self.scopes.len()
    }

    /// 是否为空。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.scopes.is_empty()
    }

    /// 旧可见链枚举器（测试辅助；V2 调试打印不使用）。
    ///
    /// 从 `from` 沿 `parent` 链**内→外**遍历；各作用域内按 `first_slot` + 声明序（slot 升序）；
    /// **遮蔽去重**（同名只取最内层，每名字恰好一项）。返回 `(绝对槽位, 名字)`，供旧测试辅助；
    /// V2 的 `; … ;` 输出行是 `<file>.(<scope>).<name>: <value>`，由写入日志渲染。
    #[must_use]
    pub fn visible_slots(&self, from: ScopeId, names: &NameInterner) -> Vec<(u32, Rc<str>)> {
        let mut seen: HashSet<Rc<str>> = HashSet::new();
        let mut out: Vec<(u32, Rc<str>)> = Vec::new();
        let mut cur = Some(from);
        while let Some(id) = cur {
            let Some(scope) = self.get(id) else { break };
            for (i, &name_id) in scope.names.iter().enumerate() {
                let Some(name) = names.resolve(name_id) else {
                    continue;
                };
                if seen.insert(Rc::clone(&name)) {
                    out.push((scope.first_slot + i as u32, name));
                }
            }
            cur = scope.parent;
        }
        out
    }
}

/// 闭包携带的**旧词法可见链**（测试辅助/`Closure.def_scope` 占位）：
/// `Rc` 共享的只读 [`ScopeDebugTable`] + 定义处的 [`ScopeId`]。
///
/// V2 的调试标签取自 `CapturedVar.home_label` 与 `Env.label`；本链不服务 `; … ;` 打印。
#[derive(Clone, Debug)]
pub struct ScopeChain {
    /// 只读调试表（`Rc` 共享）。
    pub table: Rc<ScopeDebugTable>,
    /// 定义处的最内层作用域。
    pub scope: ScopeId,
}

impl ScopeChain {
    /// 空链（无可见变量）——顶层函数 / 测试用。
    #[must_use]
    pub fn empty() -> Self {
        let mut table = ScopeDebugTable::new();
        let scope = table.push(ScopeDebug::new(0, Vec::new(), None));
        Self {
            table: Rc::new(table),
            scope,
        }
    }

    /// 从定义处内→外枚举可见槽位。
    #[must_use]
    pub fn visible_slots(&self, names: &NameInterner) -> Vec<(u32, Rc<str>)> {
        self.table.visible_slots(self.scope, names)
    }
}

// ===========================================================================
// 测试
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::Closure;

    #[test]
    fn t30_batch_publishes_ordered_immutable_slots_without_replacing_captured_cell() {
        let root = Env::root();
        let child = Env::child_after(&root);
        let old = child.borrow_mut().define_named("x", Value::Int(1), true);
        let cell = child.borrow_mut().capture_local(0).unwrap();
        let before = child.borrow().bindings();
        child.borrow_mut().define_immutable_batch(vec![]);
        assert_eq!(child.borrow().bindings(), before);
        child.borrow_mut().define_immutable_batch(vec![
            ("x".into(), Value::Int(2)), ("y".into(), Value::Int(3)),
        ]);
        assert_eq!(child.borrow().bindings(), vec![
            ("x".into(), 0), ("x".into(), 1), ("y".into(), 2),
        ]);
        assert_eq!(child.borrow().local_binding("x"), Some((1, false)));
        assert_eq!(child.borrow().local_binding("y"), Some((2, false)));
        assert_eq!(child.borrow().get(old).unwrap().as_int(), Some(1));
        assert_eq!(cell.borrow().as_int(), Some(1));
        assert!(Rc::ptr_eq(&cell, &child.borrow_mut().capture_local(0).unwrap()));
        assert_eq!(root.borrow().slot_count(), 0);
        assert_eq!(root.borrow().local_binding("x"), None);
    }

    #[test]
    fn a2_captured_local_upgrades_to_shared_cell() {
        let outer = Env::root();
        let n = outer.borrow_mut().define(Value::Int(0));
        // 闭包创建时捕获 n → 原地升级为共享 cell（A2）。
        let cell = outer.borrow_mut().capture(n).expect("slot exists");

        // 模拟 `fn inc() { n += 1; n }` 被反复调用：写回同一共享单元。
        for _ in 0..3 {
            let cur = match &*cell.borrow() {
                Value::Int(i) => *i,
                other => panic!("expected int, got {}", other.type_name()),
            };
            *cell.borrow_mut() = Value::Int(cur + 1);
        }

        // 定义作用域立即看到闭包的累加结果（共享同一单元）。
        assert_eq!(outer.borrow().get(n).map(|v| v.to_string()), Some("3".to_string()));
        // 再次捕获返回同一 cell（不再新分配）。
        let again = outer.borrow_mut().capture(n).expect("slot exists");
        assert!(Rc::ptr_eq(&cell, &again));
    }

    #[test]
    fn a2_loop_iterations_get_independent_cells() {
        let root = Env::root();
        let mut cells: Vec<Cell> = Vec::new();
        for i in 0..3 {
            // 每次迭代 = 新的块作用域 + 新的槽位（各自新的 cell，§4.5.3）。
            let body = Env::child_after(&root);
            let slot = body.borrow_mut().define(Value::Int(i));
            cells.push(body.borrow_mut().capture(slot).expect("slot exists"));
        }
        // 三个 cell 互不相同（互不共享）。
        for i in 0..cells.len() {
            for j in (i + 1)..cells.len() {
                assert!(!Rc::ptr_eq(&cells[i], &cells[j]), "cell {i} 与 {j} 不应共享");
            }
        }
        // 修改一个不影响其它。
        *cells[0].borrow_mut() = Value::Int(100);
        assert_eq!(cells[1].borrow().to_string(), "1");
        assert_eq!(cells[2].borrow().to_string(), "2");
    }

    #[test]
    fn env_get_set_walks_scope_chain() {
        let root = Env::root();
        let a = root.borrow_mut().define(Value::Int(1));
        let child = Env::child_after(&root);
        let b = child.borrow_mut().define(Value::Int(2));
        assert_eq!(a, 0);
        assert_eq!(b, 1);

        // 子可读 / 写父槽位（沿链）。
        assert_eq!(child.borrow().get(a).map(|v| v.to_string()), Some("1".to_string()));
        assert!(child.borrow_mut().set(a, Value::Int(9)));
        assert_eq!(root.borrow().get(a).map(|v| v.to_string()), Some("9".to_string()));
        // 本作用域槽位。
        assert_eq!(child.borrow().get(b).map(|v| v.to_string()), Some("2".to_string()));
        // 未定义槽位。
        assert!(root.borrow().get(99).is_none());
        assert!(!root.borrow_mut().set(99, Value::Nil));
    }

    #[test]
    fn scope_debug_inner_shadows_outer() {
        let mut names = NameInterner::new();
        let x = names.intern("x");
        let y = names.intern("y");
        let z = names.intern("z");
        let mut table = ScopeDebugTable::new();
        let module = table.push(ScopeDebug::new(0, vec![x, y], None));
        let inner = table.push(ScopeDebug::new(2, vec![x, z], Some(module)));

        let got: Vec<(u32, String)> = table
            .visible_slots(inner, &names)
            .into_iter()
            .map(|(s, n)| (s, n.to_string()))
            .collect();
        // 内→外；同层 slot 升序；遮蔽去重（x 取内层 slot 2）。
        assert_eq!(
            got,
            vec![
                (2, "x".to_string()),
                (3, "z".to_string()),
                (1, "y".to_string()),
            ]
        );
    }

    #[test]
    fn scope_debug_empty_chain_yields_nothing() {
        let chain = ScopeChain::empty();
        let names = NameInterner::new();
        assert!(chain.visible_slots(&names).is_empty());
    }

    #[test]
    fn name_interner_is_stable_and_resolvable() {
        let mut names = NameInterner::new();
        let x1 = names.intern("x");
        let y = names.intern("y");
        let x2 = names.intern("x");
        assert_eq!(x1, x2);
        assert_ne!(x1, y);
        assert_eq!(names.len(), 2);
        assert_eq!(names.resolve(x1).as_deref(), Some("x"));
        assert_eq!(names.resolve(y).as_deref(), Some("y"));
        assert_eq!(names.resolve(99), None);
    }

    #[test]
    fn closure_carries_def_scope_chain() {
        let mut names = NameInterner::new();
        let captured = names.intern("captured");
        let mut table = ScopeDebugTable::new();
        let outer = table.push(ScopeDebug::new(0, vec![captured], None));
        let inner = table.push(ScopeDebug::new(1, Vec::new(), Some(outer)));
        let chain = Rc::new(ScopeChain {
            table: Rc::new(table),
            scope: inner,
        });

        let f = Closure::named("inc", Rc::clone(&chain));
        // 闭包定义处的可见链能看到捕获到的外层名字。
        let got: Vec<(u32, String)> = f
            .def_scope
            .visible_slots(&names)
            .into_iter()
            .map(|(s, n)| (s, n.to_string()))
            .collect();
        assert_eq!(got, vec![(0u32, "captured".to_string())]);
    }
}
