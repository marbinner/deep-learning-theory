---
type: assumption
aliases: [Separability at some time of training]
summary: At some time of training the loss is so small that every training example is classified correctly.
axis: trajectory
source: "[[lyu2020gradient]]"
locator: "Section 4.1, Assumption (A4)"
uses: ["[[Exponential loss]]"]
review: draft
---

There is a time $t_0$ at which the training loss is below the loss of one example at margin zero. For the [[exponential loss]] this is

$$\mathcal{L}(\theta_{t_0}) < 1 .$$

Every training example then has a loss below one and so a positive margin: at time $t_0$ the network classifies the whole training set correctly.

> [!notation]
> - $t_0$ — the time from which the training loss is below the threshold.

```quote
(A4). (Separability). There exists a time $t_{0}$ such that $\mathcal{L}({\bm{\theta}}(t_{0}))<1$. [...] (A4) is a separability assumption: the condition $\mathcal{L}({\bm{\theta}}(t_{0}))<1$ ensures that $\ell(y_{n}\Phi({\bm{\theta}}(t_{0});{\bm{x}}_{n}))<1$ for all $n\in[N]$, and thus $y_{n}\Phi({\bm{\theta}}(t_{0});{\bm{x}}_{n})>0$, meaning that $\Phi$ classifies every ${\bm{x}}_{n}$ correctly.
```

## Remarks

- The condition is about the run and not about the setup: a result under it says what training does after it has separated the training set, and not whether it gets there.
- For other losses the source replaces this condition by one with another threshold (its Appendix A).
