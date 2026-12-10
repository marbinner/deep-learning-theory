---
type: assumption
summary: The target has a finite Barron norm, the first moment of the magnitude of its Fourier transform.
axis: target
source: "[[mukerjee2026approximation]]"
locator: "Definition 2.2"
uses: ["[[Barron norm]]"]
review: draft
---

The target $f^\star$ admits a Fourier representation and has finite [[Barron norm]] $\lVert f^\star\rVert_{\mathrm{B}} < \infty$. This is a smoothness condition on the target, stronger than continuity: it bounds the first moment of the magnitude distribution of the Fourier transform, which is the integrability of the Fourier transform of the gradient.

```quote
Definition 2.2 (Barron norm) . Let $f:\mathbb{R}^{d}\to\mathbb{R}$ be a function admitting a Fourier representation [...] where $\widetilde{f}:\mathbb{R}^{d}\to\mathbb{C}$ is a complex-valued function. Define the Barron norm of $f$ by [...] where $\|\mathbf{w}\|=(\mathbf{w}^{\top}\mathbf{w})^{1/2}$ is the Euclidean norm.
```

## Remarks

- The condition is on the target alone. It excludes targets that are merely continuous, and it is the class for which [[A finite Barron norm gives a squared approximation error of order one over the number of units]] gives a rate independent of the dimension.
- The Barron norm is not a norm on all continuous functions; it is defined only for targets with the Fourier representation above.
