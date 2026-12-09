---
type: assumption
summary: The negative gradient of the loss at the origin has a single largest eigenvalue, strictly above the second.
axis: objective
source: "[[li2021towards]]"
locator: "Assumption 5.5"
review: draft
---

The negative gradient of the loss at the origin has a unique largest eigenvalue: $\mu_1 > \max\{\mu_2, 0\}$, where $\mu_1 = \lambda_1(-\nabla f(0))$ and $\mu_2 = \lambda_2(-\nabla f(0))$ are the two largest eigenvalues of $-\nabla f(0)$.

```quote
The only assumption for this result is that ${\bm{0}}$ is not a minimizer of $f(\,\cdot\,)$ in ${\mathbb{S}}^{+}_{d}$ (which is equivalent to $\lambda_{1}(-\nabla f({\bm{0}}))>0$) and $-\nabla f({\bm{0}})$ has an eigenvalue gap.
```

> [!notation]
> - $\mu_1$ — the largest eigenvalue of the negative gradient of the loss at the origin.
> - $\mu_2$ — the second largest eigenvalue of the negative gradient of the loss at the origin.
> - $u_1$ — the eigenvector of the negative gradient of the loss at the origin belonging to $\mu_1$.

## Remarks

- This is Assumption 5.5 of [[li2021towards]]: the unique top eigenvalue makes the first phase of the gradient flow trajectory start along the one direction $u_1 u_1^\top$, and its eigengap $\mu_1 - \mu_2$ sets the rate at which the trajectory leaves that direction.
- The source says the condition "could be removed with a more refined analysis" (footnote 2 of [[li2021towards]]).
- It restricts the loss at one point, the origin; it says nothing about the rest of the domain.
