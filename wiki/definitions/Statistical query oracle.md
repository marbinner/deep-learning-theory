---
type: definition
kind: procedure
summary: "The oracle of the statistical query model: asked for the expectation of a bounded function of an example and a tolerance, it returns some value within that tolerance of the expectation."
axis: algorithm
source: "[[reyzin2020statistical]]"
locator: "Definitions 2 and 3"
review: draft
---

A **statistical query** is a pair of a function $q$ of an example, with values in $\{-1, 1\}$, and a tolerance $\tau \ge 0$. The **statistical query oracle** $\mathrm{SQ}(q, \tau)$ returns any value within $\tau$ of the expectation of $q$ over the data distribution, so that its answer $\hat v$ satisfies

$$ \lvert \hat v - \mathbb{E}_{(x,y) \sim \mathcal{D}}[q(x,y)] \rvert \le \tau . $$

The oracle may answer any value in that range, so the answer carries no information beyond the tolerance, and a learner that has only this oracle never sees the sample.

```quote
A statistical query is a pair $(q,\tau)$ with

- $q$: a function $q:X\times\{-1,1\}\rightarrow\{-1,1\}$.

- $\tau$: a tolerance parameter $\tau\geq 0$.

[...]

The statistical query oracle, SQ$(q,\tau)$, when given a statistical query, returns any value in the range:

$$\left[\mathbf{E}_{x\sim D}[q(x,c(x)]-\tau,\mathbf{E}_{x\sim D}[q(x,c(x)]+\tau\right].$$
```

> [!notation]
> - $q$ — the query function of a statistical query: a function of an example with values in $\{-1, 1\}$.
> - $\tau$ — the tolerance of a statistical query: the largest error of an answer.
> - $\hat v$ — the answer that the oracle gives to a statistical query.
> - $\mathrm{SQ}$ — the statistical query oracle: the map from a query function and a tolerance to an answer within that tolerance.
> - $\delta$ — the failure probability of the simulation of the oracle from a sample.

## Remarks

- The definition is Kearns's model, as the survey of [[reyzin2020statistical]] states it (Definitions 2 and 3). The survey writes the data distribution as `D` and the label as `c(x)`; this note uses the wiki's $\mathcal{D}$ for the distribution of an example and writes the query as a function of the pair $(x, y)$.
- The survey states the query as a function with values in $\{-1, 1\}$. [[Statistical query algorithm (definition)]] states it as any bounded function of an example, which is the form that the lower bounds for neural network training use; the two agree on the oracle's guarantee, and this note follows the survey.
- A learner whose queries are answered by this oracle is a [[Statistical query algorithm (definition)|statistical query algorithm]]. The definition of the oracle says nothing about how the learner uses the answers, and the lower bounds of the framework are bounds on the number of queries and on their tolerance.
- The survey notes that a statistical query algorithm can be simulated from a sample: $O(\log(k/\delta)/\tau^2)$ examples per query suffice for $k$ queries, by Hoeffding's bound (Section 2.1). That is the direction in which a sample gives an oracle, and it is why the model is a restriction of PAC learning.