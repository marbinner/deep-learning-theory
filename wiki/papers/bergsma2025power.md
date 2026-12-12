---
type: paper
title: "Power Lines: Scaling Laws for Weight Decay and Batch Size in LLM Pre-training"
authors:
  - Shane Bergsma
  - Nolan Dey
  - Gurpreet Gosal
  - Gavia Gray
  - Daria Soboleva
  - Joel Hestness
year: 2025
venue: "The Thirty-ninth Annual Conference on Neural Information Processing Systems (NeurIPS) 2025"
arxiv: "2505.13738"
summary: "Fits scaling laws for the AdamW timescale, the optimal weight decay and the optimal and critical batch sizes of LLM pre-training, and finds that both batch sizes follow power laws in the number of training tokens."
review: draft
---

> [!notation]
> - $B_{\mathrm{opt}}$ — the batch size that reaches the lowest loss at a given model size and data size, in the source's notation `B_opt`.
> - $B_{\mathrm{crit}}$ — the critical batch size of the source, its Definition 3.1: the ratio $D_{\min}/S_{\min}$ of the fit of the hyperbolic examples-steps tradeoff (Eq. 5), in the source's notation `B_crit`.
> - $N$ — the model size of the source, in parameters; the wiki reserves $p$ for the number of trainable parameters.
> - $D$ — the number of training tokens of the source; the wiki reserves $n$ for the number of training examples.
> - $\tau$ — the AdamW timescale of the source, $B/(\eta\lambda D)$.
> - $C$ — the compute budget of the source in FLOPs; $\hat{C}$ the fixed budget of its Section 4.

## What it shows

- With weight decay tuned at every batch size, the optimal AdamW timescale $\tau = B/(\eta\lambda D)$ obeys a power law in the tokens-per-parameter ratio $D/N$ (Eq. 3, $R^2 = 0.975$), which predicts the optimal weight decay $\lambda_{\mathrm{opt}}$ for any model size, data size and batch size; tuning $\lambda$ beat tuning $\eta$ in 6 of 8 comparisons on a 610M model (Section 2, Table 1).
- The critical batch size is measured without assumptions about the learning-rate schedule or the optimizer: for each batch size a power law of the loss in the tokens is fitted, the tokens needed to reach a target loss are read off it, and the pairs of tokens and steps are fitted to the hyperbolic tradeoff of [[mccandlish2018empirical]], giving $B_{\mathrm{crit}} = D_{\min}/S_{\min}$ (Section 3.2, Definition 3.1).
- Across model sizes from 111M to 2.1B and tokens-per-parameter ratios from 20 to 1280, both $B_{\mathrm{opt}}$ and $B_{\mathrm{crit}}$ fit power laws in the number of training tokens $D$ (exponents $0.367$ to $0.391$ and $0.491$ to $0.526$ at the 10th and 90th percentiles), independent of the model size; the exponent of [[zhang2024does]]'s fit ($0.47$) is close to the exponent of the same law converted to this paper's scale ($0.462$), though the two setups differ (Section 3.3, Appendix D.3).
- The extra data a larger batch needs is $D = D_{\min}(1 + B/B_{\mathrm{crit}})$ (Eq. 6), which turns the choice of $N$, $D$ and $B$ into a Pareto problem between training time and compute: at a fixed FLOPs budget, time is minimized by maximizing $B(N, D_{\min}) = (\hat{C}/C(N,D_{\min}) - 1) B_{\mathrm{crit}}(D_{\min})$ (Eq. 10), and overtrained models are FLOP-optimal at certain time budgets, so that small overtrained models can dominate larger compute-optimal ones when both train with a large batch (Section 4.3).

## Limits

- The laws are fits over the scales measured — models from 111M to 3.3B parameters on SlimPajama, tokens-per-parameter ratios from 20 to 1280, all runs on Cerebras CS-3 systems — and the paper itself notes that an inaccurate $B_{\mathrm{crit}}$ fit distorts the predicted time-compute frontier (Section 4.3).
- The measurement of $B_{\mathrm{crit}}$ interpolates the tokens needed for a target loss from fitted power laws rather than training every batch size to that loss, and the fits are worse at very small batch sizes, where smaller batches are not monotonically more efficient (Section 3.3).
- The study varies weight decay with batch size; fixing $\lambda$, as much prior work does, systematically distorts the fitted $B_{\mathrm{opt}}$ and $B_{\mathrm{crit}}$ exponents (Appendix F.5, as the paper summarizes in Section 3.3).