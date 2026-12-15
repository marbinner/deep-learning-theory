---
type: result
summary: In the under-quantization regime the minimax uniform approximation error of quantized ReLU networks over the 1-Lipschitz unit ball lies between constants times 2^{-Lκ} and α^{-Lκ}.
rigor: proved
kind: theorem
provenance: published
source: "[[ou2024three]]"
locator: "Theorem 5.1 and Corollary 2.14"
assumes: ["[[Quantized ReLU network class]]", "[[Target in a Hölder ball on the unit cube]]", "[[Under-quantization regime]]", "[[Rectified linear activation]]"]
independent-of: [data, initialization, objective, algorithm]
quantity: ["[[Minimax approximation error]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation with bounded precision]]"]
uses: ["[[Minimax approximation error]]"]
review: draft
---

Let $m,L,\kappa$ be positive integers with $m,L\ge D_{2}$, let $\kappa$ lie in the [[Under-quantization regime]], and let $\mathcal{C}$ be the [[Target in a Hölder ball on the unit cube|1-Lipschitz functions on $[0,1]$ bounded by one]]. Then the [[Minimax approximation error|minimax uniform approximation error]] of the [[Quantized ReLU network class|quantized ReLU network class]] $\mathcal{R}_{\kappa}^{1}(m,L)$ over $\mathcal{C}$ satisfies

$$c\,2^{-L\kappa}\le\mathcal{A}_{\infty}(\mathcal{F},\mathcal{R}_{\kappa}^{1}(m,L))\le C\alpha^{-L\kappa}$$

for absolute constants $c,C>0$ and $\alpha>1$ (with $\alpha$ as in the source's theorem). Thus the error falls exponentially in the precision $\kappa$ at the rate set by the numerical precision of the weights.

```quote
There exists an absolute constant $c_{\ell}$ such that for all $W,L,b\in\mathbb{N}$ with $L\geq 2$, it holds that $$\mathcal{A}_{\infty}(H^{1}([0,1]),\mathcal{R}_{b}^{1}(W,L))\geq\,c_{\ell}\max\bigl\{(W^{2}L\,b)^{-1},(W^{2}L^{2}(\log(W)+\log(L)))^{-1},2^{-Lb}\bigr\}.$$ [...] There exist absolute constants $D_{2},C_{2},E_{2,1},E_{2,2},\alpha\in\mathbb{R}_{+}$, with $\alpha>1$, such that, for $W,L,b\in\mathbb{N}$, with $W,L\geq D_{2}$, we have $E_{2,2}\frac{\log(W)}{L}<E_{2,1}L\log(W)$, and the following statements hold: [...] In the under-quantization regime66 [...] We use the convention $\Bigl[1,E_{2,2}\frac{\log(W)}{L}\Bigr)=\emptyset$, if $E_{2,2}\frac{\log(W)}{L}\leq 1$, that is the under-quantization regime can be empty., i.e., $b\in[1,E_{2,2}\frac{\log(W)}{L})$, we have $$\mathcal{A}_{\infty}(H^{1}([0,1]),\mathcal{R}_{b}^{1}(W,L))\leq C_{2}\alpha^{-Lb}.$$ [...] The under-quantization regime: For $b\in[1,E_{2,2}\frac{\log(W)}{L})$, the minimax error satisfies $$c_{\ell}2^{-Lb}\leq\mathcal{A}_{\infty}(H^{1}([0,1]),\mathcal{R}_{b}^{1}(W,L))\leq C_{2}\alpha^{-Lb},$$ and hence falls into a band that decreases exponentially in $b$.
```

> [!notation]
> - $c$ — the positive lower constant of the exponential band.
> - $C$ — the positive upper constant of the exponential band.
> - $\alpha$ — the base of the exponential upper bound, larger than one.
> - $\mathcal{C}$ — the target class of 1-Lipschitz functions on $[0,1]$ bounded by one.

## Proof

The lower bound is the numerical-precision term $2^{-L\kappa}$ in Corollary 2.14 of [[ou2024three]] together with Proposition 2.13; the upper bound is Theorem 5.1, item 1, of the same paper. The source combines them in the paragraph after Theorem 5.1.

## Remarks

- The source notes that the under-quantization regime can be empty, for instance when $E_{2,2}\log m/L\le1$.
- The constants are absolute, and the band is stated for $m,L\ge D_{2}$; the regime condition on $\kappa$ fixes the range in which numerical precision limits the error.
