---
type: assumption
summary: "The activation is continuously differentiable with globally Lipschitz derivative, vanishes at zero, and has positive finite slope at zero."
axis: architecture
source: "[[medinamoreira2026hidden]]"
locator: "Appendix D.2.1, Eq. (D.54)"
review: draft
---

The activation function $\varphi$ is continuously differentiable on $\mathbb{R}$, both $\varphi$ and its derivative $\varphi'$ are globally Lipschitz, and

$$\varphi(0)=0,\qquad \varphi(x)=s_\varphi x+O(x^{2})\quad\text{as }x\to 0,$$

for some finite slope $s_\varphi\in(0,\infty)$.

```quote
For the smooth class, assume $\sigma\in C^{1}(\mathbb{R})$, with both $\sigma$ and $\sigma^{\prime}$ globally Lipschitz, and $$\sigma(0)=0,\qquad\sigma(x)=s_{\sigma}x+O(x^{2}),\qquad 0<s_{\sigma}<\infty,$$ (D.54)
```

> [!notation]
> - $s_\varphi$ — the slope of the activation at zero, $\varphi'(0)$; the source writes it $s_\sigma$.

## Remarks

- The source writes the activation as $\sigma$ and its slope as $s_\sigma$; this note uses the wiki's $\varphi$ for activation and reserves $\sigma$ for a standard deviation.
- This is the smooth activation class in the weak-signal derivation of the mask-diversity threshold; linear, tanh and ELU activations fall in it, whereas ReLU has a different leading coefficient but the same ordering in the number of masks.
