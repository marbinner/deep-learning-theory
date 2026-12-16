---
type: paper
title: "The Norm-Separation Delay Law of Grokking: A First-Principles Theory of Delayed Generalization"
authors: [Truong Xuan Khanh, Truong Quynh Hoa, Luu Duc Trung, Phan Thanh Duc]
year: 2026
venue: "arXiv preprint"
arxiv: "2603.13331"
summary: Argues that the grokking delay is set by the logarithm of the norm ratio divided by the contraction rate, and proposes a three-input predictor evaluated on modular arithmetic seeds.
review: draft
---

## What it shows

> [!notation]
> - $r$ — Pearson's correlation coefficient.
> - $V$ — the squared parameter norm, with subscripts mem, final and post naming the stage.
> - $T$ — a training step count, with subscripts mem and grok naming the memorisation and generalisation steps.
> - $\gamma$ — the effective contraction rate of the squared norm, with subscript eff.

- States a norm-separation delay law under regularized first-order optimisation: the escape time from a high-norm memorisation solution to a lower-norm solution scales as the logarithm of $\lVert\theta_{\mathrm{mem}}\rVert^2/\lVert\theta_{\mathrm{post}}\rVert^2$ divided by the effective contraction rate, with norm separation as a necessary condition (Theorems 3.2, 3.6 and 3.8; abstract).
- Reports 293 training runs on modular addition, modular multiplication and sparse parity with inverse scaling of the delay in weight decay ($R^2=0.97$) and learning rate ($R^2=0.92$), a correlation of $r=0.91$ with the log norm ratio, and no grokking delay in 15 sparse-parity runs with $V_{\mathrm{final}}>V_{\mathrm{mem}}$ (abstract and Section 4).
- Proposes a practical predictor at memorisation time: detect $T_{\mathrm{mem}}$ at training accuracy 99%, measure $V_{\mathrm{mem}}$, fit an exponential to the norm over the next 50–100 steps for an effective rate and a post-grokking norm floor, and predict the delay from their logarithm (Algorithm 1, Section 5.4).
- Evaluates that predictor on 60 seeds of modular addition at modulus 97, learning rate $10^{-3}$, weight decay 1 and AdamW, reporting mean absolute error 34.6% (bootstrap 95% interval 30.0–39.4%) and overestimation in 57 of 60 seeds (Section 5.4).

## Limits

The main theorem and matching lower bound are proved under the SGD assumptions of Theorem 3.2, while Proposition 3.3 and Remark 3.4 extend the delay law's structural form to AdamW under a per-parameter second-moment bound, with $\gamma_{\mathrm{eff}}\geq\eta\lambda$; the paper estimates the AdamW amplification factor empirically as about 1.41. Its assumptions include local linearity, bounded logits and an interpolation manifold. The predictor is evaluated at one modulus, one architecture and one hyperparameter setting, requires 50–100 steps after $T_{\mathrm{mem}}$ to fit the trajectory, and the authors say the post-grokking norm estimate may need a pilot run on a new task. It predicts after memorisation, at training accuracy above 99%, not from measurements taken before it.
