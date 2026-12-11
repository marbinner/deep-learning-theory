---
type: definition
kind: quantity
summary: The excess risk on a new task of a predictor learned through a shared representation over the true composite.
source: "[[tripuraneni2020theory]]"
locator: "Section 2.1, Eq. (4)"
review: draft
---

For a new task with distribution $\mathcal{D}_0$, the **transfer learning risk** of an estimate $(\hat f_0,\hat g)$ is

$$\operatorname{TR}(\hat f_0,\hat g)=R_0(\hat f_0\circ\hat g)-R_0(f_0^\star\circ g^\star),$$

where

$$R_0(f\circ g)=\mathbb{E}_{(x,y)\sim\mathcal{D}_0}\bigl[\ell(f\circ g(x),y)\bigr]$$

is the risk on the new task and $(f_0^\star,g^\star)$ is the true composite.

```quote
We gauge the efficacy of the estimator $(\hat{f}_{0},\mathbf{\hat{h}})$ by its excess risk on the new task, which we refer to as the transfer learning risk: [...] Here $R_{\text{test}}(\cdot,\cdot)=\mathbb{E}[\hat{R}_{\text{test}}(\cdot,\cdot)]$ is the population risk for the new task and the population risk over the $t$ training tasks is similarly defined
```

> [!notation]
> - $\operatorname{TR}(\hat f_0,\hat g)$ — the transfer learning risk.
> - $g$ — the shared representation.
> - $R_0$ — the risk on the new task.
> - $\mathcal{D}_0$ — the distribution of the new task.
> - $g^\star$ — the true shared representation.

## Remarks

- The source writes the new task's population risk as `R_test` and its distribution as $\mathbb{P}_0$. This note writes $R_0$ and $\mathcal{D}_0$.