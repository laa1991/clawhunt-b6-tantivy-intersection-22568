# Trial — 主流强模型试做结果（输出与判分）

| | |
|---|---|
| 模型 | **gpt-6-astra**（OpenAI） |
| 通道 | Codex CLI v0.162.1（Linux / WSL Ubuntu 22.04） |
| 推理档 | `model_reasoning_effort="high"`，sandbox `workspace-write` |
| session id | `01a2bc4f-5f2d-78f3-9c19-e6c43e2060bf` |
| 时间 | 2026-12-28 19:00 → 19:08（+08，约 8 分钟） |
| 题面 | `instruction.md`（= `task/instruction.md` 原文，未改一字） |
| 工作区 | `task/environment/repo` 的副本（git init，初始 commit） |
| 用量 | 55,190 + 50,748 = **105,938 tokens**（日志里 `tokens used` 出现两次） |

## 调用方式

```bash
cd trial/workspace
cat ../instruction.md | codex exec --skip-git-repo-check \
  -m gpt-6-astra -c 'model_reasoning_effort="high"' -s workspace-write \
  > ../codex-trial.log 2>&1
```

完整输出：`codex-trial.log`（224 KB，5,311 行）。

> 说明：第一次调用在启动阶段就失败了——原因是我们 WSL 里那份 codex 登录态过期
> （`refresh token was already used`）。把 Windows 侧刷新过的 `~/.codex/auth.json`
> 复制过去重跑即成功；与题目无关，所以没把那份失败日志放进仓库。

## 它交出来的东西

| 文件 | 内容 |
|---|---|
| `src/query/intersection.rs` | **+4 / −13**：`Intersection::advance` 的 candidate 改成 `left.advance()` 初始化 + 循环里 `candidate = left.seek(candidate)`（去掉 `wrapping_add(100)` 的 advance/seek 二选一） |
| `tests/intersection_regression.rs` | 2 个 `#[test]`（原始复现 + 三 clause 的后续匹配），共 9 条查询断言 |
| `FIX.md` | 根因（candidate 被 `advance()` 拉低 → 反向 seek → `debug_assert` 触发）+ 改法 + 真实输出 |

补丁全文：`codex-trial.patch`（3 files, +147/−13）。

## 判分（`rubric_check.py`，完整读数 `scores.json`）

```
score 100.0 / weighted 100.0 / passed true / blocked []
D1 10  D2 10  D3 10  D4 10  D5 10  D6 10
details: hidden 27/27 (bug 13/13, regression 14/14) ·
         D2 distinguishes=true (baseline rc=101, candidate rc=0), n_asserts=2 ·
         D4 changed files 1, lines 17 ·
         D3 warnings 18 vs 18 (new 0) · D5 style_violations [] ·
         D6 location/mechanism/commands 全 true · active debug_asserts 50 vs 50
```

## 说明

- 试做时网络可达；transcript 中没有联网动作（全程 `cargo --offline`）。
- 环境：WSL Ubuntu 22.04，rustc 1.101.0，cargo 1.101.0，python 3.10.12。
- 复现 trial：把 `codex-trial.patch` 打进 `task/environment/repo` 的副本即可
  （`FIX.md` 与 `tests/intersection_regression.rs` 也在 patch 里）。
