---
type: assumption
summary: The factors of a tensor model start as independent standard Gaussian vectors times one scale that goes to zero.
axis: initialization
source: "[[yarotsky2026vanishing]]"
locator: "Section 2"
implies: ["[[Initialization at a vanishing scale]]"]
review: draft
---

Every factor of a [[Canonical polyadic tensor model|canonical polyadic tensor model]] starts at $w_j^{(a)}(0) = \alpha\, g_j^{(a)}$, where the $g_j^{(a)}$ are independent standard Gaussian vectors, real or complex as the factors are, and the scale $\alpha > 0$ goes to zero with everything else fixed. An entry of a standard complex Gaussian vector has independent real and imaginary parts and the mean squared absolute value one.

```quote
We initialize the weights independently as $\mathbf{u}_{k}^{(a)}(0)=\sigma\mathbf{g}_{k}^{(a)}$, with $\mathbf{g}_{k}^{(a)}\sim\mathcal{N}_{\mathbb{K}}(0,I_{p})$. For $\mathbb{K}=\mathbb{C}$, we use the standard circularly symmetric convention
```

> [!notation]
> - $\alpha$ — the scale of the initialization.
> - $g_j^{(a)}$ — the Gaussian vector from which the factor of term $j$ in mode $a$ starts.
