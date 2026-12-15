---
type: result
summary: In the proper-quantization regime the minimax uniform approximation error of quantized ReLU networks over the 1-Lipschitz unit ball lies between constants times (m^2 L κ)^{-1}.
rigor: proved
kind: theorem
provenance: published
source: "[[ou2024three]]"
locator: "Theorem 5.1 and Corollary 2.14"
assumes: ["[[Quantized ReLU network class]]", "[[Target in a Hölder ball on the unit cube]]", "[[Proper-quantization regime]]", "[[Rectified linear activation]]"]
independent-of: [data, initialization, objective, algorithm]
quantity: ["[[Minimax approximation error]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation with bounded precision]]"]
uses: ["[[Minimax approximation error]]"]
review: draft
---

Let $m,L,\kappa$ be positive integers with $m,L\ge D_{2}$, let $\kappa$ lie in the [[Proper-quantization regime]], and let $\mathcal{C}$ be the [[Target in a Hölder ball on the unit cube|1-Lipschitz functions on $[0,1]$ bounded by one]]. Then the [[Minimax approximation error|minimax uniform approximation error]] of the [[Quantized ReLU network class|quantized ReLU network class]] $\mathcal{R}_{\kappa}^{1}(m,L)$ over $\mathcal{C}$ satisfies

$$c\,(m^{2}L\kappa)^{-1}\le\mathcal{A}_{\infty}(\mathcal{F},\mathcal{R}_{\kappa}^{1}(m,L))\le C\,(m^{2}L\kappa)^{-1}$$

for absolute constants $c,C>0$. The error is therefore reciprocal to the number of bits stored, up to constants.

```quote
There exists an absolute constant $c_{\ell}$ such that for all $W,L,b\in\mathbb{N}$ with $L\geq 2$, it holds that $$\mathcal{A}_{\infty}(H^{1}([0,1]),\mathcal{R}_{b}^{1}(W,L))\geq\,c_{\ell}\max\bigl\{(W^{2}L\,b)^{-1},(W^{2}L^{2}(\log(W)+\log(L)))^{-1},2^{-Lb}\bigr\}.$$ [...] There exist absolute constants $D_{2},C_{2},E_{2,1},E_{2,2},\alpha\in\mathbb{R}_{+}$, with $\alpha>1$, such that, for $W,L,b\in\mathbb{N}$, with $W,L\geq D_{2}$, we have $E_{2,2}\frac{\log(W)}{L}<E_{2,1}L\log(W)$, and the following statements hold: [...] In the proper-quantization regime, i.e., $b\in[E_{2,2}\frac{\log(W)}{L},E_{2,1}L\log(W))$, we have $$\mathcal{A}_{\infty}(H^{1}([0,1]),\mathcal{R}_{b}^{1}(W,L))\leq C_{2}(W^{2}Lb)^{-1}.$$ [...] The proper-quantization regime: For $b\in[E_{2,2}\frac{\log(W)}{L},E_{2,1}L\log(W))$, the minimax error satisfies $$c_{\ell}(W^{2}Lb)^{-1}\leq\mathcal{A}_{\infty}(H^{1}([0,1]),\mathcal{R}_{b}^{1}(W,L))\leq C_{2}(W^{2}Lb)^{-1},$$ and is therefore contained in a polynomially decreasing band.
```

> [!notation]
> - $c$ — the positive lower constant of the polynomial band.
> - $C$ — the positive upper constant of the polynomial band.
> - $\mathcal{C}$ — the target class of 1-Lipschitz functions on $[0,1]$ bounded by one.

## Proof

The lower bound is the minimum-memory term $(m^{2}L\kappa)^{-1}$ in Corollary 2.14 of [[ou2024three]] together with Proposition 2.9; the upper bound is Theorem 5.1, item 2, of the same paper.

## Remarks

- In this regime the source's Proposition 2.10 shows that the family achieves [[Quantized ReLU networks achieve memory optimality in the proper-quantization regime|memory optimality]].
- The band is reciprocal to the total number of bits $m^{2}L(\kappa+3)$ up to constants and lower-order terms in the bit count per weight.
