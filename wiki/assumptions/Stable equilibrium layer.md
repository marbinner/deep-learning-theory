---
type: assumption
summary: The layer of a deep equilibrium model is stable and constrained, so that its fixed point can be found reliably by a root-finding method.
axis: architecture
source: "[[bai2019deep]]"
locator: "Section 3.2"
review: draft
---

The layer $f_\theta$ of a [[Deep equilibrium model]] is **stable and constrained**: its output range is bounded by its nonlinearities or normalizations, so that a root-finding method can find the fixed point reliably and efficiently. The assumption does not fix a particular architecture; the gated activation of a trellis network and layer normalization in a transformer are two ways of meeting it.

```quote
Our analysis in Sections 3.1.1, 3.1.2, and 3.1.3 is independent of the choice of $f_{\theta}$, and the same kind of memory benefit is present regardless of the type of $f_{\theta}$. However, to find the equilibrium in a reliable and efficient manner, generally $f_{\theta}$ needs to be stable and constrained. The two instantiations we provide in Section 4 are examples of stable transformations.
```

## Remarks

- The source does not give a quantitative bound on the operator norm of $f_\theta$; it says that its instantiations constrain the output ranges through a gated activation and layer normalization.
- The assumption is on the layer, not on the root-finding method: the method is a separate condition on the algorithm, [[Broyden's method for a fixed point]].
