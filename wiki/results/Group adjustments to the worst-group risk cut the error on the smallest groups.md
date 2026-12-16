---
type: result
summary: "Adding a C/sqrt(n_g) adjustment to each group's empirical risk in group DRO cuts the worst-group test error by more than a third on Waterbirds and by 1.1% on CelebA under strong L2 penalties."
rigor: empirical
provenance: published
source: "[[sagawa2020distributionally]]"
locator: "Section 3.3, Equation (5) and Table 2"
assumes: ["[[Groups given by label and spurious attribute]]", "[[A penalty strong enough to prevent a perfect fit of the training data]]"]
unreported: [initialization, algorithm]
models: []
architectures: []
shows: []
quantity: ["[[Worst-group risk]]"]
review: draft
---

In the [[Group distributionally robust optimization objective]], replace each group's empirical risk by the empirical risk plus a group adjustment $C/\sqrt{N_g}$, where $N_g$ is the group size and $C$ a constant tuned on worst-group validation accuracy, and train with a strong $\ell_2$ penalty as in [[Strong L2 regularization or early stopping lets group DRO reach high worst-group test accuracy]]. The adjustment makes the optimizer prioritize the smaller groups, whose generalization gaps are larger — on Waterbirds the group DRO model with a strong penalty has a train–test accuracy gap of $15.4\%$ on the smallest group against $1.0\%$ on the largest — and worst-group test accuracy improves by $5.9\%$ on Waterbirds ($\lambda = 1.0$), cutting the error rate by more than a third, and by $1.1\%$ on CelebA ($\lambda = 0.1$), where average accuracy drops for Waterbirds (Table 2).

```quote
We make this approach concrete by directly minimizing an estimated upper bound on the worst-group test loss, inspired by ideas from structural risk minimization (Vapnik, 1992). [...] we propose using the simple, parameter-independent heuristic $\hat{\delta}_{g}=C/\sqrt{n_{g}}$, where $n_{g}$ is the group size for $g$ and $C$ is a model capacity constant which we treat as a hyperparameter. [...] In Waterbirds ($\lambda=1.0$), worst-group test accuracy improves by $5.9\%$, cutting the error rate by more than a third (Table 2 and Figure 3). The improvements in CelebA ($\lambda=0.1$) are more modest, with worst-group accuracy increasing by $1.1\%$.
```

> [!notation]
> - $g$ — one group of [[Groups given by label and spurious attribute]]; the wiki's $g$ for the stochastic gradient belongs to [[Stochastic gradient descent (definition)]] and this note does not use it.
> - $N_g$ — the number of training points of group $g$; the source writes it `n_g`, and the wiki writes the sample count $n$, so this note uses an upright capital.
> - $C$ — the model capacity constant of the group adjustment, a hyperparameter.
> - $\hat{\delta}_g$ — the estimated generalization gap of group $g$: the heuristic $C/\sqrt{N_g}$.

## Method

The source grids over $C$ and the $\ell_2$ penalty strength, picks the model with the highest worst-group validation accuracy, and reports average and worst-group test accuracies with and without the adjustment (Section 3.3, Table 2). The $1/\sqrt{N}$ scaling is inspired by the size dependence of model-complexity generalization bounds; the source notes it only works in the group DRO setting, where the groups have different sizes, and not for ERM, where it would be a constant.

## Remarks

- The result is empirical and the adjustment is a heuristic: $C$ is tuned, and the source leaves a thorough study of the interaction between early stopping and group adjustments to future work because the group losses do not converge to a stable value under early stopping.
- The improvement is uneven across the benchmarks: large on Waterbirds, modest on CelebA where the $\ell_2$ penalty already shrank the gaps, and not evaluated on MultiNLI, which did not benefit from stronger penalties.
- [[liu2021just]]'s JTT reaches a comparable end by a different route — upweighting the examples the early-stopped identification model misclassifies, which are enriched in the small groups ([[The error set of Just Train Twice is enriched in the worst group]]) — without the group annotations the adjustment presumes.