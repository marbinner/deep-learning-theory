---
type: assumption
summary: The target function lies in the reproducing kernel Hilbert space of the Gaussian kernel, so that it has a finite norm there.
axis: target
source: "[[belkin2019reconciling]]"
locator: "Appendix A"
models: ["[[Kernel ridge regression]]"]
review: draft
---

The target function $f^\star$ lies in the [[Gaussian-kernel RKHS|Gaussian-kernel RKHS]] $\mathcal{H}$, so that its norm $\lVert f^\star \rVert_{\mathcal{H}}$ is finite.

```quote
Suppose the training data $(x_{1},y_{1}),\dotsc,(x_{n},y_{n})$ are sampled independently by drawing $x_{i}$ uniformly from a compact domain in ${\mathbb{R}}^{d}$, and assigning the label $y_{i}=h^{*}(x_{i})$ using a target function $h^{*}\in{\mathcal{H_{\infty}}}$.
```

## Remarks

The source writes `h^{*}` for the target and `\mathcal{H_{\infty}}` for the space, and requires the target to be in the space; a target outside it is out of reach of the bound, which is why the bound carries $\lVert f^\star \rVert_{\mathcal{H}}$. The bound applies to a target of any norm in the space and grows linearly with it.
