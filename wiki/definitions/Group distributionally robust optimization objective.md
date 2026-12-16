---
type: definition
kind: procedure
summary: The training objective that minimizes the worst-case expected loss over all mixtures of a set of known groups, equal to the maximum over the groups of the expected loss of each.
axis: [objective, algorithm]
source: "[[sagawa2020distributionally]]"
locator: "Equations (2) and (4)"
review: draft
---

Let the training distribution be a mixture of $m$ groups $P_g$ indexed by $\mathcal{G}$, as in [[Groups given by label and spurious attribute]], and let $\mathcal{Q}$ be the set of all mixtures of the groups, $\mathcal{Q} = \{\sum_{g=1}^m q_g P_g : q \in \Delta_m\}$, where $\Delta_m$ is the probability simplex. The **group distributionally robust optimization objective** (group DRO) minimizes the worst-case expected loss over $\mathcal{Q}$,

$$\min_{\theta \in \Theta}\ \Bigl\{\mathcal{R}(\theta) := \sup_{Q \in \mathcal{Q}}\ \mathbb{E}_{(x,y)\sim Q}\bigl[\ell(\theta; (x,y))\bigr]\Bigr\},$$

which equals the [[Worst-group risk]] of the model, and its empirical version trains on the sample by minimizing the worst-group empirical risk,

$$\hat{\theta}_{\text{DRO}} := \arg\min_{\theta \in \Theta}\ \Bigl\{\hat{\mathcal{R}}(\theta) := \max_{g \in \mathcal{G}}\ \mathbb{E}_{(x,y)\sim \hat{P}_g}\bigl[\ell(\theta; (x,y))\bigr]\Bigr\},$$

where $\hat{P}_g$ is the empirical distribution of the training points of group $g$ ([[sagawa2020distributionally]], Equations 2 and 4). [[liu2021just]] writes the same empirical objective as $J_{\text{group-DRO}}(\theta) = \max_g \frac{1}{N_g}\sum_{i \mid g_i = g} \ell(x_i, y_i; \theta)$, with $N_g$ the number of training points of group $g$.

> [!notation]
> - $\mathcal{Q}$ — the uncertainty set: all mixtures of the group distributions, indexed by $q$ in the simplex $\Delta_m$.
> - $q$ — the weights of the mixture: a point of the simplex $\Delta_m$.
> - $\Delta_m$ — the $(m-1)$-dimensional probability simplex: the set of $m$ non-negative weights summing to one.
> - $\hat{P}_g$ — the empirical distribution of the training points of group $g$.
> - $\mathcal{R}(\theta)$ — the worst-group risk: the largest expected loss over the groups, of the model with parameters $\theta$.
> - $\hat{\mathcal{R}}(\theta)$ — the worst-group empirical risk: the largest empirical risk over the groups.
> - $Q$ — one distribution of the uncertainty set $\mathcal{Q}$; the training distribution is the mixture of the groups that [[Groups given by label and spurious attribute]] declares.
> - $J$ — the group DRO training objective of [[liu2021just]], the maximum over the groups of the empirical risks.
> - $N_g$ — the number of training points of group $g$.

```quote
We define the uncertainty set $\mathcal{Q}$ as any mixture of these groups, i.e., $\mathcal{Q}:=\{\sum_{g=1}^{m}q_{g}P_{g}:q\in\Delta_{m}\}$, where $\Delta_{m}$ is the $(m-1)$-dimensional probability simplex [...] Instead, we learn a group DRO model minimizing the empirical worst-group risk $\hat{}\mathcal{R}(\theta)$: [...] Group DRO learns models with good worst-group training loss across groups.
```

## Remarks

- Group DRO differs from [[Empirical risk minimization]] in the objective alone: ERM minimizes the average loss over the training points, group DRO the maximum over the groups. With uniform group sizes the two coincide up to the group sizes.
- It differs from importance weighting, which minimizes the loss under one fixed weighting $w_g$ of the groups (Equation 6 of [[sagawa2020distributionally]]): the weights of group DRO are chosen by the optimizer against the worst case, and in a convex setting the two classes of objectives have the same solutions ([[In the convex setting every group DRO solution is an importance-weighted ERM solution for some weights]]), which fails for non-convex losses.
- The objective presumes the groups are known at training time; [[liu2021just]] and [[lu2022importance]] relax this in different ways — the first without training group annotations, the second by changing the loss rather than the weights.