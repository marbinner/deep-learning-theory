---
type: assumption
summary: "The entropy-regularization temperature times the log density ratio between the soft-optimal policy and the behavior policy is at most the minimum reward."
axis: target
source: "[[uehara2023offline]]"
locator: "Assumption 2"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

In a [[Discounted Markov decision process]] with minimum reward $R_{\min}$, behavior policy $\beta$ and temperature $\alpha>0$, the soft-optimal policy $g_\alpha^\star$ satisfies the **temperature condition** when

$$\alpha\log\left\lVert \frac{g_\alpha^\star}{\beta}\right\rVert_\infty\leq R_{\min}.$$

```quote
Our next assumption ensures $q^{\star}_{\alpha}\geq 0$, which also guarantees that $l^{\star}_{\alpha}\geq 0$.

#### Assumption 2 .

Suppose $\alpha\log\|\pi^{*}_{\alpha}/\pi_{b}\|_{\infty}\leq R_{\min}$.

Assumption 2 can be satisfied by rescaling reward (i.e., rescaling $R_{\min}$) as long as $\|\pi^{*}_{\alpha}/\pi_{b}\|_{\infty}$ is finite. Hence, it is very mild. Putting Lemma 1 together with our assumptions we have the following.
```

> [!notation]
> - $\alpha$ — the temperature of the entropy regularization.
> - $g_\alpha^\star$ — the optimal policy for the entropy-regularized objective at temperature `\alpha`.
> - $\beta$ — the behavior policy that collected the batch.
> - $R_{\min}$ — the lower bound on the reward.
## Remarks

- The source writes the soft-optimal policy as `\pi^{*}_{\alpha}` and the behavior policy as `\pi_{b}`; this note writes them $g_\alpha^\star$ and $\beta$, because $\pi$ is the circle constant.
- The source says this can be satisfied by rescaling the reward, i.e. rescaling $R_{\min}$, whenever the density ratio $\lVert g_\alpha^\star/\beta\rVert_\infty$ is finite; it ensures the soft action-value function and its dual are nonnegative (Section 4.1).
- It enters the MSQP guarantee of [[Minimax soft-Q-learning learns under partial coverage with only realizability]] as one of the paper's Assumptions 1 and 2.