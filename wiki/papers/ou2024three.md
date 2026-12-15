---
type: paper
title: "Three Quantization Regimes for ReLU Networks"
authors: [Weigutian Ou, Philipp Schenkel, Helmut Bölcskei]
year: 2024
venue:
arxiv: "2405.01952"
doi:
summary: Identifies under-, proper- and over-quantization regimes for deep ReLU networks whose weights take values on a fixed binary grid, proves a depth-precision tradeoff, and shows deep networks have a memory advantage over shallow ones.
review: draft
---

## What it shows

- For 1-Lipschitz functions on $[0,1]$ approximated uniformly by ReLU networks with weights in the fixed-point grid $\mathbb{Q}_{\kappa}^{1}=(-4,4)\cap 2^{-\kappa}\mathbb{Z}$, width at most $m$ and depth at most $L$, the minimax error has three regimes in the precision $\kappa$: exponential decay $2^{-L\kappa}$ when $\kappa$ is small (under-quantization), polynomial decay $(m^{2}L\kappa)^{-1}$ in the proper-quantization regime, and a constant-level band at $(m^{2}L^{2}(\log m+\log L))^{-1}$ when $\kappa$ is large (Theorem 5.1 and Corollary 2.14).
- In the proper-quantization regime the network class is memory-optimal in the sense of the source's Definition 2.3, and for fixed memory and fixed precision deep networks have a larger proper-quantization regime than wide ones (Section 5).
- A depth-precision tradeoff: every network with weights in the finer fixed-point grid of precision $q\kappa$ and digit bound $q a$, width $m$ and depth $L$ can be realized exactly by a network with precision $\kappa$, digit bound $a$, width $16m$ and depth $(q+2)L$ (Proposition 4.1), and this transformation preserves memory optimality (Section 4).
- A quantized network of depth $L$ and width $m$ outputs values on a grid of spacing $2^{-L\kappa-c}$ at inputs on a grid of spacing $2^{-c}$, so its uniform approximation error over the 1-Lipschitz unit ball is at least $\frac12 2^{-L\kappa}$, independent of width (Lemma 2.12 and Proposition 2.13).

> [!notation]
> - $\kappa$ — the number of binary digits after the binary point of each fixed-point weight, the precision; the source writes it `b`.
> - $\mathbb{Q}$ — the fixed-point grid of base-two numbers; the source writes it `Q`.
> - $\mathbb{Z}$ — the integers.
> - $q$ — the factor by which the precision is reduced in the depth-precision tradeoff; the source writes it `k`.
> - $a$ — the number of binary digits before the binary point of the fixed-point grid.
> - $c$ — a non-negative integer exponent of the input grid spacing.

## Limits

- Only the weights are quantized: the activations are computed in exact real arithmetic, and the paper does not round intermediate activations to a fixed number of bits.
- The main theorem is stated on the unit interval for 1-Lipschitz functions bounded by one; the introduction says the results extend readily to Lipschitz functions on $d$-dimensional hypercubes but restricts the exposition to one dimension.
- The positive results are upper bounds from a construction and the negative results are minimax lower bounds; no statement is made about training or about the target class beyond 1-Lipschitz functions.
