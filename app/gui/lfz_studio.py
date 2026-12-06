#!/usr/bin/env python3
"""LFZ Studio: a small Tkinter GUI host for the LFZ V2 demos.

The GUI is only a host: every demo is executed by the LFZ interpreter
(`dist/lfz.exe` or `lfz` on PATH). This keeps the language logic in LFZ
while giving the course demo a real window.

Usage:
    python app/gui/lfz_studio.py
    python app/gui/lfz_studio.py --self-test
    python app/gui/lfz_studio.py --smoke
"""
from __future__ import annotations

import os
import shutil
import subprocess
import sys
import threading
from pathlib import Path
import tkinter as tk
from tkinter import ttk

ROOT = Path(__file__).resolve().parents[2]

DEMOS = [
    {
        "id": "guess_number",
        "title": "猜数字（游戏）",
        "script": "examples/demos/guess_number.lfz",
        "stdin": "50\n75\n88\n",
        "desc": "随机 secret（seed 固定）+ input + attempt 处理非法整数。示例输入 50/75/88 可复现猜中 88。",
    },
    {
        "id": "tic_tac_toe",
        "title": "井字棋（游戏）",
        "script": "examples/demos/tic_tac_toe.lfz",
        "stdin": "1\n4\n2\n5\n3\n",
        "desc": "双人轮流，enum/switch/数组/输入校验。示例输入 1/4/2/5/3 可复现 X 获胜。",
    },
    {
        "id": "state_machine",
        "title": "订单状态机",
        "script": "examples/demos/state_machine.lfz",
        "stdin": "",
        "desc": "enum/switch + 命名实参 + attempt 错误恢复 + `; … ;` 写入日志。",
    },
    {
        "id": "pipeline_report",
        "title": "数据管道报表",
        "script": "examples/demos/pipeline_report.lfz",
        "stdin": "",
        "desc": "struct/数组 + `|>` + filter/sortBy/reduce + JSON 输出。",
    },
    {
        "id": "csv_report",
        "title": "CSV 小报表",
        "script": "examples/demos/csv_report.lfz",
        "stdin": "",
        "desc": "csvRead + 分组聚合 + JSON；自动查找 data/orders.csv，也可传 CSV 路径。",
    },
    {
        "id": "debug_scope_story",
        "title": "调试范围故事",
        "script": "examples/demos/debug_scope_story.lfz",
        "stdin": "",
        "desc": "A1 透明、return 穿出范围不打印、只记录数据写入的 `; … ;`。",
    },
]


def find_lfz() -> Path | None:
    """Prefer the repo release binary; fall back to `lfz` on PATH."""
    name = "lfz.exe" if os.name == "nt" else "lfz"
    local = ROOT / "dist" / name
    if local.is_file():
        return local
    found = shutil.which("lfz")
    return Path(found) if found else None


def run_demo(demo: dict, stdin_text: str, timeout: int = 20) -> tuple[int, str, str]:
    lfz = find_lfz()
    if lfz is None:
        return 127, "", "找不到 LFZ：dist/lfz.exe 不存在，PATH 中也没有 lfz。"
    script = ROOT / demo["script"]
    try:
        proc = subprocess.run(
            [str(lfz), "run", str(script)],
            cwd=str(ROOT),
            input=stdin_text,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=timeout,
        )
        return proc.returncode, proc.stdout, proc.stderr
    except subprocess.TimeoutExpired:
        return 124, "", f"运行超时（{timeout}s）。"
    except OSError as exc:
        return 126, "", f"无法启动 LFZ：{exc}"


def self_test() -> int:
    lfz = find_lfz()
    print(f"LFZ: {lfz}")
    failed = 0
    for demo in DEMOS:
        code, out, err = run_demo(demo, demo["stdin"])
        first = (out.strip().splitlines() or ["<no stdout>"])[-1]
        status = "PASS" if code == 0 else "FAIL"
        if code != 0:
            failed += 1
        print(f"[{status}] {demo['id']:<18} exit={code} :: {first}")
        if err.strip():
            print(f"       stderr: {err.strip().splitlines()[-1]}")
    print(f"SUMMARY {len(DEMOS) - failed}/{len(DEMOS)} passed, {failed} failed")
    return 0 if failed == 0 else 1


