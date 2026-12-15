---
type: assumption
summary: At most a fraction rho of the labels of every cluster is reassigned to another class value; the rest keep their ground-truth labels.
axis: target
source: "[[li2019gradient]]"
locator: "Definition 1.2"
review: draft
---

Let $\{(x_i,\tilde y_i)\}_{i=1}^n$ be a [[Clusterable inputs with separated class labels|clusterable dataset]] with class labels $\alpha_1, \dots, \alpha_{\bar N}$. A **corrupted dataset** $\{(x_i,y_i)\}_{i=1}^n$ is generated from it by reassigning, for every cluster $\ell$, at most $\rho n_\ell$ of the labels of that cluster to another class value drawn from $\{\alpha_\ell\}_{\ell=1}^{\bar N}$; the labels that are not reassigned keep their ground-truth values $\tilde y_i$. The corruption is per cluster: every cluster loses at most the same fraction $\rho$ of its labels, and the reassigned label may be any other class value.

> [!notation]
> - $\rho$ — the fraction of the labels of every cluster that carry a reassigned label.

```quote
A $(\rho,\varepsilon_{0},\delta)$ noisy/corrupted dataset $\{(\bm{x}_{i},{y}_{i})\}_{i=1}^{n}$ is generated from $\{(\bm{x}_{i},\widetilde{y}_{i})\}_{i=1}^{n}$ as follows. For each cluster $1\leq\ell\leq K$, at most $\rho n_{\ell}$ of the labels associated with that cluster (which contains $n_{\ell}$ points) is assigned to another label value chosen from $\{\alpha_{\ell}\}_{\ell=1}^{\bar{K}}$. We shall refer to the initial labels $\{\widetilde{y}_{i}\}_{i=1}^{n}$ as the ground truth labels.
```

## Remarks

- The definition says nothing about how the reassigned labels are chosen: any assignment of at most $\rho n_\ell$ wrong labels per cluster is allowed, with no condition on how they are chosen, so it covers an adversary that reassigns labels within the bound.
- This is not [[Uniform label noise]]: there the wrong label is drawn uniformly from the incorrect classes with a fixed probability per example; here the fraction per cluster is bounded and the wrong values are arbitrary.
- The condition restricts the labels only; the inputs stay those of the clusterable dataset.