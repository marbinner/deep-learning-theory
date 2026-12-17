---
type: paper
title: "Rigorous Implications of the Low-Degree Heuristic"
authors: [Jun-Ting Hsieh, Daniel M. Kane, Pravesh K. Kothari, Jerry Li, Sidhanth Mohanty, Stefan Tiegel]
year: 2026
venue: "arXiv preprint"
arxiv: "2601.05850"
summary: "Proves that for permutation-invariant planted distributions, small low-degree likelihood ratio rules out every distinguisher in the vector case and symmetric-polynomial and constant-size subgraph tests in the Gaussian matrix case."
review: draft
---

## What it shows

The paper asks what a vanishing low-degree likelihood ratio formally implies, and gives the strongest answers in three settings (Conjecture 1.1 there is the low-degree hypothesis of Hopkins, restated in the language of the degree-$D$ advantage $\chi^2_D$; the source writes the null as `N`, the planted distribution as `P` and the noise operators as `T` and `OU`; this note writes $\nu$ and $\mu$ for the two distributions, as in [[Low-degree likelihood ratio]], and keeps the source's operators).

> [!notation]
> - $\nu$ — the null distribution; the source writes it `N`.
> - $\mu$ — the planted distribution; the source writes it `P`.
> - $M$ — the size of the observation vector or matrix; the source writes it `n`.
> - $\mathrm{Ber}(\gamma)$ — the Bernoulli distribution with parameter $\gamma$; the source writes it `\mathrm{Ber}(\gamma)`.
> - $C_\gamma$ — a large universal constant depending only on $\gamma$.
> - $\chi^2_D$ — the square of the degree-$D$ advantage, the degree-$D$ truncation of the [[Chi-squared divergence]] of the planted from the null distribution.
> - $\delta$ — the bound on $\chi^2_D$.
> - $D$ — the degree of the low-degree likelihood ratio.
> - $\varepsilon$ — the noise rate of the noise operator.
> - $\gamma$ — the parameter of the Bernoulli null in the Boolean vector case.
> - $c$ — a constant; in the second result it is large.
> - $T_\varepsilon$ — the resampling noise operator of [[Resampling noise operator]].
> - $\mathrm{OU}_\varepsilon$ — the Ornstein–Uhlenbeck noise operator: rescale and add an independent standard Gaussian.

- Vector-valued Boolean case: if $\nu$ is the Bernoulli product null with parameter $\gamma$ and $\mu$ is an $S_M$-symmetric distribution over $\{\pm1\}^M$ with $\chi^2_D(\mu\,\Vert\,\nu)\le\delta$ for a degree $D$ at least a constant depending only on $\gamma$ divided by $\varepsilon$ times $\log M$, then the distributions themselves are close in total variation: $d_{\mathrm{TV}}(\nu,T_\varepsilon\mu)\le O_\gamma(\delta/\varepsilon^2 + 1/(\sqrt{M}\varepsilon^2))$ (Theorem 1.1). No algorithm of any running time can distinguish the resampled planted distribution from the null in this case: the two distributions are statistically indistinguishable, which the source calls the strongest possible guarantee and stronger than any statement about low-degree tests.
- Gaussian vector case: with $\nu$ the standard Gaussian, if $\chi^2_D(\mu\,\Vert\,\nu)=\delta$ then the joint law of symmetric polynomials of degree at most $k$ satisfies $d_{\mathrm{TV}}\le\delta^{\Omega(1)}k^{k/2}+M^{-1/2}$ for $D\ge(c/\varepsilon^2)k^2\log M$ and $k\le\varepsilon\log M/(c\log\log M)$ for a large constant $c$ (Theorem 1.2, formal version Theorem 5.1): no test based on symmetric polynomials can distinguish the resampled planted distribution from the null in this range.
- Gaussian matrix case: with $\nu$ the distribution of a symmetric Gaussian matrix and $\chi^2_D(\mu\,\Vert\,\nu)\le\delta$ for $D\ge\log M\cdot\log\log M$, the signed count of any constant-sized connected subgraph satisfies $d_{\mathrm{TV}}\le O(\delta^{c\varepsilon^2}+M^{-c\varepsilon^2})$ for a sufficiently small constant $c>0$ (Theorem 1.3; its formal version Theorem 6.1 adds a `polylog(M)/sqrt(M)` term): no constant-size subgraph statistic can distinguish.

## Limits

- The Gaussian results rule out only the specific test classes: symmetric polynomials in the vector case, and constant-size subgraph counts in the matrix case. The source states that to preclude state-of-the-art spectral methods a version for subgraphs of $O(\log M)$ vertices is needed, and calls that a first step (Remark 1.3).
- The full indistinguishability of the distributions themselves is proved only in the Boolean vector case; the source believes the tensor case of that strong statement is likely false (Section 1).
- The degree ranges are limited: in the Boolean vector case $D\ge (C_\gamma/\varepsilon)\log M$; in the Gaussian vector case $D\ge (C/\varepsilon^2)k^2\log M$ by Theorem 1.2 and $D\ge Ck^2\log k\log(1/\varepsilon)/\varepsilon$ by its formal version Theorem 5.1, which also needs $k\le\varepsilon\log M/(C\log\log M)$; and the subgraph result needs $D\ge\log M\cdot\log\log M$, not a polylogarithmic degree.