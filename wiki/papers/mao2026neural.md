---
type: paper
title: "Do Neural Networks Really Beat the Curse of Dimensionality? A Bit-Complexity View"
authors: [Tong Mao, Jinchao Xu]
year: 2026
venue:
arxiv: "2608.01357"
doi:
summary: Measures approximation in binary bits through metric entropy and shows that deep ReLU superconvergence on Sobolev spaces is a parameter-rate phenomenon whose reconstruction sensitivity raises the bit cost.
review: draft
---

## What it shows

- The minimal uniform approximation error achievable by an encoding of a compact function class into a fixed number of binary bits equals its dyadic metric entropy (Proposition 2), which gives a scheme-independent lower bound for any method that stores that many bits.
- For linearized shallow networks of order $q$ on $L_2$ Sobolev spaces of order $s=(d+2q+1)/2$, the bit-based approximation rate is $(N_{\mathrm{bits}}/\log N_{\mathrm{bits}})^{-1/2-(2q+1)/(2d)}$ with a matching lower bound $N_{\mathrm{bits}}^{-1/2-(2q+1)/(2d)}$ (Theorem 8 and Corollary 6).
- Deep ReLU networks with width $m=d3^{d+3}$, depth $L$, and parameter bound $M=2^{C_{4}L}$ approximate functions in the unit ball of an $L_2$ Sobolev space of order $s$ on the cube at the parameter rate $p^{-2s/d}$ (Theorem 10), but the reconstruction map has Lipschitz constant growing as $(L+1)(m+1)^{L+1}M^{L+1}$ (Lemma 1), so the precision $\tau$ needed per parameter grows as $p^{2}$ and the bit-based upper bound is $N_{\mathrm{bits}}^{-2s/(3d)}$ against the metric-entropy lower bound $N_{\mathrm{bits}}^{-s/d}$ (Corollary 8).
- The paper concludes that the parameter-based superconvergence of deep networks is offset by the bit cost of stable finite-precision representation, and that bit-based rates are governed by the metric entropy of the target class (Section 6).

> [!notation]
> - $q$ — the order of the linearized shallow network; the source writes it `k`.
> - $s$ — the order of the $L_2$ Sobolev space; the source writes it `r`.
> - $N_{\mathrm{bits}}$ — the total number of binary bits used to encode the approximant; the source writes it `N_b`.
> - $M$ — the bound on the parameters of the deep network.
> - $C_{4}$ — the constant depending on the dimension in the parameter bound; the source writes it `C_4`.
> - $\tau$ — the number of binary bits used per parameter; the source writes it `\tau`.

## Limits

- The finite-precision model quantizes parameters (weights and biases) in binary; the network evaluates layers with exact arithmetic and does not quantize intermediate activations.
- The deep-network bit upper bound $N_{\mathrm{bits}}^{-2s/(3d)}$ is not shown to be sharp: Remark 2 says the parameter bound $M=2^{C_{4}L}$ is sufficient and not necessarily sharp, and a more refined architecture might improve the rate.
- The paper proves no depth separation for smooth targets under rounding of activations; its deep upper bound retains a gap to the Sobolev metric-entropy lower bound.
