---
type: paper
title: "MiniMax Sparse Attention"
authors:
  - "Xunhao Lai"
  - "Weiqi Xu"
  - "Yufeng Yang"
  - "Qiaorui Chen"
  - "Yang Xu"
  - "Lunbin Zeng"
  - "Xiaolong Li"
  - "Haohai Sun"
  - "Haichao Zhu"
  - "Vito Zhang"
  - "Jinkai Hu"
  - "Jiayao Li"
  - "Rui Gao"
  - "Zekun Li"
  - "Songquan Zhu"
  - "Jingkai Zhou"
  - "Pengyu Zhao"
year: 2026
venue: arXiv preprint
arxiv: "2606.13392"
summary: "Introduces MiniMax Sparse Attention (MSA), a blockwise sparse attention that selects the top-k key-value blocks for each query and GQA group with a lightweight index branch, and reports the release of MiniMax-M3."
review: draft
---

## What it shows

- Introduces MSA, a blockwise sparse attention built on grouped-query attention: a lightweight Index Branch scores key-value blocks and selects the top-$k$ blocks for each GQA group, and the Main Branch performs exact block-sparse attention over only the causally visible tokens of the selected blocks (Abstract, Section 3.1).
- Reports that on a 109B-parameter MoE model with native multimodal training, MSA performs on par with GQA while reducing per-token attention compute by $28.4\times$ at 1M context, with $14.2\times$ prefill and $7.6\times$ decoding wall-clock speedups on H800 (Abstract; Section 5.4 gives the $28.4\times$ FLOPs figure).
- Reports that a production-grade natively multimodal model powered by MSA, MiniMax-M3, was publicly released (Abstract).

## Limits

The experiments are run on a 109B-parameter MoE model with 41 layers and a 3T-token budget (Section 5.1); the report gives no number for the released MiniMax-M3. The report does not describe the post-training of the released model.