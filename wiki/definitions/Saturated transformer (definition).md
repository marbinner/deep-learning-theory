---
type: definition
kind: object
summary: A transformer block whose attention scores are all 0 or the reciprocal of the number of positions they average over, with any size-preserving internal functions.
axis: architecture
source: "[[merrill2022saturated]]"
locator: "Definition 6 and the surrounding text"
architectures: ["[[Transformers]]"]
review: draft
---

A **saturated transformer** (the class the source writes as `\mathsf{AHAT}`, for "averaging hard attention transformer") is a transformer in which, per head, every attention score is either $0$ or the reciprocal of the number of positions the head averages over: the head averages uniformly over the positions it attends to. Hard attention — attending to a single position — and uniform attention — averaging over all $n$ positions — are the two extreme cases. The embedding, scoring and activation functions may be any functions that are *size-preserving*: a function is size-preserving if the size of its output in bits is at most a constant times the size of its input, so a function computable in time linear in the input size is size-preserving. The datatype of the values — rationals, or floats — is a separate choice, and the theorems of [[merrill2022saturated]] read differently on each.

```quote
Define saturated attention $\zeta(a)$ as

$$\zeta(a)_{j}=\frac{1}{\left\lvert\mathcal{M}(a)\right\rvert}\cdot\begin{cases}1&\textrm{if}\;j\in\mathcal{M}(a)\\
0&\textrm{otherwise.}\end{cases}$$

[...] Saturated attention reduces to hard attention when $\left\lvert\mathcal{M}(a)\right\rvert=1$, and attends uniformly when $\left\lvert\mathcal{M}(a)\right\rvert=n$. [...] Finally, we define $\mathsf{AHAT}(\mathbb{D})$ as the set of languages recognizable by some saturated transformer over $\mathbb{D}$, where the internal functions can be any size-preserving function. [...] Definition 6. Let $\mathsf{AHAT}(\mathbb{D})$ be the set of languages $\mathcal{L}$ such that there exists a transformer $\langle\Sigma,\mathbb{D},\zeta,L,H,\phi,s_{\ell,h},f_{\ell}\rangle$ that recognizes $\mathcal{L}$ where each $\phi,s_{\ell,h},f_{\ell}\in\mathcal{P}$.
```

## Remarks

- The definition is Definition 3 of [[merrill2022saturated]], "Strong saturated attention"; the class `\mathsf{AHAT}(\mathbb{D})` is Definition 6 of the same paper, whose internal functions are any size-preserving functions. [[merrill2024expressive]] uses the same notion in its Section 2.1, where it writes that per head all attention scores are either $0$ or the reciprocal of some count, and cites Merrill et al. 2021 and Strobl et al. 2024 for the name "averaging hard attention".
- Saturated attention is strictly more general than hard attention: it can average over any subset of positions, which is why the upper bounds of [[merrill2022saturated]] need the size-preserving condition on the internal functions, where hard attention needed none.
- Softmax attention is not saturated attention: its scores are strictly between $0$ and $1$, and the paper notes that softmax is not guaranteed elementwise-size-preserving because it computes the exponential.
- Language recognition is by linear separability of the first value vector of the last layer (Definition 5 of [[merrill2022saturated]]), the setting of a classifier head read out at one position.
