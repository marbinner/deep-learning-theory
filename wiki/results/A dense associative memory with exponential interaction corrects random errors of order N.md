---
type: result
summary: 'Stores $\exp(\alpha N)+1$ random binary patterns and, with probability tending to one, corrects a pattern drawn uniformly at random from within $\varrho N$ flips of a stored pattern, provided $\alpha < \mathcal{I}(1-2\varrho)/2$.'
rigor: proved
kind: theorem
provenance: published
source: "[[demircigil2017model]]"
locator: "Theorem 1.3"
assumes: ["[[Patterns uniformly random binary]]", "[[Asynchronous sign updates]]"]
independent-of: [target, architecture, initialization, objective]
models: ["[[Hopfield network]]"]
review: draft
---

Let a generalized Hopfield network of $N$ binary neurons store $M = \exp(\alpha N) + 1$ patterns drawn uniformly at random from $\{-1, +1\}^N$, with the exponential interaction function $F(x) = \mathrm{e}^x$ and the asynchronous update rule of [[Asynchronous sign updates]], for a fixed $0 < \alpha < \log(2)/2$. Fix $\varrho \in [0, 1/2)$ and let $\widetilde{\xi}^\mu$ be drawn uniformly at random from the Hamming sphere of radius $\varrho N$ around the stored pattern $\xi^\mu$. Then

$$\mathbb{P}\bigl( \exists \mu\, \exists i: T_i(\widetilde{\xi}^\mu) \ne \xi^\mu_i \bigr) \to 0$$

as $N \to \infty$, provided $\alpha$ is chosen so that $\alpha < \frac{\mathcal{I}(1-2\varrho)}{2}$, where $\mathcal{I}(x) = \frac{1}{2}\bigl((1+x)\log(1+x) + (1-x)\log(1-x)\bigr)$. In particular, with probability converging to one every stored pattern is a fixed point of the dynamics (Remark 1.4 of the source), and a pattern drawn uniformly at random from within $\varrho N$ flips of a stored one is corrected back to it with probability tending to one.

> [!notation]
> - $N$ — the number of neurons of the generalized Hopfield network.
> - $M$ — the number of stored patterns of the generalized Hopfield network: $M = \exp(\alpha N) + 1$.
> - $F$ — the interaction function of the energy of the generalized Hopfield network: here the exponential $F(x) = \mathrm{e}^x$.
> - $\alpha$ — the exponential rate of the number of stored patterns: $M = \exp(\alpha N) + 1$, for a fixed $0 < \alpha < \log(2)/2$.
> - $\xi^\mu$ — stored pattern $\mu$ of the generalized Hopfield network: a vector in $\{-1, +1\}^N$.
> - $\widetilde{\xi}^\mu$ — a corrupted version of stored pattern $\mu$: a pattern drawn uniformly at random from the Hamming sphere of radius $\varrho N$ around $\xi^\mu$.
> - $\mu$ — an index over the stored patterns.
> - $T_i$ — the update rule of the generalized Hopfield network at unit $i$: the sign of the field from the other units, as in [[Asynchronous sign updates]].
> - $\mathcal{I}$ — the rate function of [[demircigil2017model]], Eq. (3) of that paper: $\mathcal{I}(x) = \frac{1}{2}\bigl((1+x)\log(1+x) + (1-x)\log(1-x)\bigr)$, the large-deviation rate of the binomial distribution.
> - $\varrho$ — the fraction of neurons that may differ from a stored pattern: the radius of the Hamming sphere, in units of $N$, from which a corrupted pattern is drawn.

```quote
Consider the generalized Hopfield model with the dynamics described in (1) and interaction function $F$ given by $F(x)=e^{x}$. For a fixed $0<\alpha<\log(2)/2$ let $M=\exp\left(\alpha N\right)+1$ and let $\xi^{1},\ldots,\xi^{M}$ be $M$ patterns chosen uniformly at random from $\{-1,+1\}^{N}$. Moreover fix $\varrho\in[0,1/2)$. For any $\mu$ and any $\widetilde{\xi}^{\mu}$ taken uniformly at random from the Hamming sphere with radius $\varrho N$ centered in $\xi^{\mu}$, $\mathcal{S}(\xi^{\mu},\varrho N)$, where $\varrho N$ is assumed to be an integer, it holds that ${\mathbb{P}}\left(\exists\mu\;\exists i:T_{i}\left(\widetilde{\xi}^{\mu}\right)\neq\xi^{\mu}_{i}\right)\rightarrow 0,$ if $\alpha$ is chosen in dependence of $\varrho$ such that $\alpha<\frac{I(1-2\varrho)}{2}$ with $I:x\mapsto\frac{1}{2}\left((1+x)\log(1+x)+(1-x)\log(1-x)\right)$.
```

## Proof

In [[demircigil2017model]], Theorem 1.3, proved in Section 2: the probability that the dynamics fails to correct a corrupted pattern is bounded through a large-deviation estimate on the overlaps of the corrupted pattern with the stored patterns, and the bound tends to zero under the stated condition on $\alpha$.

## Remarks

- This is the exponential-interaction limit $n \to \infty$ of the polynomial interaction of [[A dense associative memory with polynomial interaction stores patterns growing as a power of the number of neurons]]: the number of patterns is exponential in the number of neurons, yet the basins of attraction are almost as large as in the standard model, of radius $\varrho N$ with $\varrho$ up to $1/2$.
- The source notes the trade-off it avoids: one could imagine that an increase in capacity goes at the expense of associativity, so that $2^N$ patterns could be stored but none would have a positive radius of attraction; this theorem shows that is not the case for the exponential interaction ([[demircigil2017model]], Section 1).
- Remark 1.4 of the source notes that the same conclusion holds with $\alpha < \mathcal{I}(1)/2 = \log(2)/2$ when only the stored patterns themselves must be fixed points.
- The continuous-state version of the exponential capacity is [[A modern Hopfield network stores exponentially many patterns in the dimension of the associative space]], for patterns on a sphere in $\mathbb{R}^d$.