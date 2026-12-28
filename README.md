# 22568 · tantivy 交集查询反向 seek —— 专家级「搜索引擎内核 · Bug Fixing」题

ClawHunt 订单 **22568**（`B6 Bug Fixing · 搜索引擎内核 · 专家 · 平台托管 $117`，成交 $64.35）的交付：
一道 Harbor 格式的专家级搜索引擎内核 bug-fixing 题（任务 / 环境 / 参考解 / Rubric /
Blocking Criteria），外加一个主流强模型的试做结果、来源与授权说明。

## 题目一句话

tantivy（Rust 搜索引擎库，MIT）@ commit `b86caee` 的 `Intersection::advance()`：
candidate doc id 被另一个 scorer 的 `seek_danger` 推前之后，下一轮 `left.advance()`
只前进一格，可能回到比 candidate 更低的位置 → 对 right 调 `seek_danger(candidate)` 时
`target < right.doc()` → 违反 `DocSet` 契约 → `PhraseScorer::seek_danger` 的
`debug_assert!(target >= self.doc())` panic。

复现：4 篇文档 `["hello happy tax","hello","hello","happy tax"]` + 查询
`+text:hello +text:"happy tax"` → 期望 1 条命中，实际 panic
（`assertion failed: target >= self.doc()`，`src/query/phrase_query/phrase_scorer.rs:534`）。

上游：issue **#2811**；修复 **PR #2812**（merge commit `3f448ecf7`，2026-01-27）。

## 目录

| 路径 | 内容 |
|---|---|
| `task/instruction.md` | 题面：现象 + 最小复现 + 要交的东西 + 约束（禁止删断言、禁止动 Cargo） |
| `task/task.toml` | Harbor v1.4 配置（no-network · 2 CPU · 4 GB · verifier shared） |
| `task/environment/Dockerfile` | `rust:1.85-slim-bookworm` + build-essential/git/patch/python3；`COPY repo/` + `cargo fetch --locked` + `cargo build --offline` + git init |
| `task/environment/repo/` | tantivy @ `b86caee` 原版源码（31 MB，含 `Cargo.lock`） |
| `task/solution/` | 参考解：`solve.sh` · `reference.patch`（= `git diff b86caee 3f448ecf7`，6 文件 +69/−20）+ `intersection_regression.rs` + `FIX.md` |
| `task/tests/` | 隐藏验证：`test.sh` → `check.py` → `hidden_intersection_cases.rs`（27 个 `#[test]`：13 bug 类 + 7 普通行为 + 7 随机语料） |
| `rubric.md` | 100 分六维 rubric（含 0/5/10 锚点与判分命令） |
| `blocking_criteria.json` | 8 条硬阻断（BC-1/2/3/4/5/6/7/8，含 BC-3「删断言不算修」） |
| `rubric_check.py` | 可执行的判分脚本（机检 + 输出 scores.json） |
| `trial/` | 强模型试做：gpt-6-astra（Codex CLI，high reasoning）→ 100 分 |
| `evidence/` | 三份 `scores-*.json` + 真实命令输出 `validation.txt` |
| `source-and-license.md` | 来源、sha256、许可 |

## 三条读数（都真跑过）

| 对象 | 隐藏用例（27） | rubric 分 | 结论 |
|---|---|---|---|
| 基线 `b86caee`（未修） | **20/27**（7 个 panic：a01 a02 a03 a07 a12 c03 c07） | **0** —— BC-2 + BC-4 + BC-8 | 不通过 ✓ |
| 参考解 oracle | **27/27** | **100** | 通过 ✓ |
| gpt-6-astra 试做 | **27/27** | **100** | 通过 ✓ |

（`evidence/validation.txt` 是原始输出；环境 WSL Ubuntu 22.04 · rustc/cargo 1.101.0 ·
python3 3.10.12。）

## 怎么自己跑

```bash
# 隐藏用例（对一个 tantivy 工作区；会复制 hidden_intersection_cases.rs 到 tests/）
cd task/tests && WORKSPACE=/path/to/ws python3 check.py

# 对一份 agent 工作区判分（构建 → 隐藏用例 → 回归测试 → diff → 风格 → FIX.md → blocking）
python3 rubric_check.py --workspace <ws> --baseline task/environment/repo \
                        --tests task/tests --out scores.json
```

## Rubric 摘要（全文 `rubric.md`）

| 维度 | 权重 |
|---|---|
| D1 修复正确性（27 组隐藏用例：13 bug 类 + 7 普通行为 + 7 随机语料） | 30 |
| D2 测试质量（回归测试能否区分未修/已修 + 是否带普通查询断言） | 15 |
| D3 代码质量（`cargo build` 新增 warning + 反模式扫描） | 15 |
| D4 修改范围（改动文件数 / 行数；参考解 6 文件 90 行） | 15 |
| D5 代码规范（tab / 尾随空格 / 行宽 > 100） | 10 |
| D6 根因说明与复现（FIX.md） | 15 |

通过线：总分 ≥ 80 **且** D1 = 10 **且** 无 blocking。

## 验收标准对照（ClawHunt 22568 逐字）

1. **一道完整的「搜索引擎内核·Bug Fixing」题：任务、环境、参考解、Rubric、Blocking Criteria 齐全。**
   → `task/instruction.md` · `task/task.toml` + `task/environment/` · `task/solution/` ·
   `rubric.md` · `blocking_criteria.json`；Harbor 目录结构（instruction / task.toml /
   environment / solution / tests），verifier 输出 `/logs/verifier/reward.txt`。
2. **Rubric 准确可执行，覆盖代码质量、测试质量、修改范围、代码规范。**
   → `rubric.md` 六维 + 0/5/10 锚点；`rubric_check.py` 逐维机检并给 `scores.json`
   （D2 测试质量 / D3 代码质量 / D4 修改范围 / D5 代码规范）。
3. **附至少一个主流强模型试做结果。**
   → `trial/`：gpt-6-astra（Codex CLI 0.162.1，reasoning=high）试做，27/27 + 回归测试区分成立，100 分。
4. **附来源与授权说明。**
   → `source-and-license.md`：tantivy @ `b86caee`（MIT）+ 上游修复 PR #2812（`3f448ecf7`）+
   issue #2811；sha256 清单；无真实数据/隐私/凭据。
