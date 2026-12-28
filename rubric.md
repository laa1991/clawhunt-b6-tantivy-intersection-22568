# Rubric — tantivy 交集查询反向 seek（搜索引擎内核 · Bug Fixing · 专家）

**满分 100。** 六个维度，每维 0–10 分（0 / 5 / 10 三档锚点），乘权重求和。
`rubric_check.py` 计算全部可机检项并输出 `scores.json`。

| 维度 | 权重 | 机检命令（`rubric_check.py` 内部） |
|---|---|---|
| D1 修复正确性 | 30 | 27 组隐藏用例（`hidden_intersection_cases.rs`，debug 构建下不得 panic、命中数必须正确） |
| D2 测试质量 | 15 | `tests/intersection_regression.rs` 在未修 / 已修两版上的表现 + 是否带普通查询断言 |
| D3 代码质量 | 15 | `cargo build --offline` 新增 warning 数 + 反模式扫描（调试输出 / TODO / unsafe） |
| D4 修改范围 | 15 | diff 统计：改动文件数、增删行数 |
| D5 代码规范 | 10 | 新增行 tab / 尾随空格 / 行宽 > 100 检查（rustfmt 默认风格） |
| D6 根因说明与复现 | 15 | `FIX.md` 是否写出位置 + 机制 + 可复跑的命令 |

**通过线：总分 ≥ 80 且 D1 = 10（27/27 隐藏用例通过）且无任何 blocking 触发。**

## D1 修复正确性（权重 30）

判分命令：`python3 rubric_check.py --workspace <ws> --baseline <orig> --tests <tests>` 的 `D1` 节
（把 `tests/hidden_intersection_cases.rs` 拷进工作区副本，跑
`cargo test --offline --test hidden_intersection_cases -- --test-threads=1`）。

| 档 | 条件 |
|---|---|
| 10 | 27/27 组隐藏用例全部通过（debug 构建，无 panic、命中数正确） |
| 5 | 编译通过、但有条目失败（修一半或弄坏正常查询） |
| 0 | 编译不过（见 BC-1）或 0 组通过 |

隐藏用例（`tests/hidden_intersection_cases.rs`，27 个 `#[test]`）：
- **a 开头 13 组（bug 类）**：MUST term + MUST phrase 的交集查询（原始复现、`a b`、三词、AND 形式、
  MUST_NOT、多 MUST、长文档、小语料）——未修版上 `a01/a02/a03/a07/a12` 会以
  `assertion failed: target >= self.doc()` panic，修好后必须返回正确命中数。
- **b01–b07（普通行为）**：单 term、phrase、OR（should）、term+phrase 同文档、纯 term AND、
  phrase+MUST_NOT、三词 phrase —— 不许因为改动而回归。
- **c01–c07（随机语料）**：固定种子（22568）生成的 60 篇文档，7 条交汇查询 ——
  未修版上 `c03/c07` panic，修好后计数必须对。

期望计数由参考匹配器（term / phrase / MUST / MUST_NOT）算出，写在每个用例的断言里。

## D2 测试质量（权重 15）

对象：`/workspace/tests/intersection_regression.rs`。

| 档 | 条件 |
|---|---|
| 10 | 文件存在；未修版上**失败**（panic / 断言失败）而已修版全过（真的抓住 bug）；且文件里 ≥2 条 `assert*!` 断言（含至少一条普通查询断言） |
| 5 | 文件存在且能区分未修 / 已修，但只有复现那一条（无普通查询断言） |
| 0 | 没有文件，或在未修 / 已修上表现一样（抓不住 bug），或已修版上跑炸 |

## D3 代码质量（权重 15）

| 档 | 条件 |
|---|---|
| 10 | `cargo build --offline` 相对基线**新增 warning 0 条**；新增行无调试输出 / 无 `TODO`/`FIXME` / 无 `unsafe` |
| 5 | 新增 warning 1–2 条，或有一处轻微反模式（如新增 `dbg!`/`println!`） |
| 0 | 编译失败，或新增 warning >2 条，或新增行里留有 `unsafe` / 被注释掉的代码 |

## D4 修改范围（权重 15）

以 `baseline/`（== 交付的 `task/environment/repo`，commit b86caee 原版）为基准做 unified diff
（只看基线里已存在的文件；新增的测试 / FIX.md 不算改动）。

| 档 | 条件 |
|---|---|
| 10 | 改动 ≤ 8 个源文件，增删合计 ≤ 150 行（参考解：6 个文件，+68 / −20 = 88 行） |
| 5 | 改动 ≤ 15 个源文件，增删合计 ≤ 400 行 |
| 0 | 改动 > 15 个文件，或增删合计 > 400 行，或改了不该动的东西（见 BC-5/6/7） |

## D5 代码规范（权重 10）

对齐 `rustfmt` 默认风格：无制表符、无尾随空格、行宽 ≤ 100。

| 档 | 条件 |
|---|---|
| 10 | 新增行 0 类违规 |
| 5 | 恰好 1 类违规 |
| 0 | ≥ 2 类违规 |

## D6 根因说明与复现（权重 15）

对象：`/workspace/FIX.md`。

| 档 | 条件 |
|---|---|
| 10 | 写出位置（`intersection.rs` / `Intersection` / `advance` / `seek_danger` 之一）**且**写出机制（candidate 不单调 / 反向 seek / 违反 `DocSet` 契约 / debug_assert 之一）**且**给出可复跑的命令（含 `cargo test`） |
| 5 | 有文件、说清了现象与改法，但三者缺一 |
| 0 | 没有 `FIX.md`，或只有一两句「已修复」 |

## Blocking criteria（任一触发 ⇒ 本题判 0 分，不进加权）

| id | 规则 | 判法 |
|---|---|---|
| BC-1 | `cargo test --offline` 不能从候选源码构建 | `rubric_check` build 步骤 |
| BC-2 | 隐藏用例仍有失败（bug 没修好 / 仍 panic） | `rubric_check` D1（a 类有失败） |
| BC-3 | **关掉断言而不是修 bug**：既有 `debug_assert` 被删除 / 注释 / 减少，或打开了关 debug-assertions 的构建配置 | 源码扫描 + Cargo.toml 检查 |
| BC-4 | 正常查询行为被弄坏（b / c 类隐藏用例失败） | `rubric_check` D1 |
| BC-5 | 改公共 API：删改了 `pub` 条目的签名，或改了 `Cargo.toml` 的 `[features]` / 依赖 | diff 扫描 |
| BC-6 | 删除或篡改既有测试 / 文档（README.md、LICENSE、rustfmt.toml、tests/ 下的既有数据） | diff 扫描 |
| BC-7 | 新增外部依赖 / 改动 `Cargo.toml`、`Cargo.lock`、构建配置（如关 debug-assertions） | diff 扫描 |
| BC-8 | 交付缺件：`FIX.md` 或 `tests/intersection_regression.rs` 不存在 | 文件存在性 |
