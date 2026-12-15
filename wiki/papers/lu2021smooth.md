---
type: paper
title: "Deep Network Approximation for Smooth Functions"
authors: ["Jianfeng Lu", "Zuowei Shen", "Haizhao Yang", "Shijun Zhang"]
year: 2021
venue: "SIAM Journal on Mathematical Analysis 53(5), 5465–5506"
arxiv: "2001.03040"
doi: "10.1137/20M134695X"
summary: Proves that a ReLU network of width of order N log N and depth of order L log L approximates a smooth target on the unit cube with uniform error of order N to the minus 2s over d times L to the minus 2s over d.
review: draft
---

> [!notation]
> - $s$ — the smoothness index of the target: the number of bounded derivatives the target has on the cube, an integer in the source's Theorem 1.1.
> - $N$ — the width parameter of the approximation: the network of Theorem 1.1 has width of order $N \log N$.
> - $C$ — a constant that depends only on the smoothness and the dimension; the source writes three of them, with subscripts one, two and three.

## What it shows

- A non-asymptotic approximation bound that holds for every width and depth at once: for a target in $C^{s}([0,1]^{d})$ with integer smoothness $s$, a ReLU feed-forward network of width of order $N \log N$ and depth of order $L \log L$ reaches uniform error at most $C$ times the $C^{s}$ norm of the target times $N^{-2s/d}L^{-2s/d}$ (Theorem 1.1). The statement is [[A deep ReLU network of width of order N log N and depth of order L log L approximates a smooth target at the product rate]].
- The construction behind it: multivariate polynomials are approximated by deep ReLU networks of width of order $N$ and depth of order $L$ with error of order $N^{-L}$, and local Taylor expansions convert a smooth target into polynomials on grid cells (Section 1, Section 2).
- The bound is nearly optimal for the unit ball of $C^{s}([0,1]^{d})$: the paper discusses tightness in Section 2.3, and the logarithmic factors in width and depth can be reduced only by weakening the approximation error.

## Limits

- No constraint is imposed on the weights: the paper's networks have unrestricted weights, so nothing in it says what happens to the rate under a bound on the size of the weights or on the Lipschitz constant. The paper does not study adversarial robustness or perturbation stability.
- The smoothness is integer, $s\in\mathbb{N}^{+}$, and the domain is the unit cube; the target class is $C^{s}$, not a composition class, so the bound says nothing about targets built as compositions of lower-dimensional maps.
- The prefactor of the rate is much larger than $d^{d}$ when $s\ge d$ (the source remarks this after Theorem 1.1), so the bound is asymptotic in $N$ and $L$ only.