---
type: definition
kind: procedure
summary: "An offline algorithm that estimates an entropy-regularized optimal action-value function by a penalized minimax saddle-point problem and returns its softmax policy."
axis: [algorithm, objective]
source: "[[uehara2023offline]]"
locator: "Section 3.1, Equations (4) and (5), Algorithm 1"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

**Minimax soft-Q-learning with penalization** (MSQP) is an offline value-based algorithm for a [[Discounted Markov decision process]] on a batch $D$ and function classes $\mathcal{Q},\mathcal{Z}$. For a temperature $\alpha>0$, it returns the softmax policy of an estimated soft action-value function:
$$\hat Q_\alpha\in\arg\min_{Q\in\mathcal{Q}}\max_{z\in\mathcal{Z}}\mathbb{E}_{D}\left[\frac12 Q(s,a)^2+\bigl\{\gamma J_{\alpha,\beta}(Q)(s')+r-Q(s,a)\bigr\}z(s,a)\right],$$
where $J_{\alpha,\beta}(Q)(s')=\alpha\log\sum_{a'}\exp(Q(s',a')/\alpha)\beta(a'\mid s')$, and returns
$$\hat g_\alpha(a\mid s)=\operatorname{softmax}\!\left(\hat Q_\alpha(s,\cdot)/\alpha+\log\beta(\cdot\mid s)\right)(a).$$
Here $\mathbb{E}_D$ is the sample average over the batch of transitions and $\beta$ is the behavior policy that collected the batch.

```quote
Then, using the method of Lagrange multipliers, (2) is transformed into

$\displaystyle\textstyle\min_{q}\max_{l}L_{\alpha}(q,l),\quad L_{\alpha}(q,l):=\mathbb{E}\left[q^{2}(s,a)/2+\{\gamma\Omega_{\alpha,\pi_{b}}(q)(s^{\prime})+r-q(s,a)\}l(s,a)\right].$

(4)

Being motivated by the above formulation, our MSQP algorithm, specified in Algorithm 1, approximates this formulation by replacing expectations with sample averages and restricting optimization to function classes with bounded complexity.

Algorithm 1 MSQP (Minimax Soft-Q-learning with Penalization)

1:

Require: Parameter $\alpha\in\mathbb{R}^{+}$, Models $\mathcal{Q},\mathcal{L}\subset[{\mathcal{S}}\times\mathcal{A}\to\mathbb{R}^{+}]$.

2:

Estimate $q^{\star}_{\alpha}$ as follows:

$\displaystyle\hat{q}_{\alpha}\in\argmin_{q\in\mathcal{Q}}\max_{l\in\mathcal{L}}\mathbb{E}_{n}[q^{2}(s,a)/2+\{\gamma\Omega_{\alpha,\pi_{b}}(q)(s^{\prime})+r-q(s,a)\}l(s,a)].$

(5)

3:

Estimate the soft optimal policy: $\textstyle\hat{\pi}_{\alpha}=\mathrm{softmax}(\hat{q}_{\alpha}/\alpha+\log\pi_{b}).$
```

> [!notation]
> - $D$ — the batch dataset of transitions.
> - $\mathcal{Q}$ — the class of candidate action-value functions.
> - $\alpha$ — the temperature of the entropy regularization.
> - $\beta$ — the behavior policy that collected the batch.
> - $Q$ — a candidate action-value function in the class Q.
> - $z$ — a dual Lagrange multiplier function in `\mathcal{Z}`.
> - $J_{\alpha,\beta}$ — the soft Bellman-average operator `J_{\alpha,\beta}(Q)(s')=\alpha\log\sum_{a'}\exp(Q(s',a')/\alpha)\beta(a'\mid s')`.
> - $a'$ — an action at the state `s'`.
> - $g$ — a policy of the MDP.
> - $\mathcal{Z}$ — the class of dual functions.
> - $\operatorname{softmax}$ — the softmax map from action scores to a probability distribution.

## Remarks

- The source writes a policy as `\pi`, the behavior policy as `\pi_b`, the dual function as `l`, and the soft average operator as `\Omega_{\alpha,\pi_b}`; this note writes them $g$, $\beta$, $z$ and $J_{\alpha,\beta}$, because $\pi$ is the circle constant, $\ell$ the loss on one example and $\Omega$ an order of growth.
- The source introduces the Lagrange formulation from the constrained minimization of the squared action value under the soft Bellman equation, and notes that the inner maximization is available in closed form when $\mathcal{Z}$ is a linear or RKHS class.