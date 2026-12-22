---
type: assumption
axis: data
summary: No transition is too unlikely, the next token depends on its parent, the prior does not change when symbols are renamed, and a fixed share of the positions has a parent. One constant gamma sets all the margins.
source: "[[nichani2024transformers]]"
locator: "Section 4.1, Assumptions 1 and 2"
review: draft
---

In [[Random sequences with a latent causal tree]] there is a constant $\gamma>0$ such that, for almost every matrix $P$ that the prior can draw:

- **no transition is too unlikely:** $P_{ss'}>\gamma/q$ for all symbols $s,s'$;
- **the parent matters:** $\sum_{s}\lVert P_{s}-\mu_P\rVert^2\ge\gamma^2/q$, where $P_{s}$ is row $s$ of $P$, so one step of the chain does not lead straight to the stationary distribution.

The prior itself has two properties. Renaming the symbols does not change it, and its mean is the matrix in which every entry is $1/q$. Finally, at least a share $\gamma$ of the positions has a parent.

```quote
There exists $\gamma>0$ such that almost surely over the draw of $\pi$: (Transition lower bounded): $\min_{s,s^{\prime}}\pi(s^{\prime}\mid s)>\gamma/S$. (Non-degeneracy of chain): The chain does not immediately mix to the stationary measure $\mu_{\pi}$ in one step: [...] The final two assumptions imply that the marginal distributions of $\pi(s^{\prime}\mid s)$ are equal for any $s^{\prime}\neq s$, and likewise for $\pi(s\mid s)$, and that these distributions have mean $1/S$.
```

> [!notation]
> - $\gamma$ — the margin of the conditions on the data, a positive constant.

## Remarks

- The source notes that the conditions on $P$ hold with probability 0.99 for some constant $\gamma$ if the rows of $P$ are independent draws from a Dirichlet distribution with a constant parameter.
- The symmetry is used in the analysis of training: with it, the expected gradient treats all symbols alike.
- The first condition excludes deterministic rules. The source names one as an example of the task, a list of inputs and outputs of one function (Section 2.3). The condition does not hold for that example, so the theorem that uses it covers noisy versions only.