class Studio:
    def __init__(self, root: tk.Tk) -> None:
        self.root = root
        self.root.title("LFZ Studio — V2 Demo Runner")
        self.root.geometry("1040x720")
        self.root.minsize(860, 560)
        self.root.configure(bg="#11151c")

        self.lfz = find_lfz()
        self._build_style()
        self._build_header()
        self._build_body()
        self._build_status()
        self._select(0)

    def _build_style(self) -> None:
        style = ttk.Style(self.root)
        try:
            style.theme_use("clam")
        except tk.TclError:
            pass
        bg, panel, fg, muted = "#11151c", "#1a212b", "#e8eef7", "#9aa8ba"
        accent, accent2 = "#4cc2ff", "#ffcc66"
        style.configure(".", background=bg, foreground=fg, font=("Segoe UI", 10))
        style.configure("Panel.TFrame", background=panel)
        style.configure("Header.TFrame", background="#0b0f14")
        style.configure("Header.TLabel", background="#0b0f14", foreground=fg, font=("Segoe UI Semibold", 20))
        style.configure("Sub.TLabel", background="#0b0f14", foreground=muted, font=("Segoe UI", 9))
        style.configure("Panel.TLabel", background=panel, foreground=fg)
        style.configure("Muted.TLabel", background=panel, foreground=muted, font=("Segoe UI", 9))
        style.configure("Accent.TButton", background=accent, foreground="#071018", font=("Segoe UI Semibold", 10), padding=(16, 8))
        style.map("Accent.TButton", background=[("active", "#7fd4ff"), ("disabled", "#315263")])
        style.configure("Ghost.TButton", background=panel, foreground=fg, padding=(12, 7))
        style.map("Ghost.TButton", background=[("active", "#243040")])
        style.configure("Treeview", background=panel, fieldbackground=panel, foreground=fg, rowheight=30, font=("Segoe UI", 10))
        style.configure("Treeview.Heading", background="#0f141a", foreground=muted, font=("Segoe UI Semibold", 9))
        style.map("Treeview", background=[("selected", accent)], foreground=[("selected", "#071018")])

    def _build_header(self) -> None:
        header = ttk.Frame(self.root, style="Header.TFrame", padding=(20, 16))
        header.pack(fill="x")
        ttk.Label(header, text="LFZ Studio", style="Header.TLabel").pack(side="left")
        ttk.Label(header, text="  GUI 宿主 · 业务逻辑由 LFZ 执行", style="Sub.TLabel").pack(side="left", padx=(10, 0), pady=(8, 0))
        version = "未找到 LFZ"
        if self.lfz:
            try:
                version = subprocess.run([str(self.lfz), "--version"], capture_output=True, text=True, timeout=5).stdout.strip() or str(self.lfz)
            except Exception:
                version = str(self.lfz)
        ttk.Label(header, text=version, style="Sub.TLabel").pack(side="right", pady=(8, 0))

    def _build_body(self) -> None:
        body = ttk.Frame(self.root, padding=16)
        body.pack(fill="both", expand=True)
        body.columnconfigure(0, weight=0)
        body.columnconfigure(1, weight=1)
        body.rowconfigure(0, weight=1)

        left = ttk.Frame(body, style="Panel.TFrame", padding=10)
        left.grid(row=0, column=0, sticky="nsw", padx=(0, 14))
        ttk.Label(left, text="Demo 列表", style="Muted.TLabel").pack(anchor="w", pady=(0, 8))
        self.listbox = tk.Listbox(
            left, width=28, height=14, activestyle="none",
            bg="#1a212b", fg="#e8eef7", selectbackground="#4cc2ff", selectforeground="#071018",
            highlightthickness=0, borderwidth=0, font=("Segoe UI", 10),
        )
        for demo in DEMOS:
            self.listbox.insert("end", "  " + demo["title"])
        self.listbox.pack(fill="both", expand=True)
        self.listbox.bind("<<ListboxSelect>>", self._on_select)
        ttk.Label(left, text="提示：游戏 demo 在右侧输入框\n按行提供输入。", style="Muted.TLabel", justify="left").pack(anchor="w", pady=(10, 0))

        right = ttk.Frame(body)
        right.grid(row=0, column=1, sticky="nsew")
        right.columnconfigure(0, weight=1)
        right.rowconfigure(3, weight=1)

        self.title_var = tk.StringVar()
        ttk.Label(right, textvariable=self.title_var, style="Panel.TLabel", font=("Segoe UI Semibold", 15)).grid(row=0, column=0, sticky="w")
        self.desc_var = tk.StringVar()
        ttk.Label(right, textvariable=self.desc_var, style="Muted.TLabel", wraplength=720, justify="left").grid(row=1, column=0, sticky="ew", pady=(4, 10))

        input_frame = ttk.Frame(right, style="Panel.TFrame", padding=10)
        input_frame.grid(row=2, column=0, sticky="ew", pady=(0, 10))
        input_frame.columnconfigure(0, weight=1)
        ttk.Label(input_frame, text="stdin（每行一条；无输入留空）", style="Muted.TLabel").grid(row=0, column=0, sticky="w")
        self.input_text = tk.Text(input_frame, height=5, bg="#0f141a", fg="#e8eef7", insertbackground="#e8eef7", relief="flat", font=("Consolas", 10))
        self.input_text.grid(row=1, column=0, sticky="ew", pady=(4, 0))

        button_row = ttk.Frame(right)
        button_row.grid(row=3, column=0, sticky="new")
        self.run_btn = ttk.Button(button_row, text="运行 Demo", style="Accent.TButton", command=self._run_clicked)
        self.run_btn.pack(side="left")
        ttk.Button(button_row, text="清空输出", style="Ghost.TButton", command=self._clear_output).pack(side="left", padx=(8, 0))

        output_frame = ttk.Frame(right, style="Panel.TFrame", padding=10)
        output_frame.grid(row=4, column=0, sticky="nsew", pady=(10, 0))
        output_frame.columnconfigure(0, weight=1)
        output_frame.rowconfigure(0, weight=1)
        ttk.Label(output_frame, text="输出（stdout / stderr / exit code）", style="Muted.TLabel").grid(row=0, column=0, sticky="w")
        self.output_text = tk.Text(output_frame, height=18, bg="#0b0f14", fg="#d9e6f2", insertbackground="#d9e6f2", relief="flat", font=("Consolas", 10), wrap="word")
        self.output_text.grid(row=1, column=0, sticky="nsew", pady=(4, 0))
        self.output_text.configure(state="disabled")

    def _build_status(self) -> None:
        self.status_var = tk.StringVar(value="就绪")
        ttk.Label(self.root, textvariable=self.status_var, style="Sub.TLabel", padding=(20, 6)).pack(fill="x")

    def _select(self, index: int) -> None:
        index = max(0, min(index, len(DEMOS) - 1))
        self.listbox.selection_clear(0, "end")
        self.listbox.selection_set(index)
        self.listbox.activate(index)
        self.current = DEMOS[index]
        self.title_var.set(self.current["title"])
        self.desc_var.set(self.current["desc"])
        self.input_text.delete("1.0", "end")
        if self.current["stdin"]:
            self.input_text.insert("1.0", self.current["stdin"])
        self._clear_output()

    def _on_select(self, _event=None) -> None:
        selection = self.listbox.curselection()
        if selection:
            self._select(selection[0])

    def _clear_output(self) -> None:
        self.output_text.configure(state="normal")
        self.output_text.delete("1.0", "end")
        self.output_text.configure(state="disabled")

    def _append_output(self, text: str) -> None:
        self.output_text.configure(state="normal")
        self.output_text.insert("end", text)
        self.output_text.see("end")
        self.output_text.configure(state="disabled")

    def _run_clicked(self) -> None:
        demo = self.current
        stdin_text = self.input_text.get("1.0", "end-1c")
        self.run_btn.configure(state="disabled")
        self.status_var.set(f"运行中：{demo['title']} …")
        self._clear_output()
        threading.Thread(target=self._run_worker, args=(demo, stdin_text), daemon=True).start()

    def _run_worker(self, demo: dict, stdin_text: str) -> None:
        code, out, err = run_demo(demo, stdin_text)
        self.root.after(0, lambda: self._show_result(demo, code, out, err))

    def _show_result(self, demo: dict, code: int, out: str, err: str) -> None:
        self._append_output(out)
        if err:
            self._append_output("\n[stderr]\n" + err)
        self._append_output(f"\n[exit {code}]\n")
        self.status_var.set(f"{demo['title']} · exit {code}")
        self.run_btn.configure(state="normal")


def capture_window(root: tk.Tk, path: Path) -> None:
    """Capture the Tk window (for README/defense evidence)."""
    from PIL import ImageGrab

    root.lift()
    root.update_idletasks()
    root.update()
    x, y = root.winfo_rootx(), root.winfo_rooty()
    w, h = root.winfo_width(), root.winfo_height()
    ImageGrab.grab(bbox=(x, y, x + w, y + h)).save(path)
    root.destroy()


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()

    root = tk.Tk()
    studio = Studio(root)
    if "--screenshot" in sys.argv:
        root.geometry("1040x720+40+40")
        root.attributes("-topmost", True)
        root.lift()
        path = ROOT / "app" / "gui" / "screenshot.png"
        try:
            given = sys.argv[sys.argv.index("--screenshot") + 1]
            if not given.startswith("--"):
                path = Path(given)
        except IndexError:
            pass
        idx = next(i for i, d in enumerate(DEMOS) if d["id"] == "tic_tac_toe")
        studio._select(idx)
        root.after(300, studio._run_clicked)
        root.after(2200, lambda: capture_window(root, path))
        root.mainloop()
        print(path)
        return 0
    if "--smoke" in sys.argv:
        root.after(900, root.destroy)
    root.mainloop()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
