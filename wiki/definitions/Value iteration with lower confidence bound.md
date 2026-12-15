---
type: definition
kind: procedure
summary: "An offline tabular value-iteration algorithm that subtracts a confidence penalty from empirical Bellman backups, splits the batch across iterations and keeps monotone improvements."
axis: [algorithm, objective]
source: "[[rashidinejad2021bridging]]"
locator: "Section 5.1, Algorithm 3, Equations (17) to (19)"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

**Value iteration with lower confidence bound** (VI-LCB) is an offline tabular value-iteration algorithm for a finite [[Discounted Markov decision process]] with batch $D$ and confidence level $\delta$. It splits $D$ randomly into $T+1$ sets of size $n_0$ each, where $T=\log n/(1-\gamma)$ and $n=\lvert D\rvert$, initializes $Q_0=V_0=0$ and a policy from the empirical action counts, and at iteration $q=1,\dots,T$ sets
$$\rho_q(s,a)=V_{\max}\sqrt{\frac{c_{\mathrm{conf}}}{c_q(s,a)\vee1}},\qquad Q_q(s,a)=r_q(s,a)-\rho_q(s,a)+\gamma\sum_{s'}P^q_{s,a}(s')V_{q-1}(s'),$$
with $c_{\mathrm{conf}}=2000\log\bigl(2(T+1)\lvert\mathcal{S}\rvert\lvert\mathcal{A}\rvert/\delta\bigr)$ and empirical reward $r_q$, transition $P^q_{s,a}$ and count $c_q$ from the $q$-th split. It sets $V_q^{\mathrm{mid}}(s)=\max_aQ_q(s,a)$, keeps the new value and greedy policy at a state only if $V_q^{\mathrm{mid}}(s)>V_{q-1}(s)$, and returns the final policy.

```quote
Note, however, with offline data, we do not have access to the expected reward $r(s,a)$ and the true transition dynamics $P_{s,a}$.
One can naturally replace them with the empirical counterparts $\hat{r}(s,a)$ and $\hat{P}_{s,a}$ estimated from offline data $\mathcal{D}$, and arrive at the empirical value iteration: [...] Mimicking the algorithmic design for MABs and CBs, we can subtract a penalty function $b(s,a)$ from the $Q$ update as the finishing touch, which yields the value iteration algorithm with LCB:

$\displaystyle Q(s,a)$
$\displaystyle\mapsfrom\hat{r}(s,a)-b(s,a)+\gamma\hat{P}_{s,a}\cdot V,\qquad\text{for all }(s,a),$

(17)

$\displaystyle V(s)$
$\displaystyle\mapsfrom\max_{a}Q(s,a),\qquad\text{for all }s.$

(18)
```

> [!notation]
> - $D$ — the batch dataset of transitions.
> - $\delta$ — the confidence or failure probability of the guarantee.
> - $T$ — the number of lower-confidence-bound iterations.
> - $n_0$ — the size of each split of the batch.
> - $q$ — an iteration index of the algorithm, from one to T.
> - $Q_q$ — the action-value estimate at iteration q.
> - $V_q$ — the value estimate at iteration q.
> - $r_q$ — the empirical reward at iteration q.
> - $P^q$ — the empirical transition kernel from the q-th split.
> - $c_q$ — the visit count in the q-th split.
> - $\rho_q$ — the lower-confidence penalty at iteration q.
> - $c_{\mathrm{conf}}$ — the logarithmic confidence constant of the penalty.
> - $g$ — a policy of the MDP.

## Remarks

- The source writes the dataset as `\mathcal{D}`, the sample size as `N`, the policy as `\pi` and the state count as `S`; this note writes them $D$, $n$, $g$ and $\lvert\mathcal{S}\rvert$, because $\mathcal{D}$ is the data distribution, $\mathcal{S}$ the state space and $\pi$ the circle constant.
- The source notes that data splitting is an analysis device not needed in practice, and that the monotone step saves a factor of $1/(1-\gamma)$ in the sample complexity; its update rule is Equation (17), with the penalty of Equation (19).