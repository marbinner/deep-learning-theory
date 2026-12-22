---
type: assumption
axis: architecture
summary: The score network is infinitely wide and in the lazy regime, so that its tangent kernel does not change during training and is a smooth function of the inner product of two inputs.
source: "[[urfin2026first]]"
locator: "Section 2, paragraphs on the notation and on the lazy regime"
architectures: ["[[Diffusion models]]"]
review: draft
---

The score model at one fixed diffusion time is a network in the limit of infinite width with an initialization for which the weights barely move. Its [[Neural tangent kernel (definition)|neural tangent kernel]] is then constant during training. It is an inner-product kernel,

$$K(x, x') = h(x^\top x' / d) ,$$

with a smooth function $h$ that does not depend on $d$.

```quote
In the following we consider the infinite-width limit, with the initialization scaling for which the network enters the lazy regime [43, 19, 26]: the weights barely move, the NTK freezes to a deterministic kernel $K_{\tau}=K$, and the dynamics above becomes linear.
```

> [!notation]
> - $h$ — the profile of the kernel: the function of the inner product per dimension whose value is the kernel.

## Remarks

- A denoiser of this kind does not learn features: training fits coefficients on the fixed functions that the kernel defines.
- [[Inner-product kernel with three continuous derivatives]] is a related condition with a normalization: there the profile and its second derivative vanish at zero. Here they need not, and the condition says also that the kernel comes from a lazily trained network.
- The proof in the source needs three continuous derivatives of $h$ near the values that the inner products take (Appendix D.3).
