---
type: paper
title: "Beyond Chinchilla-Optimal: Accounting for Inference in Language Model Scaling Laws"
authors: [Nikhil Sardana, Jacob Portes, Sasha Doubov, Jonathan Frankle]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning (ICML 2024), PMLR 235"
arxiv: "2401.00448"
summary: Modifies the Chinchilla scaling laws to minimize training and inference compute together, and finds that large inference demand makes smaller models trained on more tokens optimal; validates with 47 models up to 10,000 tokens per parameter.
review: draft
---

## What it shows

- A modification of the Chinchilla scaling laws that minimizes training plus inference FLOPs at a fixed pretraining loss and a fixed inference demand, with the standard approximation of $6p$ FLOPs per training token and $2p$ per inference token, where $p$ is the parameter count (Section 2, Eq. (3)); a theorem of Appendix A says that with the third Chinchilla law no general analytic solution exists, so the optimum is computed numerically.
- That as inference demand grows, the compute-optimal allocation moves towards smaller models trained on more tokens: for a 7B-Chinchilla-quality model with an inference demand of $10^{11}$ tokens the optimum is a 6B model on 1.18 times the data, and for a 30B-Chinchilla-quality model with $10^{13}$ inference tokens it is a 13.6B model on 2.84 times the data, saving 28 per cent of total FLOPs (Section 2, Figure 2).
- That the loss of Transformer language models continues to fall, and the average downstream score of an evaluation Gauntlet continues to improve, as the tokens per parameter grow to extreme values, with no evidence of a saturation point in the range tested: 47 MPT-architecture models from 150M to 6B parameters, trained on 10 to 10,000 tokens per parameter in a single epoch (Sections 3 and 4).
- That the Chinchilla parametric fitting procedure, fitted only on runs of at most 100 tokens per parameter, overestimates the impact of additional tokens at extreme ratios: fits on successively larger subsets of the paper's own runs give flatter scaling curves, and none of them fits the 150M long-ratio runs well (Section 5, Table 1).
- A real-world cost model with separate model FLOPs utilization for training, inference input and inference output, and separate cost per FLOP for training and inference; at typical settings a Chinchilla-style 70B model serving 2T inference tokens costs 36 per cent more than the cost-optimal model, although it needs only 1.3 per cent more FLOPs (Section 6, Eq. (6), Figure 6).

## Limits

- The analysis assumes that, conditioned on pretraining loss, inference demand is independent of model size and can be estimated before training (Section 2); the paper notes that in practice smaller models of equivalent quality may see more demand because of lower latency.
- The compute-optimal analysis counts FLOPs only: the cost analysis of Section 6 assumes that utilization and cost per FLOP do not depend on model size, configuration or sequence length, and leaves latency aside.
- The validation runs are at most 6 billion parameters and 10,000 tokens per parameter, one architecture family (MPT), one corpus of general web text and code, and one epoch with no data repetition (Sections 3 and 5); the paper says that further experiments are needed beyond 10,000 tokens per parameter.
- The fitted coefficients of the Chinchilla law are those of [[hoffmann2022training]] and are not expected to transfer: the paper's own data and architecture differ from that paper's (Section 5).
- An earlier version of this work (Sardana & Frankle, 2023) circulated without the inference-demand optimization and the 47-model validation; the paper notes several papers published since (Section 7).
