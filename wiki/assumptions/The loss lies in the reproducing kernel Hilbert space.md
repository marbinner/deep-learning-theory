---
type: assumption
summary: For every model under consideration, its per-example loss as a function of the input lies in the reproducing kernel Hilbert space used to define the ambiguity set.
axis: objective
source: "[[staib2019distributionally]]"
locator: "Section 3.1"
review: draft
---

Let $\mathcal{H}$ be the reproducing kernel Hilbert space of the kernel used to define a maximum mean discrepancy ball. For a model $f$, its loss $\ell_f(x)$ as a function of the input $x$ lies in $\mathcal{H}$:
$$\ell_f\in\mathcal{H}.$$

```quote
Second, while the adversary’s problem (7) makes sense for general $\ell_{f}$, we assume that the loss $\ell_{f}$ is in $\mathcal{H}$.
```

## Remarks

- The assumption is on the loss as a function of the input, not on the model $f$ itself. The source notes that if $\ell_f\notin\mathcal{H}$ and the kernel is universal, the loss can often be approximated arbitrarily well by a function in $\mathcal{H}$ (Section 3.1).
- The norm $\lVert\ell_f\rVert_{\mathcal{H}}$ that appears in [[MMD-robust risk is at most the nominal risk plus the radius times the RKHS norm of the loss]] is the norm of this loss function in $\mathcal{H}$, not the norm of the model $f$ in a parameter or feature space.
- The condition restricts the objective (the loss function), and the kernel and its RKHS are fixed alongside it in a statement that uses this assumption.
