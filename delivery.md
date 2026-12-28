# 22568 交付 · tantivy 交集查询反向 seek —— 专家级「搜索引擎内核 · Bug Fixing」题（Harbor）

仓库：https://github.com/laa1991/clawhunt-b6-tantivy-intersection-22568
commit：`f70d592e3f0202748a24d5f7d067657c91145192`（main）

## 一句话

tantivy（Rust 搜索引擎库，MIT）@ commit `b86caee` 的 `Intersection::advance()`：
candidate doc id 被另一个 scorer 的 `seek_danger` 推前之后，下一轮 `left.advance()` 只前进一格，
可能回到比 candidate 更低的位置 → 对 right 调 `seek_danger(candidate)` 时 `target < right.doc()`，
违反 `DocSet` 契约 → `PhraseScorer::seek_danger` 的 `debug_assert!(target >= self.doc())` panic
（`src/query/phrase_query/phrase_scorer.rs:534`）。
交付 = Harbor 任务包（任务 / 环境 / 参考解 / 隐藏验证 / 可执行判分）+ 100 分 Rubric +
8 条 Blocking Criteria + gpt-6-astra 试做（27/27，100 分）+ 来源授权。

## 一、逐条对照验收标准（4 条）

### 1) 一道完整的「搜索引擎内核·Bug Fixing」题：任务、环境、参考解、Rubric、Blocking Criteria 齐全

- 任务（题面）：`task/instruction.md` —— 现象（panic 的原始复现：4 篇文档 + `+text:hello +text:"happy tax"` →
  期望 1 条命中）+ 最小复现代码 + 要交的三样（修源码 / `tests/intersection_regression.rs` / `FIX.md`）+ 约束
  （离线 `cargo test --offline`；不许改 Cargo.toml/Cargo.lock；不许删/注释 debug_assert；最小改动 + rustfmt 风格）
- 环境：`task/environment/Dockerfile` —— `FROM rust:1.90-slim-bookworm` + build-essential / ca-certificates /
  git / patch / python3；`COPY repo/ /workspace/`（tantivy @ `b86caee` 原版源码 31 MB + `Cargo.lock`）；
  `RUN cargo fetch --locked && cargo build --offline`（依赖在镜像构建期下好，运行期 `CARGO_NET_OFFLINE=true`）；
  `git init` + 初始 commit
- 配置：`task/task.toml`（Harbor v1.4；`network_mode = "no-network"`；cpus 2 / memory 4096 / storage 8192；
  verifier shared，timeout 900）
- 参考解：`task/solution/solve.sh` + `task/solution/reference.patch`
  （= `git diff b86caee 3f448ecf7`，**6 文件 +69/−20**，上游修复 PR #2812）+ `intersection_regression.rs` + `FIX.md`
- 验证：`task/tests/test.sh` → `task/tests/check.py` → `task/tests/hidden_intersection_cases.rs`
  （**27 个 `#[test]`**：13 bug 类 a* + 7 普通行为 b* + 7 随机语料 c*），reward 写 `/logs/verifier/reward.txt`
- Rubric：`rubric.md`（100 分 6 维）；Blocking：`blocking_criteria.json`（8 条 BC-1/2/3/4/5/6/7/8，触发 → 总分 0）

### 2) Rubric 准确可执行，覆盖代码质量、测试质量、修改范围、代码规范

`rubric.md` 六维（权重）：D1 修复正确性 30 · D2 测试质量 15 · D3 代码质量 15 · D4 修改范围 15 ·
D5 代码规范 10 · D6 根因说明与复现 15；每维 0/5/10 锚点 + 判分命令；通过线：总分 ≥ 80 且 D1 = 10 且无 blocking。

`rubric_check.py` 可执行（输出 scores.json）：

    python3 rubric_check.py --workspace <ws> --baseline task/environment/repo --tests task/tests --out scores.json

- D1 正确性：27 组隐藏用例（debug 构建，不得 panic、命中数必须与参考匹配器一致）
- D2 测试质量：`tests/intersection_regression.rs` 在未修 / 已修两版上的表现（未修 rc=101、已修 rc=0 才算
  distinguishes）+ 文件里 ≥2 条 `assert*!`（含至少一条普通查询断言）
- D3 代码质量：`cargo build --offline` 相对基线**新增 warning** 数（基线 18 条 manifest warning 不计）+ 反模式扫描
  （`dbg!` / `println!` / `unsafe` / `TODO`）
- D4 修改范围：diff 文件数 + 增删行数（10: ≤8 文件 ≤150 行；5: ≤15 文件 ≤400 行；否则 0；参考解 6 文件 90 行）
- D5 代码规范：新增行的 tab / 尾随空格 / 行宽 > 100 三类违规计数
- D6：`FIX.md` 是否给出位置（intersection / advance / seek_danger）+ 机制（monotonic / backward / contract /
  debug_assert）+ 命令（cargo test）

### 3) 附至少一个主流强模型试做结果

`trial/`：模型 **gpt-6-astra**（Codex CLI 0.162.1，reasoning_effort=high，sandbox workspace-write），
2026-12-28 19:00 → 19:08（+08，约 8 分钟），105,938 tokens（55,190 + 50,748），
session id `01a2bc4f-5f2d-78f3-9c19-e6c43e2060bf`。

- 题面：`trial/instruction.md` = `task/instruction.md` 原文（未改一字，未被 provider 拦）
- 输出：`trial/codex-trial.log`（224 KB）· 补丁 `trial/codex-trial.patch`（3 files, +147/−13，
  其中 `src/query/intersection.rs` +4/−13）· `trial/FIX.md` · `trial/intersection_regression.rs` · 判分 `trial/scores.json`
