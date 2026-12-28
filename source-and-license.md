# 来源与授权（Source and License）

## 素材来源

| 素材 | 来源 | 许可 |
|---|---|---|
| 基线源码（`task/environment/repo/`） | tantivy（quickwit-oss/tantivy）@ commit `b86caeefe26f889592746aef32e79adcb50c26ce`（2026-01-23），<https://github.com/quickwit-oss/tantivy> | MIT（全文见 `task/environment/repo/LICENSE`） |
| `Cargo.lock`（`task/environment/repo/Cargo.lock`） | 用 cargo 对上述源码做依赖解析生成（crates.io 公开依赖），sha256 `0a5254ea57b07189b2f31ea3d6c27c9774170d3a5e3a4b0f7cf0c06ad0c85c37` | 同 tantivy 的依赖树 |
| 参考解补丁（`task/solution/reference.patch`） | 上游修复 **PR #2812**「Bugfix on intersection」（merge commit `3f448ecf79151225ade364f8ce8c5d2c076b4849`，2026-01-27） | MIT（同仓库） |
| 隐藏用例 `task/tests/hidden_intersection_cases.rs`（27 个 `#[test]`） | 本单作者原创（按上游 issue 的最小复现 + 自写参考匹配器算期望计数） | 同本交付 |
| 其余文字（instruction / rubric / FIX.md / trial 记录） | 本单作者原创 | 同本交付 |

tantivy 的版权声明（全文见 `task/environment/repo/LICENSE`）：

> Copyright (c) 2018 by the project authors, as listed in the AUTHORS file.
> ... Permission is hereby granted, free of charge ... to deal in the Software without
> restriction, including without limitation the rights to use, copy, modify, merge, publish,
> distribute, sublicense, and/or sell copies of the Software ...

## 缺陷与上游修复

- 缺陷（上游 issue **#2811**）：`Intersection::advance()`（`src/query/intersection.rs`）
  在候选 doc id 被另一个 scorer 的 `seek_danger` 推前之后，下一轮用 `left.advance()`
  只前进一格，可能回到比 `candidate` 更低的位置 → 对 `right.seek_danger(candidate)`
  传入 `target < right.doc()`，违反 `DocSet` 契约（`src/docset.rs`：
  `target` 必须 ≥ `self.doc()`）→ 触发 `PhraseScorer::seek_danger` 的
  `debug_assert!(target >= self.doc())`，panic：
  `assertion failed: target >= self.doc()`（`src/query/phrase_query/phrase_scorer.rs:534`）。
- 引入：commit `923f0508f291e3dbeeb4db020722436eecb5a596`「seek_exact + cost based
  intersection (#2538)」（2025-12-30）；修复前最后一个提交 = 基线 `b86caee`（2026-01-23）。
- 上游修复：PR **#2812**（merge `3f448ecf7`，2026-01-27）——`Intersection::advance`
  的 candidate 改为从 `left.doc() + 1` 起、只走 `left.seek(candidate)`；`DocSet::seek_danger`
  默认实现返回 `SeekLowerBound(doc)`；`SegmentPostings::seek` 补了块内快路径；
  `load_block` 的 `byte_offset()` 挪到已加载判断之后。
  参考解补丁 `task/solution/reference.patch` = `git diff b86caee 3f448ecf7`（6 个文件，+69/−20）。

## 合规声明

- 无真实生产数据、无凭证、无个人隐私；索引语料全部是 3–6 个英文单词的合成句子。
- 无第三方（付费/受限）素材；全部为 tantivy MIT 代码与本文档作者原创文字。
- 授权覆盖 AI 模型训练与评测，并允许改写加工（MIT）。
- 环境为 `rust:1.90-slim-bookworm` + build-essential/git/patch/python3（Docker 镜像
  构建时安装）；依赖由 `Cargo.lock` 固定并在镜像构建期 `cargo fetch --locked` 下载；
  运行期无网络（`task.toml` 的 `network_mode = "no-network"`）。
  （`Cargo.lock` 里的 prettyplease 0.3.2 / time 0.3.55 / uuid 1.30.0 要求 rustc ≥ 1.89，
  所以镜像用 1.90 而不是 tantivy 自己声明的 MSRV 1.85。）
