---
type: definition
kind: quantity
summary: "The largest expected loss over a pre-defined set of groups of the data distribution: the risk of the worst group."
source: "[[sagawa2020distributionally]]"
locator: "Equation (3)"
review: draft
---

Let the training distribution be a mixture of $m$ groups with parts $D_g$ indexed by $g \in \mathcal{G}$, and let $\ell$ be the loss. The **worst-group risk** of a model is

$$\mathcal{R}(\theta) = \max_{g \in \mathcal{G}}\ \mathbb{E}_{(x,y)\sim D_g}\bigl[\ell(\theta; (x,y))\bigr],$$

the largest expected loss over the groups: because the worst-case risk over all mixtures of the groups is a linear program whose optimum is attained at a vertex, it equals this maximum over the groups of the expected loss of each ([[sagawa2020distributionally]], Equation 3). Its empirical version, the maximum over the groups of the empirical risk of each group, is what group DRO minimizes; the difference between the two is the worst-group generalization gap $\delta = \mathcal{R}(\theta) - \hat{\mathcal{R}}(\theta)$. The worst-group accuracy is the same quantity for the $0$–$1$ loss, and is what [[liu2021just]] measures.

```quote
Because the optimum of a linear program is attained at a vertex, the worst-case risk (2) is equivalent to a maximum over the expected loss of each group, [...] Group DRO learns models with good worst-group training loss across groups. This need not imply good worst-group test loss because of the worst-group generalization gap $\delta:=\mathcal{R}(\theta)-\hat{\mathcal{R}}(\theta)$.
```

> [!notation]
> - $D_g$ — the part of the data distribution of one group, $g \in \mathcal{G}$, written `P_g` in the source; the symbol `P` for the whole training distribution belongs to [[Groups given by label and spurious attribute]].
> - $\mathcal{R}(\theta)$ — the worst-group risk: the largest expected loss over the groups, of the model with parameters $\theta$.
> - $\hat{\mathcal{R}}(\theta)$ — the worst-group empirical risk: the largest empirical risk over the groups.
> - $\delta$ — the worst-group generalization gap: the worst-group risk minus the worst-group empirical risk.

## Remarks

- The groups are part of the setup: the worst-group risk says nothing about which splits of the data count, and the splits the sources use are the combinations of a label and a spurious attribute ([[Groups given by label and spurious attribute]]).
- A model with low average risk can have high worst-group risk: on Waterbirds, CelebA and MultiNLI, ERM models attain near-perfect worst-group training accuracy but worst-group test accuracies of $60.0\%$, $41.1\%$ and $65.7\%$ ([[Training to convergence lets both ERM and group DRO fail on the worst group]]).