- 判分：rubric_check → **score 100 / passed**；D1 27/27；D2 distinguishes=true（baseline rc=101, candidate rc=0）；
  D3 新增 warning 0；D4 1 文件 17 行；D5 0 违规；D6 全项

### 4) 附来源与授权说明

`source-and-license.md`：tantivy（quickwit-oss/tantivy）@ commit `b86caee`（MIT，LICENSE 全文在
`task/environment/repo/LICENSE`）+ `Cargo.lock` sha256 + 上游 issue **#2811** / PR **#2812**（merge `3f448ecf7`）；
隐藏用例与其余文字均为本单作者原创；无真实生产数据、无凭证、无隐私；许可 MIT 覆盖 AI 训练与评测及改写加工。

## 二、真实命令与原始输出（环境 WSL Ubuntu 22.04 · rustc/cargo 1.101.0 · Python 3.10.12）

原文同时存在 `evidence/validation.txt`；三份判分 JSON 在 `evidence/scores-{baseline,oracle,trial}.json`。

```
## environment
Mon Dec 28 19:12:23 CST 2026
Linux ANN 6.18.58.1-microsoft-standard-WSL2 x86_64
rustc 1.101.0 (4fe83d837 2026-12-22)
cargo 1.101.0 (6b5fa4792 2026-12-16)
Python 3.10.12

## 1) baseline b86caee · hidden_intersection_cases.rs (debug)
test result: FAILED. 20 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.45s
  panicked: a01_original_repro / a02_ab / a03_red_blue / a07_and_form / a12_long_docs / c03_random_corpus / c07_random_corpus
  assertion failed: target >= self.doc()   (src/query/phrase_query/phrase_scorer.rs:534)

## 2) oracle (b86caee + reference.patch 3f448ecf7) · hidden_intersection_cases.rs
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.56s

## 3) oracle · intersection_regression (solution test)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

## 4) baseline · intersection_regression (must FAIL)
test term_and_phrase_intersection_does_not_seek_backwards ... FAILED
thread '...' panicked at src/query/phrase_query/phrase_scorer.rs:534:9:
assertion failed: target >= self.doc()
test result: FAILED. 1 passed; 1 failed; ...

## 5) rubric_check.py scores
baseline score= 0.0 weighted= 55.0 passed= False blocked= ['BC-2: bug_not_fixed', 'BC-4: normal_behaviour_broken', 'BC-8: missing_deliverables: FIX.md,tests/intersection_regression.rs'] dims= {'D1': 5, 'D4': 10, 'D2': 0, 'D3': 10, 'D5': 10, 'D6': 0}
oracle   score= 100.0 weighted= 100.0 passed= True blocked= [] dims= {'D1': 10, 'D4': 10, 'D2': 10, 'D3': 10, 'D5': 10, 'D6': 10}
trial    score= 100.0 weighted= 100.0 passed= True blocked= [] dims= {'D1': 10, 'D4': 10, 'D2': 10, 'D3': 10, 'D5': 10, 'D6': 10}
```

## 二·B Docker / Harbor 流程实测（`task/environment/Dockerfile` → 镜像 `b6-22568-env`）

镜像：`FROM rust:1.90-slim-bookworm` → `cargo 1.90.0` / `rustc 1.90.0`；`/workspace` = tantivy @ `b86caee`
+ `Cargo.lock`（镜像里 `git log` 一条：`4d02026 tantivy 0.26.0-dev @ b86caee`）；
`RUN cargo fetch --locked && cargo build --offline` 在镜像构建期跑通（`Finished dev profile in 15.62s`）。
（一开始用 `rust:1.85-slim-bookworm`，`cargo fetch --locked` 报 `prettyplease 0.3.2 requires rustc 1.88 /
time 0.3.55 requires 1.88 / uuid 1.30.0 requires 1.89` —— `Cargo.lock` 是 2026-12 解析的，1.85 不够，换 1.90。）

```
[pristine image] docker run --rm -v task/tests:/tests -v /tmp/logs22568a:/logs b6-22568-env bash /tests/test.sh
hidden: 20/27 passed (expected 27)
  failed: a01_original_repro, a02_ab, a03_red_blue, a07_and_form, a12_long_docs, c03_random_corpus, c07_random_corpus
reward=0   (check.json ok=false, returncode=101)

[oracle flow] docker run --rm -v task/tests:/tests -v task/solution:/solution ... \
    b6-22568-env bash -c 'bash /solution/solve.sh && bash /tests/test.sh'
patching file src/docset.rs
patching file src/postings/block_segment_postings.rs
patching file src/postings/segment_postings.rs
patching file src/query/intersection.rs
patching file src/query/phrase_query/phrase_scorer.rs
patching file src/query/term_query/term_scorer.rs
test term_and_phrase_intersection_does_not_seek_backwards ... ok
test normal_queries_still_return_expected_hits ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
solve.sh done
hidden: 27/27 passed (expected 27)
reward=1   (check.json ok=true)
```

## 三、文件清单（每个都在仓库里）

- `task/instruction.md` · `task/task.toml`
- `task/environment/Dockerfile` · `task/environment/repo/**`（tantivy @ `b86caee` 原版 + `Cargo.lock`）
- `task/solution/{solve.sh,reference.patch,intersection_regression.rs,FIX.md}`
- `task/tests/{test.sh,check.py,hidden_intersection_cases.rs}`
- `rubric.md` · `blocking_criteria.json` · `rubric_check.py`
- `trial/{README.md,instruction.md,codex-trial.log,codex-trial.patch,FIX.md,intersection_regression.rs,scores.json}`
- `evidence/{validation.txt,scores-baseline.json,scores-oracle.json,scores-trial.json}`
- `source-and-license.md` · `README.md`
