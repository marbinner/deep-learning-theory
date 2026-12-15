---
type: result
summary: For every quantized ReLU network of width m and depth L with fixed-point weights, the minimax uniform approximation error over the 1-Lipschitz unit ball on the interval is at least half of 2^{-Lκ}, independent of width.
rigor: proved
kind: proposition
provenance: published
source: "[[ou2024three]]"
locator: "Proposition 2.13"
assumes: ["[[Quantized ReLU network class]]", "[[Target in a Hölder ball on the unit cube]]", "[[Rectified linear activation]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Minimax approximation error]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation with bounded precision]]"]
uses: ["[[Minimax approximation error]]"]
review: draft
---

Let $a,\kappa,m,L$ be positive integers and let $\mathcal{R}_{\kappa}^{a}(m,L)$ be the [[Quantized ReLU network class]] on the interval. Let the target class be the set of 1-Lipschitz functions on $[0,1]$ bounded by one, which is the [[Target in a Hölder ball on the unit cube]] with $d=1$, smoothness index $1$ and radius $1$. Then the [[Minimax approximation error|minimax uniform approximation error]] satisfies

$$\mathcal{A}_{\infty}(\mathcal{F},\mathcal{R}_{\kappa}^{a}(m,L))\ge \frac{1}{2}2^{-L\kappa},$$

where $\mathcal{C}$ is that target class. The bound does not depend on the width $m$ and decreases exponentially with depth $L$.

```quote
The next result quantifies the numerical precision advantage of deep networks over shallow networks announced above. [...] Let $a,b,W,L\in\mathbb{N}$. It holds that $$\mathcal{A}_{\infty}(H^{1}([0,1]),\mathcal{R}_{b}^{a}(W,L))\geq\,\frac{1}{2}\,2^{-Lb}.$$ (52)
```

> [!notation]
> - $\mathcal{C}$ — the target class of 1-Lipschitz functions on the unit interval bounded by one.
> - $\mathcal{A}_{\infty}$ — the minimax approximation error in the uniform norm; see [[Minimax approximation error]].

## Proof

Proposition 2.13 of [[ou2024three]]: Lemma 2.12 shows that a network with weights in $\mathbb{Q}_{\kappa}^{a}$ of depth $L$ takes values in $2^{-L\kappa-c}\mathbb{Z}$ at inputs in $2^{-c}\mathbb{Z}$; at $x=1$ its value is a multiple of $2^{-L\kappa}$, so it is at distance at least $\frac{1}{2}2^{-L\kappa}$ from the 1-Lipschitz function taking the value $\frac{1}{2}2^{-L\kappa}$ at $1$.

## Remarks

- The lower bound is the numerical-precision term in the source's combined lower bound of Corollary 2.14.
- Only the weights are quantized; the activations are exact real numbers. The bound uses the interval and the Lipschitz target class only through the value at one point.
