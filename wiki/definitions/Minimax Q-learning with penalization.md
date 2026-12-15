---
type: definition
kind: procedure
summary: "An offline algorithm that estimates the optimal action-value function by a penalized minimax Bellman problem and returns a greedy policy on the batch action support."
axis: [algorithm, objective]
source: "[[uehara2023offline]]"
locator: "Section 3.2, Equations (7) and (8), Algorithm 2"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

**Minimax Q-learning with penalization** (MQP) is an offline value-based algorithm for a [[Discounted Markov decision process]] on a batch $D$ and function classes $\mathcal{Q},\mathcal{Z}$. It returns the greedy policy on the support of the behavior policy $\beta$ with respect to an estimated action-value function:
$$\hat Q_0\in\arg\min_{Q\in\mathcal{Q}}\max_{z\in\mathcal{Z}}\mathbb{E}_{D}\left[\frac12 Q(s,a)^2+\bigl\{\gamma\max_{a'}Q(s',a')+r-Q(s,a)\bigr\}z(s,a)\right],$$
$$\hat g_0(a\mid s)=\arg\max_{a:\,\beta(a\mid s)>0}\hat Q_0(s,a).$$
Here $\mathbb{E}_D$ is the sample average over the batch of transitions and $\beta$ is the behavior policy that collected it.

```quote
Next, again using the method of Lagrange multipliers, (6) is transformed into

$\displaystyle\textstyle\min_{q}\max_{l}L_{0}(q,l),\,L_{0}(q,l):=\mathbb{E}[q^{2}(s,a)/2+\{\gamma\max_{a^{\prime}}q(s^{\prime},a^{\prime})+r-q(s,a)\}l(s,a)].$

(7)

Note $L_{0}$ is the limit of $L_{\alpha}$ as $\alpha\to 0$.

Our MQP algorithm, specified in Algorithm 2, similarly approximates this formulation by replacing expectations with sample averages and restricting optimization to function classes with bounded complexity. Our final policy is greedy with respect to the learned Q-function but restricting to the support of the offline data in order to avoid exploiting regions not covered by the offline data.

Algorithm 2 MQP (Minimax $Q^{\star}$-learning with Penalization)

1:

Require: Models $\mathcal{Q},\mathcal{L}\subset[{\mathcal{S}}\times\mathcal{A}\to\mathbb{R}^{+}]$.

2:

Estimate $q^{\star}$ as follows:

$\displaystyle\hat{q}_{0}\in\argmin_{q\in\mathcal{Q}}\max_{l\in\mathcal{L}}\mathbb{E}_{n}[q^{2}(s,a)/2+\{\gamma\max_{a^{\prime}}q(s^{\prime},a^{\prime})+r-q(s,a)\}l(s,a)].$

(8)

3:

Estimate the optimal policy: $\hat{\pi}_{0}(a\mid s)=\argmax_{a:\pi_{b}(a\mid s)>0}\hat{q}_{0}(s,a).$
```

> [!notation]
> - $D$ — the batch dataset of transitions.
> - $\mathcal{Q}$ — the class of candidate action-value functions.
> - $\beta$ — the behavior policy that collected the batch.
> - $Q$ — a candidate action-value function in the class Q.
> - $z$ — a dual Lagrange multiplier function in `\mathcal{Z}`.
> - $a'$ — an action at the next state `s'`.
> - $g$ — a policy of the MDP.
> - $\mathcal{Z}$ — the class of dual functions.
> - $\alpha$ — the temperature of the entropy regularization.

## Remarks

- The source writes a policy as `\pi`, the behavior policy as `\pi_b` and the dual function as `l`; this note writes them $g$, $\beta$ and $z$, because $\pi$ is the circle constant and $\ell$ the loss on one example.
- MQP is the limit of the MSQP formulation as the temperature $\alpha$ goes to zero; the greedy step is restricted to actions in the support of the behavior policy to avoid unobserved actions.