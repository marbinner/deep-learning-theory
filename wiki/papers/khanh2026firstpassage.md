---
type: paper
title: "First-Passage Prediction of Grokking Delay: A Calibrated Law under AdamW with Causal Validation"
authors: [Truong Xuan Khanh, Truong Quynh Hoa, Luu Duc Trung, Phan Thanh Duc]
year: 2026
venue: "arXiv preprint"
arxiv: "2605.18845"
summary: Proposes a calibrated first-passage law for AdamW grokking delay using the squared norm at memorisation, and reports held-out prediction errors across hyperparameters, architectures and task sizes.
review: draft
---

## What it shows

> [!notation]
> - $T$ — a training step count, with subscripts mem and grok naming the memorisation and generalisation steps.
> - $V$ — the squared parameter norm, with subscripts mem and star naming the norm at memorisation and the threshold.
> - $\kappa$ — the empirical AdamW correction factor, with subscript LL.

- Treats the delay $T_{\mathrm{grok}}-T_{\mathrm{mem}}$ as the first-passage time for the squared parameter norm $V_t$ to contract from $V_{\mathrm{mem}}$ at memorisation to an architecture-dependent threshold $V_\star$, and writes the law $T_{\mathrm{grok}}-T_{\mathrm{mem}}\approx (2\kappa_{\mathrm{LL}}\eta\lambda)^{-1}\log(V_{\mathrm{mem}}/V_\star)$ with $\kappa_{\mathrm{LL}}$ an empirically measured AdamW correction factor (abstract, Section 3 and Definition 1).
- Calibrates $\kappa_{\mathrm{LL}}=0.252$ and $V_\star=2501$ as medians on the headline hyperparameter cell (modulus 97, learning rate $10^{-3}$, weight decay 1), which contains 10 unique runs: 3 one-layer-transformer modular-addition runs, 4 MLP modular-addition runs and 3 one-layer-transformer modular-multiplication runs, with 9 qualifying for $\kappa_{\mathrm{LL}}$, and predicts delays on 26 held-out hyperparameter runs with MAPE 17.7% over a $41\times$ range, 34 held-out runs including an MLP architecture with MAPE 18.0%, and 46 runs across task scales with MAPE 23.3% (abstract, Section 5.2 and Appendix G.1).
- Reports that the AdamW correction factor differs across architectures (about 0.24 for the one-layer transformer, 0.21 for an MLP, and 0.37 and 0.175 for two two-layer variants), is empirically measured per architecture and is not derived from the AdamW hyperparameters (Sections 5.1, 6.4 and Appendix D).
- Reports causal interventions at memorisation: freezing the norm or removing weight decay yields 0/6 grokking runs against 3/3 baseline runs, with the angular displacement trapped near $12^\circ$ below the estimated threshold near $47^\circ$ (Section 6.5).

## Limits

The prediction is made at $T_{\mathrm{mem}}$, after training accuracy reaches 99%, not from measurements before interpolation, and it requires per-run $V_{\mathrm{mem}}$; the constants calibrated on one cell transfer to an MLP architecture (MAPE 18.0%) and other task scales (23.3%) with larger, structured error, largest at the smallest modulus (67% at $p=53$). The paper says the law is calibrated for algorithmic tasks under AdamW, the clean-SGD propositions do not cover AdamW, and the causal tests have three seeds per condition. Predictions for a new arithmetic task from the calibrated constants have been tested only on algorithmic tasks under AdamW (18.0% across architectures, 23.3% across task scales), with structured error that grows at small modulus.
