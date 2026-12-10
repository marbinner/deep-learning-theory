---
type: definition
kind: quantity
summary: The number of times the layer of a deep equilibrium model is evaluated by the root-finding method to reach a fixed-point tolerance.
source: "[[bai2021stabilizing]]"
locator: "Section 3.1"
review: draft
---

The **number of function evaluations** (NFE) of a [[Deep equilibrium model]] is the number of times the layer $f_\theta(z; x)$ is evaluated by the iterative root-finding method in one forward solve, before the residual falls below the tolerance or the iteration limit is reached. It measures the computational work of the solve and plays the role that depth plays in a layer-stacked network.

```quote
Although a DEQ network has no “depth”, a relevant measure of computational efficiency is the number of function evaluations (NFEs) of the layer $f_{\theta}(\mathbf{z};\mathbf{x})$ used by the iterative root solver (e.g., Broyden’s method (Broyden, 1965)).
```

## Remarks

- The source measures NFEs at inference time and reports them beside test accuracy or perplexity (Tables 1 and 2).
- A lower NFE at the same accuracy means a cheaper solve; it does not by itself say that the solve is more accurate, because a hard iteration limit can stop the method before the residual is small.
