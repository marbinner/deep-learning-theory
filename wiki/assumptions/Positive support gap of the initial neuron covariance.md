---
type: assumption
summary: The neuron covariance of a two-layer linear network has a positive support gap at initialization, as it has whenever it is positive definite.
axis: initialization
source: "[[zhang2026global]]"
locator: "Theorem 3.1"
uses: ["[[Support gap of the neuron covariance]]"]
models: ["[[Deep linear network]]"]
review: draft
---

The [[neuron covariance of a two-layer linear network|neuron covariance]] $\Gamma_0$ of the initial weights of a two-layer linear network has a positive [[support gap of the neuron covariance|support gap]]: $\operatorname{gap}(\Gamma_0) > 0$.

```quote
The only nondegeneracy requirement is $g(\Sigma_{0})>0$. Positive definiteness is sufficient but not necessary: $\Sigma_{0}\succ 0$ implies $g(\Sigma_{0})\geq 2\lambda_{\min}(\Sigma_{0})>0$
```

## Remarks

- Weights drawn from a distribution with a density meet it with probability one if the width is at least $c + d$, because $\Gamma_0$ is then positive definite. For Gaussian weights of variance $\sigma^2/m$ and a width large against $c + d$, the gap is close to $2\sigma^2$: it is small when the initialization is small (Corollary 3.4 and Remark 3.3 of the source).
- A width below both the input and the output dimension excludes it.
- The condition cannot be dropped altogether: the source gives a start with zero gap at which the flow is at rest and the loss is not at its minimum (Remark 3.2).
