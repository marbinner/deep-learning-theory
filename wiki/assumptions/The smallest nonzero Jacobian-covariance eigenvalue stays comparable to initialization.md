---
type: assumption
summary: The smallest nonzero eigenvalue of the covariance of function Jacobians at the optimum stays bounded by constants times its value at initialization.
axis: initialization
source: "[[singh2022phenomenology]]"
locator: "Section 4.2, Assumption A3"
review: draft
---

Over a common training sample $S$, the smallest nonzero eigenvalue of the covariance of the function Jacobians at the optimum is bounded above and below by positive constants times its value at initialization.

```quote
Assumption A3 .

The minimum non-zero eigenvalue $\lambda_{\text{min}}$ of covariance of function Jacobians at optimum ${{\boldsymbol{\theta}}^{\star}}$ is bounded by the corresponding one at initialization ${\boldsymbol{\theta}}^{0}$ over some common set $S$, i.e., $A_{\,{\boldsymbol{\theta}}^{0}}\,\lambda_{\text{min}}({\bf C}^{S}_{\bm{f}}({\boldsymbol{\theta}}^{0}))\leq\lambda_{\text{min}}({\bf C}^{S}_{\bm{f}}({{\boldsymbol{\theta}}^{\star}}))\leq B_{\,{\boldsymbol{\theta}}^{0}}\,\lambda_{\text{min}}({\bf C}^{S}_{\bm{f}}({\boldsymbol{\theta}}^{0}))\,$, with constants $0<A_{\,{\boldsymbol{\theta}}^{0}},\,B_{\,{\boldsymbol{\theta}}^{0}}<\infty\,$.
```

## Remarks

- The source says A3 is used only for the lower bound and is not a constraint imposed during training; it motivates A3 empirically in Figure 2(a) (Section 4.2, note on the assumptions).
