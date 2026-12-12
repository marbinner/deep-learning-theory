---
type: assumption
summary: The width of every hidden layer is at least a threshold that the statement using the condition fixes.
axis: regime
source: "[[entezari2022role]]"
locator: "Conjecture 1"
review: draft
---

The width $m$ of every hidden layer is at least a threshold $m_{\min}$ that the statement using this condition fixes. The threshold is part of the statement and is not a number that this note records: the statement says what $m_{\min}$ depends on, and every network narrower than $m_{\min}$ is outside the condition.

```quote
Then, there exists a width $h>0$ such that for any network $f(\theta)$ of width at least $h$ the following holds: There exist a set of solutions $\mathcal{S}\subseteq\mathbb{R}^{k}$ and a function $Q:\mathcal{S}\rightarrow\mathcal{P}$ such for any $\theta_{1},\theta_{2}\in\mathcal{S}$, $B(P(\theta_{1},Q(\theta_{1})),\theta_{2})\approx 0$ and with high probability over an SGD solution $\theta$, we have $\theta\in\mathcal{S}$.
```

> [!notation]
> - $m_{\min}$ — the width threshold above which the condition holds.

## Remarks

- The condition is on the width alone. A statement under it says what else it needs of the data, the architecture and the training.
- It is weaker than [[Wide hidden layers]], which takes the width to infinity, and it does not say that $m_{\min}$ is small: in the theorem of [[entezari2022role]] the width needed for a given accuracy grows exponentially with the input dimension.
