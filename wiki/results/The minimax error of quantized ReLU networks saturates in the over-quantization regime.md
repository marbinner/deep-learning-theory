---
type: result
summary: In the over-quantization regime the minimax uniform approximation error of quantized ReLU networks over the 1-Lipschitz unit ball lies in a band of order (m^2 L^2 (log m + log L))^{-1} independent of precision.
rigor: proved
kind: theorem
provenance: published
source: "[[ou2024three]]"
locator: "Theorem 5.1 and Corollary 2.14"
assumes: ["[[Quantized ReLU network class]]", "[[Target in a Hölder ball on the unit cube]]", "[[Over-quantization regime]]", "[[Rectified linear activation]]"]
independent-of: [data, initialization, objective, algorithm]
quantity: ["[[Minimax approximation error]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation with bounded precision]]"]
uses: ["[[Minimax approximation error]]"]
review: draft
---

Let $m,L,\kappa$ be positive integers with $m,L\ge D_{2}$, let $\kappa$ lie in the [[Over-quantization regime]], and let $\mathcal{C}$ be the [[Target in a Hölder ball on the unit cube|1-Lipschitz functions on $[0,1]$ bounded by one]]. Then the [[Minimax approximation error|minimax uniform approximation error]] of the [[Quantized ReLU network class|quantized ReLU network class]] $\mathcal{R}_{\kappa}^{1}(m,L)$ over $\mathcal{C}$ satisfies

$$c\,\bigl(m^{2}L^{2}(\log m+\log L)\bigr)^{-1}\le\mathcal{A}_{\infty}(\mathcal{F},\mathcal{R}_{\kappa}^{1}(m,L))\le C\,\bigl(m^{2}L^{2}\log m\bigr)^{-1}$$

for absolute constants $c,C>0$, with both bounds independent of $\kappa$. Increasing the precision beyond $E_{2,1}L\log m$ bits does not improve the rate.

```quote
There exists an absolute constant $c_{\ell}$ such that for all $W,L,b\in\mathbb{N}$ with $L\geq 2$, it holds that $$\mathcal{A}_{\infty}(H^{1}([0,1]),\mathcal{R}_{b}^{1}(W,L))\geq\,c_{\ell}\max\bigl\{(W^{2}L\,b)^{-1},(W^{2}L^{2}(\log(W)+\log(L)))^{-1},2^{-Lb}\bigr\}.$$ [...] There exist absolute constants $D_{2},C_{2},E_{2,1},E_{2,2},\alpha\in\mathbb{R}_{+}$, with $\alpha>1$, such that, for $W,L,b\in\mathbb{N}$, with $W,L\geq D_{2}$, we have $E_{2,2}\frac{\log(W)}{L}<E_{2,1}L\log(W)$, and the following statements hold: [...] In the over-quantization regime, i.e., $b\in[E_{2,1}L\log(W),\infty)$, we have $$\mathcal{A}_{\infty}(H^{1}([0,1]),\mathcal{R}_{b}^{1}(W,L))\leq C_{2}(W^{2}L^{2}\log(W))^{-1}.$$ [...] The over-quantization regime: For $b\in[E_{2,1}L\log(W),\infty)$, the minimax error satisfies $$c_{\ell}(W^{2}L^{2}(\log(W)+\log(L)))^{-1}\leq\mathcal{A}_{\infty}(H^{1}([0,1]),\mathcal{R}_{b}^{1}(W,L))\leq C_{2}(W^{2}L^{2}\log(W))^{-1},$$ and hence resides in a band between two constants (w.r.t. $b$).
```

> [!notation]
> - $c$ — the positive lower constant of the constant band.
> - $C$ — the positive upper constant of the constant band.
> - $\mathcal{C}$ — the target class of 1-Lipschitz functions on $[0,1]$ bounded by one.

## Proof

The lower bound is the VC-dimension term $(m^{2}L^{2}(\log m+\log L))^{-1}$ in Corollary 2.14 of [[ou2024three]] together with Proposition 2.11; the upper bound is Theorem 5.1, item 3, of the same paper.

## Remarks

- The source explains that in this regime the limiting factor is the network capacity (the VC-dimension bound), not the numerical precision of the weights.
- The lower bound depends on both $\log m$ and $\log L$, while the upper bound has only $\log m$; the paper states the band with these two constants.
