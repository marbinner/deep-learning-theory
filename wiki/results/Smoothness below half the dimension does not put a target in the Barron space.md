---
type: result
summary: For s below half the dimension, there is a target with s bounded derivatives that no Barron function of norm kappa approximates in L_2 better than kappa to the minus 2s over d minus 2s, so the class is not contained in the Barron space.
rigor: proved
kind: theorem
provenance: published
source: "[[na2025curse]]"
locator: "Theorem 4.1 and Corollary 4.2"
assumes: ["[[Target with bounded derivatives up to order s]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Barron space]]", "[[Curse of dimensionality]]"]
review: draft
---

Let $s$ be a positive integer with $s < d/2$. There is a target $f^\star$ in the [[Target with bounded derivatives up to order s|unit ball of the functions with $s$ continuous derivatives]] on the cube $[0,1]^d$ whose $L_2$ distance from the functions of [[Barron norm (definition)|Barron norm]] at most $\kappa$ does not fall faster than $\kappa^{-2s/(d-2s)}$ as $\kappa$ grows. In particular the functions with $s$ continuous derivatives on the cube are not all in the [[Barron space]].

```quote
Let $\sigma:\mathbb{R}\to\mathbb{R}$ be a Lipschitz continuous activation function, and let $r$ be a positive integer such that $r<d/2$. Then, there exists a function $\phi\in C^{r}(Q)$ satisfying $$\limsup_{\kappa\to\infty}\bigg[\kappa^{\gamma}\inf_{\|f\|_{B_{\sigma}}\leq\kappa}\|\phi-f\|_{L^{p}(Q)}\bigg]=\infty,$$ for any $\gamma>\frac{r/d}{1/2-r/d}=\frac{2r}{d-2r}$ and any $p\in[2,\infty]$. [...] Let $\sigma:\mathbb{R}\to\mathbb{R}$ be a Lipschitz continuous activation function, and let $r$ be a positive integer such that $r<d/2$. Then $C^{r}(Q)\not\subset B_{\sigma}(Q)$.
```

> [!notation]
> - $\kappa$ — the bound on the Barron norm of the approximating function.

## Proof

Theorem 4.1 and Corollary 4.2 of [[na2025curse]], proved in its Section 6.1. The proof uses a lemma on the worst-case error of numerical integration: for any $n$ points in the cube there is a function with the norm of the space at most one that vanishes in small balls around them and has a large integral, so a function whose representation by units must reproduce the integral cannot be captured by few units of bounded cost. Corollary 4.2 follows: were every function with $s$ continuous derivatives in the Barron space, the distance of the target from the functions of norm at most $\kappa$ would fall to zero as $\kappa$ grows, which contradicts the bound.

## Remarks

- The source writes the exponent as `\gamma` and the Barron space as `B_{\sigma}`; here the bound on the norm is $\kappa$ and the space is the [[Barron space]] of the wiki.
- The source proves the bound for every Lipschitz continuous activation; the [[Barron norm (definition)|Barron norm]] of this wiki is the one for the ReLU, which is Lipschitz, so the statement applies to it.
- The statement says that smoothness below half the dimension is not enough for the dimension-free class: a target with $s$ continuous derivatives may lie outside the Barron space. The source notes that regularity above $d/2 + 1$ is known to put a function in the Barron space (Corollary 4.2 and the paragraph before it), so the threshold it establishes is below that.
- The source proves the bound for every $L_p$ norm with exponent between 2 and infinity; the statement here is the $L_2$ case. The distance is on the cube with the Lebesgue measure, and no distribution of inputs enters it.
