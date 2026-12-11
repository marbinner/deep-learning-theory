---
type: paper
title: "mHC: Manifold-Constrained Hyper-Connections"
authors:
  - "Zhenda Xie"
  - "Yixuan Wei"
  - "Huanqi Cao"
  - "Chenggang Zhao"
  - "Chengqi Deng"
  - "Jiashi Li"
  - "Damai Dai"
  - "Huazuo Gao"
  - "Jiang Chang"
  - "Kuai Yu"
  - "Liang Zhao"
  - "Shangyan Zhou"
  - "Zhean Xu"
  - "Zhengyan Zhang"
  - "Wangding Zeng"
  - "Shengding Hu"
  - "Yuqing Wang"
  - "Jingyang Yuan"
  - "Lean Wang"
  - "Wenfeng Liang"
year: 2025
venue: arXiv preprint
arxiv: "2512.24880"
summary: "Introduces manifold-constrained hyper-connections, which project the residual mixing matrix of hyper-connections onto the doubly stochastic matrices, and reports stable language-model pretraining with them."
review: draft
---

## What it shows

- Proposes manifold-constrained hyper-connections (mHC), which keep the multi-stream residual stream of hyper-connections but project the residual mapping onto the Birkhoff polytope of doubly stochastic matrices with the Sinkhorn-Knopp algorithm, and constrain the input and output mappings to be non-negative (Sections 4.1 and 4.2).
- Gives three properties of the constraint: the spectral norm of a doubly stochastic matrix is at most one, so the residual mapping is non-expansive; the set is closed under multiplication, so the composite mapping over any depth is doubly stochastic; and the Birkhoff polytope is the convex hull of the permutation matrices (Section 4.1).
- Reports that unconstrained hyper-connections become unstable in large-scale pretraining, with a composite mapping whose maximum gain reaches about 3000, and that mHC keeps it near 1.6 while lowering the final loss by 0.021 against the baseline in a 27B mixture-of-experts model (Sections 3.1, 5.2 and 5.4).
- Reports that mHC improves over the baseline on eight downstream benchmarks, surpasses hyper-connections on most of them, and holds its advantage from 3B to 27B parameters (Sections 5.2 and 5.3).
- Reports that with kernel fusion, recomputation and a modified DualPipe schedule the training overhead of mHC at an expansion rate of 4 is 6.7% (Sections 4.3 and 5).

## Limits

The experiments are in-house pretraining runs of one family of mixture-of-experts models: a 3B, a 9B and a 27B model trained on data proportional to their parameters, and a separate 3B model on a fixed corpus of 1 trillion tokens. The 27B model is compared against both a baseline and hyper-connections, in its training curves, its eight downstream benchmarks and its propagation analysis; the 3B and 9B models are compared against the baseline only, in the compute scaling curve, and the token scaling curve follows the 3B model. The paper reports no repeated runs or confidence intervals for them. The Sinkhorn-Knopp iteration is stopped after 20 steps, so the residual mapping is only approximately doubly stochastic, and the paper measures the remaining deviation (Section 5.4). It studies language-model pretraining only.
