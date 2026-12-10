---
type: assumption
summary: No two training inputs lie on the same line through the origin.
axis: data
source: "[[du2019gradient]]"
locator: "Proposition F.1"
review: draft
---

For every pair of distinct training examples, $i \ne j$, the inputs $x_i$ and $x_j$ are not parallel: neither is a nonzero multiple of the other. This is the condition under which the source proves that the recursive kernel of a width-normalized network is strictly positive definite on the training inputs.

```quote
Assume $\sigma(\cdot)$ satisfies Condition 3.2 and for any $i,j\in[n],i\neq j$, $\mathbf{x}_{i}\not\parallel\mathbf{x}_{j}$.
Then we have $\lambda_{\min}\left(\mathbf{K}^{(H)}\right)>0$ where $\lambda_{\min}\left(\mathbf{K}^{(H)}\right)$ is defined in Equation (7).
```

## Remarks

- The condition is stronger than [[Distinct inputs for a positive-definite tangent kernel]]: two nonzero inputs can be distinct and parallel, and those are the pairs it excludes.
- The source states it beside the analytic non-polynomial activation, which is a separate condition on the architecture, [[Analytic activation that is not a polynomial]].
