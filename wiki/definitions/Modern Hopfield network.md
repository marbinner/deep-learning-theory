---
type: definition
kind: object
axis: [architecture, algorithm]
summary: An associative memory with continuous states whose energy is a log-sum-exp of the overlaps of the state with stored patterns plus a quadratic term, and whose update is a softmax-weighted average of those patterns.
source: "[[ramsauer2021hopfield]]"
locator: "Section 2, Eqs. (2) and (3)"
review: draft
---

A **modern Hopfield network** is a [[Hopfield network (definition)|Hopfield network]] with continuous states and an exponential interaction in place of the quadratic one, and $P$ stored patterns $\omega_\mu \in \mathbb{R}^d$. Its energy is

$$E(q) = -\operatorname{lse}\bigl(\beta,\, \omega_1^\top q, \dots, \omega_P^\top q\bigr) + \frac{1}{2}\, q^\top q + \beta^{-1}\log P + \frac{1}{2}M^2 ,$$

where $\operatorname{lse}$ is the log-sum-exp function of the overlaps, $\beta > 0$ is an inverse temperature and $M = \max_\mu \lVert \omega_\mu \rVert$, and one update of the state $q$ is

$$q^{\text{new}} = \sum_{\mu=1}^{P} a_\mu \omega_\mu, \qquad a = \operatorname{softmax}\bigl(\beta\, \omega_1^\top q, \dots, \beta\, \omega_P^\top q\bigr).$$

The update replaces the state by a softmax-weighted average of the stored patterns: a query close to one pattern puts almost all of the weight on it, and a query between patterns averages them. The quadratic term keeps the norm of the state finite, which a binary network with a fixed-length state does not need.

```quote
For the new energy we take the logarithm of the negative energy of modern Hopfield networks and add a quadratic term of the current state. [...] We define the novel energy function $\mathrm{E}$ as [...] Using $\bm{p}=\mathrm{softmax}(\beta\bm{X}^{T}\bm{\xi})$, we define a novel update rule (see Fig. 1): [...]
```

> [!notation]
> - $q$ — the state of the modern Hopfield network: the query pattern that the update replaces.
> - $\omega_\mu$ — a stored pattern: a vector in $\mathbb{R}^d$ that the network is to retrieve.
> - $a_\mu$ — the weight that the update puts on pattern $\mu$, the $\mu$-th entry of the softmax.
> - $M$ — the largest norm of the stored patterns, $\max_\mu \lVert \omega_\mu \rVert$.
> - $\beta$ — the inverse temperature of the softmax: larger values concentrate the update on the nearest pattern.
> - $\operatorname{lse}$ — the log-sum-exp function of the overlaps: $\beta^{-1}\log \sum_{\mu=1}^{P} \exp(\beta\, \omega_\mu^\top q)$, which is smooth in the state.
> - $\operatorname{softmax}$ — the softmax of a vector of scores: it exponentiates each entry and divides by the sum.

## Remarks

- The source writes `ξ` for the state, `x_i` for a stored pattern and `X` for the matrix whose columns are the patterns, so that its update is `X softmax(β X^T ξ)`. This note writes $q$ for the state and $\omega_\mu$ for a pattern, keeps $\beta$ and $M$, avoids $X$, which is the design matrix throughout the wiki, and avoids $x$, which is an input.
- The energy is a continuous version of the binary modern Hopfield energy of Demircigil et al. (2017), who generalized the power interaction to an exponential interaction function; with binary patterns that network stores $2^{d/2}$ of them ([[ramsauer2021hopfield]], Section 2).
- The stated range of the energy is $0 \le E(q) \le 2M^2$ ([[ramsauer2021hopfield]], Lemma A1), and the minimum is not assumed to be unique: the limit points of the update are stationary points of $E$, local minima or saddle points ([[ramsauer2021hopfield]], Theorem 2).
- The definition says what one update computes. In the source, the iteration is proved to settle (Theorem 1) and one update is proved to come exponentially close to a well-separated pattern (Theorem 5).