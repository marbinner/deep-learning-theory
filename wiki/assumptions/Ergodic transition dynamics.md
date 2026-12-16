---
type: assumption
summary: The Markov chain induced by the fixed policy's transition probabilities is ergodic and has a unique stationary distribution.
axis: data
source: "[[wang2025towards]]"
locator: "Section 3.1"
review: draft
---

In a [[Discounted Markov reward process]], the transition probability $\mathsf{P}$ defines a Markov chain that is ergodic. It therefore has a unique stationary distribution $\mu:\mathcal{S}\to[0,1]$ over the finite state space $\mathcal{S}$.

```quote
Note that $p$ defines a Markov chain.
Assuming the chain is ergodic, there exists a unique and well-defined stationary distribution $\mu:\mathcal{S}\to[0,1]$.
```

> [!notation]
> - $\mathsf{P}$ — the transition probability of the Markov reward process; the source writes it `p`.
> - $\mu$ — the unique stationary distribution of the ergodic chain.
> - $\mathcal{S}$ — the finite state space.

## Remarks

- The condition is on the transition dynamics of the fixed policy. It ensures that the stationary distribution $\mu$, and therefore the mean square value error, is well defined.
- The source states the ergodicity assumption in Section 3.1 for the whole policy-evaluation analysis; the paper does not claim the results hold for periodic or reducible chains.
