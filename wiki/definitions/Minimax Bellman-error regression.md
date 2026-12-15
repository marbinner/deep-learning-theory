---
type: definition
kind: procedure
summary: "An offline value-based algorithm that minimizes over a value class the worst-case excess of its empirical Bellman squared error over that of an auxiliary class."
axis: [algorithm, objective]
source: "[[chen2019information]]"
locator: "Section 3.1, Equation (6)"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

**Minimax Bellman-error regression** is an offline value-based procedure for a [[Discounted Markov decision process]] on a batch $D$ and two function classes $\mathcal{F},\mathcal{G}$. It returns

$$\hat f\in\arg\min_{f\in\mathcal{F}}\sup_{g\in\mathcal{G}}\bigl(\mathcal{R}_D(f;f)-\mathcal{R}_D(g;f)\bigr),$$

where $\mathcal{R}_D(f;f')=\frac{1}{\lvert D\rvert}\sum_{(s,a,r,s')\in D}(f(s,a)-r-\gamma\max_{a'}f'(s',a'))^2$ is the empirical squared Bellman backup loss, and outputs the greedy policy of $\hat f$. The second term estimates the conditional variance of the Bellman backup, so the difference approximates the squared Bellman error of $f$.

```quote
A good approximation to $\|f-\mathcal{T}f\|_{2,\mu}^{2}$ from data is then
$\sup_{g\in\mathcal{G}}\mathcal{L}_{D}(f;f)-\mathcal{L}_{D}(g;f).$
This suggests that we can simply run the following optimization problem to find $f\in\mathcal{F}$ that approximates $Q^{\star}$:

$\displaystyle\inf_{f\in\mathcal{F}}\sup_{g\in\mathcal{G}}\mathcal{L}_{D}(f;f)-\mathcal{L}_{D}(g;f).$

(6)
```

> [!notation]
> - $D$ — the batch dataset of transitions.
> - $\mathcal{R}_D$ — the empirical squared Bellman backup loss on `D`.
> - $\mathcal{S}$ — the finite state space.
> - $r$ — the reward
> - $\mathcal{G}$ — the auxiliary class of Bellman backups.

## Remarks

- The source writes the auxiliary function as `g` and the loss as `\mathcal{R}_{D}`; this note writes the auxiliary function as $g$ and keeps the loss notation.
- When $\mathcal{G}=\mathcal{F}$ the procedure is closely related to [[Fitted Q-iteration]]: the source's Proposition 1 shows that an exact minimizer of Equation (6) is a fixed point of FQI, and that when FQI oscillates no fixed point exists and the minimax objective is positive.
- The source calls it also the minimax variant or modified Bellman residual minimization, citing Antos et al. (2008).