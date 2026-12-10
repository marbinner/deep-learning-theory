---
type: result
summary: 'With a polynomial interaction $F(x) = x^r$, a dense associative memory of $N$ binary neurons stores of order $N^{r-1}$ patterns when small errors are tolerated, and $N^{r-1}/(c_r \log N)$ patterns when a fixed pattern is a fixed point.'
rigor: proved
kind: theorem
provenance: published
source: "[[demircigil2017model]]"
locator: "Theorem 1.2"
assumes: ["[[Patterns uniformly random binary]]", "[[Asynchronous sign updates]]"]
independent-of: [target, initialization, objective]
models: ["[[Hopfield network]]"]
review: draft
---

Let a generalized Hopfield network of $N$ binary neurons store $M$ patterns drawn uniformly at random from $\{-1, +1\}^N$, with the interaction function $F(x) = x^r$ and the $r$-body dynamics $\widehat{T}$ of Eq. (2) of [[demircigil2017model]]. Then:

1. If small errors in the retrieval are tolerated, one can store up to $M = \alpha_r N^{r-1}$ patterns, for a constant $\alpha_r$ that depends on $r$.
2. If a fixed pattern must be a fixed point of the dynamics with probability converging to one, one can store $M = \frac{N^{r-1}}{c_r \log N}$ patterns for any constant $c_r > 2\,(2r-3)!!$.

The first part was proved for the related model in earlier work; the second is proved in [[demircigil2017model]] with the constants $c_r$ computed, for the $r$-body dynamics $\widehat{T}$ of Eq. (2) of that paper. For the dynamics of Eq. (1) with the interaction $F(x) = x^r$, the figures are Krotov & Hopfield's assertion — Theorem 1.1 of [[demircigil2017model]], whose proof that paper calls "rather involved" and does not give.

> [!notation]
> - $N$ — the number of neurons of the generalized Hopfield network.
> - $M$ — the number of stored patterns of the generalized Hopfield network.
> - $F$ — the interaction function of the energy of the generalized Hopfield network: here the polynomial $F(x) = x^r$.
> - $r$ — the degree of the polynomial interaction $F(x) = x^r$ of the generalized Hopfield network. The source writes `n`.
> - $\alpha_r$ — the constant of the storage capacity when small retrieval errors are tolerated: $M = \alpha_r N^{r-1}$ patterns.
> - $c_r$ — the constant of the storage capacity when a fixed pattern must be a fixed point: $M = N^{r-1}/(c_r \log N)$ patterns for $c_r > 2(2r-3)!!$.
> - $\xi^\mu$ — stored pattern $\mu$ of the generalized Hopfield network: a vector in $\{-1, +1\}^N$.
> - $\mu$ — an index over the stored patterns.
> - $J$ — the coupling of the generalized Hopfield network: the $r$-way product of the stored patterns that weights the $r-1$ other units in the update, $J_{i, j_1 \ldots j_{r-1}} = \frac{1}{N^{r-1}} \sum_\mu \xi^\mu_i \xi^\mu_{j_1} \cdots \xi^\mu_{j_{r-1}}$.
> - $\widehat{T}$ — the $r$-body dynamics of [[demircigil2017model]], Eq. (2): a generalization of the asynchronous update whose argument of the sign is a sum over $r-1$ other units weighted by the $r$-way couplings $J_{i, j_1 \ldots j_{r-1}}$.

```quote
In the generalized Hopfield model with dynamics $\widehat{T}$ defined in (2) and (3) one can store up to $M=\alpha_{n}N^{n-1}$ patterns, if small errors in the retrieval are tolerated. [...] In the same model, one can store $M=\frac{N^{n-1}}{c_{n}\log N}$ patterns for $c_{n}>2\,(2n-3)!!$, if one wants a fixed pattern to be a fixed point of the dynamics $\widehat{T}$ with a probability converging to 1.
```

## Proof

In [[demircigil2017model]], Theorem 1.2, proved in Section 2: part 1 follows from earlier work on the related model, and part 2 is proved there with the constants $c_r$ computed, by a concentration bound on the energy difference between the stored state and a state with one unit flipped.

## Remarks

- [[krotov2016dense]] first proposed these capacity figures, Eqs. (5) and (6) of that paper, by a stability computation in which the noise of the overlaps is treated as Gaussian; [[demircigil2017model]] record them as Krotov & Hopfield's assertion (their Theorem 1.1) and prove the second figure for the $r$-body dynamics (their Theorem 1.2).
- The figures hold for the polynomial interaction $F(x) = x^r$; the case $r = 2$ is the classical Hopfield network, for which the same computation gives the well-known linear capacity $0.14 N$ ([[krotov2016dense]], Eq. (5)).
- The constants $\alpha_r$ and $c_r$ are not explicit: the theorem gives the condition $c_r > 2(2r-3)!!$, not the value of $c_r$.
- The exponential interaction $F(x) = \mathrm{e}^x$, the limit $r \to \infty$, is treated by [[A dense associative memory with exponential interaction corrects random errors of order N]].