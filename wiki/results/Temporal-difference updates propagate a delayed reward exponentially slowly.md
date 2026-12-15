---
type: result
summary: With a zero-initialized Q-table and a terminal delayed reward, a state-action pair i steps before the reward gets its first update no earlier than episode i, and eligibility traces decay propagation exponentially.
kind: theorem
rigor: proved
provenance: published
source: "[[arjona2019rudder]]"
locator: "Appendix A3.3, Theorem A8"
assumes: []
independent-of: [data, architecture, objective]
uses: ["[[Delayed reinforcement]]"]
shows: []
quantity: []
models: []
architectures: []
review: draft
---

Consider a finite episodic MDP with a $Q$-table initialized to zero and a delayed reward that is zero before the end of the episode. For a state-action pair $i$ steps before the delayed reward, the $Q$-value receives its first update no earlier than at episode $i$, with value $\eta^{i+1} r$ at that episode, where $\eta$ is the learning rate (the source writes `\alpha`) and $r$ is the reward of the first episode. With eligibility traces of parameter $\lambda_{\mathrm{tr}}\in[0,1)$, a reward propagated $k$ steps back is decayed by $(\gamma\lambda_{\mathrm{tr}})^k$, where $\gamma$ is the discount factor. Thus temporal-difference learning propagates information about a delayed reward exponentially slowly in the number of delay steps.

```quote
#### Theorem A8 .

For initialization $q^{0}(s_{t},a_{t})=0$ and
delayed reward with $r_{t}=0$ for $t\leqslant T$,
$q(s_{T-i},a_{T-i})$ receives its
first update not earlier than at episode $i$ via
$q^{i}(s_{T-i},a_{T-i})=\alpha^{i+1}r_{T+1}^{1}$,
where $r_{T+1}^{1}$ is the reward of episode 1.
Eligibility traces with $\lambda\in[0,1)$
lead to an exponential decay of $(\gamma\lambda)^{k}$ when the reward
is propagated $k$ steps back.
```

> [!notation]
> - $T$ — the episode horizon.
> - $Q$ — the action-value function estimated by the table.
> - $s$ — a state.
> - $a$ — an action.
> - $r$ — the reward received at the end of the episode.
> - $\lambda_{\mathrm{tr}}$ — the eligibility-trace parameter; the source writes `\lambda`.
> - $\gamma$ — the discount factor.

## Proof

The source proves the result in Appendix A3.3 by unrolling the temporal-difference update from the terminal delayed reward with a zero-initialized table and showing that the value at distance $i$ first receives a non-zero update at episode $i$, while an eligibility trace multiplies each backward step by $\gamma\lambda_{\mathrm{tr}}$ ([[arjona2019rudder]], Appendix A3.3).

## Remarks

- The theorem describes the speed at which a temporal-difference estimate propagates a reward backward; it is not a lower bound on the number of samples needed to identify which action produced the reward. The paper's own introduction makes the corresponding mechanisms explicit ([[arjona2019rudder]], Section 1).
- The condition that the table starts at zero and that no reward arrives before the end is what the theorem states; the bounds on the rate as a sample complexity of optimal control are left open.
