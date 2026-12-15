---
type: paper
title: "Attention-based representations for multi-task computation"
authors: [Daniel Hsu, Mingyue Xu]
year: 2026
venue: "arXiv"
arxiv: "2608.04243"
summary: 'Bounds the heads of a multi-head attention layer read by linear or polynomial-threshold predictors: a degree-D readout of J heads computing a threshold-degree-tau function needs D times J at least tau, exact for symmetric functions.'
review: draft
---

## What it shows

> [!notation]
> - $M$ — the number of distinct values in the min/max scenario; the source writes it `M`.
> - $J$ — the number of heads of the layer; the source writes it `H`, which this wiki gives to the Hessian.
> - $D$ — the degree of the polynomial threshold readout; the source writes it `D`.
> - $\tau$ — the threshold degree of the Boolean function being computed; the source writes it `T`, which this wiki gives to the number of loops of a looped transformer.
> - $v_d$ — the dimension of the value vectors; the source writes it `d`, which this wiki gives to the input dimension.
> - $p_{\mathrm{bits}}$ — the precision level of the value vectors, in bits; the source writes it `p`, which this wiki gives to the number of trainable parameters.
> - $\rho_{\max}$ — the bound on the Euclidean norm of the value vectors; the source writes it `\ell`, which this wiki gives to the loss on one example.

The number of input tokens (or bits, in the Boolean scenario) is the source's `n`, which this wiki gives to the number of training examples.

- Setting: standard softmax attention with a single query vector (a `[CLS]` token) presented alongside the input; a $J$-head layer is the sum of the outputs of $J$ heads; the predictors are unambiguous linear classifiers or polynomial threshold functions; the dimension and bit precision of value vectors are unrestricted (Section 2).
- Theorem 1: if a multi-head attention layer with value dimension $v_d$, precision level $p_{\mathrm{bits}}$ and norm bound $\rho_{\max}$ feeds linear classifiers that compute both the minimum and the maximum of a list of $M$ values, then $v_d(1+p_{\mathrm{bits}}+\log_{2}\rho_{\max})$ is at least the minimum of $\lfloor 1+\sqrt{M-1}\rfloor$ and half the source's list length, rounded down — with one head at least one of $v_d$, $p_{\mathrm{bits}}$, $\log_2\rho_{\max}$ must grow like the square root of the smaller of $\sqrt{M}$ and the list length, while two heads suffice with exponentially smaller resources (Appendix A).
- Theorem 2: if a degree-$D$ polynomial threshold function of the sum of $J$ attention heads' outputs sign-represents a Boolean function of threshold degree $\tau$, then $D\times J\geq \tau$; the bound restricts neither dimension nor precision.
- Corollary 1: the $n$-bit XOR (parity) function of the source has threshold degree $n$, so in this setting computing it needs $D\times J\geq n$; at degree $D=1$, $J\geq n$ heads.
- Theorem 3 (matching construction): for every symmetric Boolean function of threshold degree $\tau$ and every $D,J$ with $D\cdot J\geq \tau$, there are $J$ heads with value dimension $v_d\leq\min\{D,2\max\{1,\lceil\log_{2}J\rceil\}+2\}$ and a degree-$D$ polynomial computing the function — the lower bound is exact for symmetric functions.
- Discussion: the heads amplify the threshold degree, and a large value dimension cannot compensate for too few heads; whether the construction's dimension $O(\min\{D,\log J\})$ is necessary is left open.

## Limits

- Theorem 1 covers only linear classifiers after the layer; extension to nonlinear predictors is unclear, and the paper's Appendix D covers some Lipschitz families by other techniques.
- The results concern plain softmax attention without positional embeddings or layer normalization, and a single query token; the joint role of multiple heads and layers is named as future work.
- The exact characterization is for symmetric functions; for general Boolean functions whether the construction's dimension can go below $O(\min\{D,\log J\})$ for intermediate degrees is open.
- Nothing is said about training: the bounds are on what some weights compute.
