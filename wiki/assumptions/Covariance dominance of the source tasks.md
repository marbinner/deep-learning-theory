---
type: assumption
summary: The input covariance of every source task dominates that of the target task, so every direction the target uses is present in each source task.
axis: data
source: "[[du2021fewshot]]"
locator: "Assumption 4.2"
review: draft
---

Let $\Sigma_j$ be the covariance of the inputs of task $j$, for the $T$ source tasks and the target task $0$, and let every task have mean-zero inputs. Then there is a constant $\zeta > 0$ such that

$$\Sigma_j \succeq \zeta\, \Sigma_0 \qquad \text{for every source task } j \in [T],$$

in the positive semidefinite order.

```quote
There exists $c>0$ such that $\Sigma_{t}\succeq c\cdot\Sigma_{T+1}$ for all $t\in[T]$. [...] Assumption 4.2 says that every direction spanned by $\Sigma_{T+1}$ should also be spanned by $\Sigma_{t}$ ($t\in[T]$), and the parameter $c$ quantifies how “easy” it is for $\Sigma_{t}$ to cover $\Sigma_{T+1}$.
```

> [!notation]
> - $T$ — the number of training tasks.
> - $\zeta$ — how strongly the covariance of a source task dominates that of the target task.

## Remarks

- The source writes the target task as `T+1`, its covariance as `\Sigma_{T+1}` and the constant as `c`. This note writes the target as task $0$, as [[Two-stage transfer learning (definition)]] does, and the constant as $\zeta$, because `c` is the output dimension in [[Deep linear network (definition)]].
- The condition lets the source tasks have input distributions different from each other and from the target; only the domination by each source covariance is required. It is weaker than a common input distribution, which [[Common input distribution across tasks]] assumes.
- The risk bound of [[Representation learning gives a fast rate on a new task in a low-rank linear model]] is proportional to $1/\zeta$: a larger $\zeta$ makes the coverage of the target easier.
