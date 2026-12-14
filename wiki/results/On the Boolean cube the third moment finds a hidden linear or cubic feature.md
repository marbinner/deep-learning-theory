---
type: result
summary: All distinct entries of the empirical third moment on uniform signs are singleton or triple correlations. Scanning them succeeds above a sharp sample scale.
rigor: proved
kind: theorem
assumes: ["[[One noisy signed feature from an orthogonal family]]", "[[Squared loss]]", "[[Uniform Boolean inputs]]", "[[Largest empirical correlation over a finite feature list]]"]
independent-of: [regime]
quantity: ["[[Fraction of predictable squared loss recovered]]"]
uses: ["[[Fraction of predictable squared loss recovered]]", "[[A sample threshold for learning a hidden signed feature]]"]
models: ["[[Sparse parity]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Sparse parity]]"]
review: draft
---

Take [[Uniform Boolean inputs|uniform sign inputs]] with $d\ge3$. In the [[One noisy signed feature from an orthogonal family|noisy signed family]], use every singleton and every product of three distinct coordinates. Both the support and its size are hidden. The number of unsigned candidates is

$$M=d+\binom d3.$$

Calculate the empirical label-weighted third moment

$$T_{jkr}=\frac1n\sum_{i=1}^n y_i x_{i,j} x_{i,k} x_{i,r}.$$

Apply [[Largest empirical correlation over a finite feature list|the largest correlation rule]] to the distinct products indexed by these entries. For the probability of [[Fraction of predictable squared loss recovered|recovering more than half the predictable squared loss]], the finite bounds and both sides of the [[A sample threshold for learning a hidden signed feature|sample threshold]] hold with this $M$. In particular, when $d\to\infty$ and $\beta\to0$ the threshold is asymptotic to

$$\frac{6\log d}{\beta^2}.$$

> [!notation]
> - $T$, $r$ — empirical label-weighted third moment tensor and third coordinate index.

## Proof

Each sign squares to one. Repeated coordinate indices reduce the product to a singleton, while three distinct indices give the associated triple. All singletons occur on the diagonal. The product of any two different candidates contains at least one sign raised to an odd power. Its expectation vanishes by independence and symmetry. Thus the list satisfies the orthogonality assumption.

The hidden choice is uniform over this list and the sign is uniform. Apply the general theorem. Since $\log(2M)=3\log d+O(1)$ and $D_\beta\sim\beta^2/2$, its scale has the claimed equivalent. ∎

## Remarks

The support is unknown but the coordinate system is supplied. The empirical search uses order three even when the signal is linear. A [[Recovering hidden Boolean coordinates from observed edges|hidden orthogonal change of coordinates]] presents a separate identification problem. Nothing here establishes a time or sample guarantee for generic hidden-weight training.
