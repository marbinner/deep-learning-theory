---
type: definition
kind: property
summary: Two sequential module compositions are equivalent over an input subspace when they induce the same input-output mapping there.
axis: data
source: "[[pruthi2026evaluating]]"
locator: "Section 3.1, Definition 3.2"
review: draft
---

Two sequential compositions of the same length are **composition equivalent** over an input subspace when they produce the same output on every input in that subspace. The equivalence class of a composition is the set of compositions equivalent to it over the same subspace. The property is relative to the input subspace and to the module vocabulary.

```quote
Two compositions $F=f_{1}\circ\cdots\circ f_{k}$ and $F^{\prime}=f^{\prime}_{1}\circ\cdots\circ f^{\prime}_{k}$ are equivalent over input subspace $\mathcal{S}\subseteq\mathcal{V}^{m}$ if $F(\mathbf{x})=F^{\prime}(\mathbf{x})$ for all $\mathbf{x}\in\mathcal{S}$. The equivalence class of $F$ is:

$$[F]_{\mathcal{S}}=\{F^{\prime}:F^{\prime}(\mathbf{x})=F(\mathbf{x})\;\forall\,\mathbf{x}\in\mathcal{S}\}$$
```

## Remarks

- The source distinguishes exact equivalences such as padding with an identity module from approximate equivalences that hold on only part of the input space, and measures the degree of shared equivalence between train and test by the fraction of test compositions whose class contains a training composition (Definition 3.3).
- The empirical result [[Composition equivalence and module coverage predict transformer generalization to unseen module compositions]] uses this notion alongside a module-coverage shift measured by KL divergences between position-wise and pairwise module distributions.
