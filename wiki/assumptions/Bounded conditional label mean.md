---
type: assumption
summary: For the squared loss, the conditional mean of the label given the input is bounded almost surely.
axis: target
source: "[[chizat2022mean]]"
locator: "Section 5.1, Proposition 5.1"
review: draft
---

The data distribution is on inputs $x$ and real labels $y$, and the conditional mean of the label satisfies $|\mathbb{E}[y\mid x]|\le M_y$ almost surely for some constant $M_y>0$.

> [!notation]
> - $M_y$ — the bound on the conditional mean of the label.

```quote
Moreover Assumption 3 is satisfied when:

- –

$\ell$ is the logistic loss. Then we have $\rho_{\tau}\geq\frac{\lambda}{\tau}e^{-2K/\tau}$, or

- –

$\ell$ is the square loss and $|\mathbf{E}[y|z]|\leq K^{\prime}$ a.s. Then we have $\rho_{\tau}\geq\frac{\lambda}{\tau}e^{-2K(K+K^{\prime})/\tau}$.
```

## Remarks

- The source writes the input as `z` and the bound as `K'`; here the input is $x$ and the bound is $M_y$. The quote is the condition on the squared-loss branch of Proposition 5.1 that yields the explicit log-Sobolev lower bound; it is not needed for the logistic-loss branch, where the derivative of the loss is already bounded by one.
- The assumption is on the target only: it permits unbounded inputs and unbounded labels whose conditional mean is bounded, and it fails for a target whose conditional mean grows without bound.
