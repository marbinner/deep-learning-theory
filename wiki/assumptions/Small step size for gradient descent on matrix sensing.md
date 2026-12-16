---
type: assumption
summary: The learning rate of gradient descent on the factorized matrix sensing objective is at most a small constant times the restricted isometry constant over the squared norm of the target factor.
axis: algorithm
source: "[[jin2023understanding]]"
locator: "Assumption 3.3"
uses: []
review: draft
---

The step size $\eta$ of [[Gradient descent (definition)|gradient descent]] on the factorized matrix sensing objective satisfies

$$\eta \le 10^{-4} \delta \lVert U^\star \rVert^{-2} ,$$

where $\delta$ is the restricted isometry constant of [[Restricted isometry property of order two r star plus one with small constant]] and $U^\star$ is the target factor.

```quote
Lastly, we make the following assumption on the step size.

#### Assumption 3.3 .

The step size $\mu\leq 10^{-4}\delta\|{\bm{X}}\|^{-2}$.
```

> [!notation]
> - $\delta$ — the restricted isometry constant.
> - $U^\star$ — the target factor, with $Z^\star = U^\star U^{\star\top}$ and orthogonal columns.

## Remarks

- The source writes the step size as `\mu`, the target factor as `X` and the target rank as `r_*`; this note writes $\eta$ for the wiki's learning rate and $U^\star$ for the target factor.
- The bound becomes tighter as the target factor's spectral norm grows or the restricted isometry constant shrinks.
