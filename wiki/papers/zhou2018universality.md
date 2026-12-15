---
type: paper
title: "Universality of Deep Convolutional Neural Networks"
authors: [Ding-Xuan Zhou]
year: 2020
arxiv: "1805.10769"
venue: "Applied and Computational Harmonic Analysis 48 (2020), 787-794"
summary: "A purely convolutional network of convolutions with linearly growing widths and ReLU is universal in depth: it approximates every continuous function on a compact set as the depth grows, with a parameter count linear in the depth."
review: draft
---

> [!notation]
> - $s$ — the filter size of the convolutional masks, an integer with $2 \le s \le d$.
> - $J$ — the depth of the network: the number of convolutional iterations, with the readout linear in the final-layer features.
> - $F$ — a function of the Sobolev space $H^r(\mathbb{R}^d)$ of which the target is the restriction to the domain.
> - $c$ — an absolute constant of the source's bounds.
> - $r$ — the integer index of the Sobolev space, with $r > 2 + d/2$.
> - $\tau$ — the parameter that trades filter length against depth in the choice $s = \lceil 1 + d^\tau/2 \rceil$.

## What it shows

- The network: ReLU activations and convolutional filter masks of fixed length $s$, with widths growing linearly, $d_j = d + js$, because the convolution matrix of the source has $s$ more rows than columns; the total number of free parameters is $(5s+2)J + 2d - 2s - 1$ for depth $J$ (Section 1).
- Universality: for any compact set and any continuous target on it, there are filter masks, biases and a function of the hypothesis space of depth $J$ whose uniform error tends to zero as $J \to \infty$ (Theorem A). The hypothesis space is the linear span of the final-layer features, so the readout is fitted, not learned by the convolution.
- A rate for Sobolev targets: for $J \ge 2d/(s-1)$ and a target that is the restriction of a function of the Sobolev space $H^r(\mathbb{R}^d)$ with integer index $r > 2 + d/2$, the uniform error is at most $c \lVert F \rVert \sqrt{\log J}\, J^{-1/2 - 1/d}$ (Theorem B). The proof factors a stacked direction vector into convolutions of short filters (Theorem C, a convolutional factorization through polynomial factorization of the filter symbols).
- The dimension enters only through the filter length: with $s = \lceil 1 + d^\tau/2 \rceil$ and $J$ of order $L\, d^{1-\tau}$, the widths stay bounded by $12Ld$ and the parameter count by $(73L+2)d$; taking $L = 1$, $\tau = 1/2$ gives relative error at most $\tfrac{c}{2} d^{-1/4}\sqrt{\log(5\sqrt{d})}$ with a network of depth $\lceil 4\sqrt{d} \rceil$ and at most $75d$ free parameters, which decreases as the dimension grows. The paper says this dimension independence does not exist for fully connected networks in the literature it compares with (Section 1).

## Limits

- The results are about the existence of weights: they say that a setting of the filters, biases and readout approximates the target, and say nothing about training finding one. The hypotheses are purely convolutional with a fitted linear readout; pooling and fully connected layers are left out on purpose (its Discussion, before its Methods and proofs).
- The rate of Theorem B needs an integer Sobolev index $r > 2 + d/2$ and the domain inside $[-1,1]^d$; the paper notes that for uniform approximation only spaces embedded in the continuous functions, $r > d/2$, are available, and that it requires $r > d/2 + 2$ for the rate (Section "Methods").
- The comparison with shallow networks is made at one smoothness level, $r = \lceil (d+1)/2 + 2 \rceil$ with $d/r \approx 2$, and the shallow-network constants are said to depend on the dimension and "might be very large"; the paper does not prove a matching lower bound for convolutional networks.
- The version read is the arXiv preprint of July 2018 (arXiv:1805.10769, latest version 2018-07-20); the published version is Applied and Computational Harmonic Analysis 48 (2020) 787-794, DOI 10.1016/j.acha.2019.06.004.
