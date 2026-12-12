---
type: paper
title: "Gated Delta Networks: Improving Mamba2 with Delta Rule"
authors: [Songlin Yang, Jan Kautz, Ali Hatamizadeh]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2412.06464"
summary: Introduces the gated delta rule, which adds a data-dependent scalar decay to the delta rule of DeltaNet, the Gated DeltaNet layer built from it, and a chunkwise parallel training algorithm.
review: draft
---

## What it shows

- The gated delta rule, Eq. (10): the state matrix is multiplied by a data-dependent scalar decay as well as by the delta-rule transition, which the paper reads as an adaptive weight decay in the test-time stochastic gradient descent that the delta rule implements (Section 3.1).
- A hardware-efficient chunkwise training algorithm for the rule, extending the WY representation of the delta rule to the gated case (Section 3.3 and Appendix A).
- A block that follows Llama's macro architecture with the gated delta rule in place of self-attention, and two hybrids that interleave its layers with sliding-window attention, one of them with Mamba2 layers too (Section 3.4).
- Comparisons of 1.3B models trained under one setup on 100B tokens of FineWeb-Edu (Section 4): language modelling and zero-shot common-sense reasoning (Table 3, which also reports models at 400M parameters), the synthetic S-NIAH retrieval suite (Table 2), real-world recall-intensive tasks (Table 4), length extrapolation up to 20K tokens (Figure 2) and 14 [[LongBench]] tasks (Table 5).

## Limits

- The evidence is empirical: the paper reports no theorem about what the gated delta rule can or cannot store, and the analysis of Section 3.1 is a reading of the rule as the closed-form solution of an online regression objective in the framework of Liu et al. (2024).
- The comparisons are of models the authors trained under one setup, at 1.3B parameters on 100B tokens of FineWeb-Edu (Section 4), with a 400M scale in Table 3 whose training set-up Section 4 does not state (the only 400M training the paper states is the ablation at 15B tokens, Appendix B.2); the improvement over Mamba2 and DeltaNet on the real-world retrieval tasks is smaller than on the synthetic S-NIAH suite (Section 4).
- The two hybrid models interleave Gated DeltaNet layers with sliding-window attention, and one of them with Mamba2 layers; the paper reports their scores apart from those of Gated DeltaNet (Tables 3, 4 and 5).
