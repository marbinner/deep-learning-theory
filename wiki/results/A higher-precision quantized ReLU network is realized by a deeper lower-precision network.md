---
type: result
summary: Every quantized ReLU network of width m and depth L with weights of precision qκ and digit bound qa is exactly realized by one of width 16m and depth (q+2)L with precision κ and digit bound a.
rigor: proved
kind: proposition
provenance: published
source: "[[ou2024three]]"
locator: "Proposition 4.1"
assumes: ["[[Quantized ReLU network class]]", "[[Rectified linear activation]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation with bounded precision]]"]
review: draft
---

Let $q,m,L$ be positive integers and let $a,\kappa$ be positive integers. Then every function in the [[Quantized ReLU network class]] $\mathcal{R}_{q\kappa}^{q a}(m,L)$ is realized exactly by a network in $\mathcal{R}_{\kappa}^{a}(16m,(q+2)L)$:

$$\mathcal{R}_{q\kappa}^{q a}(m,L)\subseteq\mathcal{R}_{\kappa}^{a}(16m,(q+2)L).$$

The construction is exact, so it replaces $q\kappa$ fractional bits by $\kappa$ fractional bits at the cost of a factor $16$ in width and a factor $q+2$ in depth.

```quote
Here, we can trade network depth for quantization resolution. The next result expresses the corresponding depth-precision tradeoff in a formal manner. [...] Let $W,L,k\in\mathbb{N}$. For all $a,b\in\mathbb{N}$, we have $$\mathcal{R}^{ka}_{kb}(W,L)\subseteq\mathcal{R}^{a}_{b}(16W,(k+2)L).$$
```

> [!notation]
> - $q$ — the factor by which the precision is reduced and the digit bound divided; the source writes it `k`.

## Proof

Proposition 4.1 of [[ou2024three]], proved constructively in its Appendix F: for each high-precision configuration the source specifies an explicit lower-precision configuration with the same realized function. The source remarks that the proof applies to more general weight sets and input and output dimensions than the statement.

## Remarks

- The source observes that the transformation preserves memory optimality: the number of bits needed for the deeper lower-precision realization increases by at most the constant factor $3\cdot16^{2}$.
- This is a depth-precision tradeoff for weights; it does not introduce rounding of activations.
