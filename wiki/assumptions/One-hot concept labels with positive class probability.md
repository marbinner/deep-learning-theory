---
type: assumption
summary: The concept is a finite set of classes encoded as a one-hot label vector, and each class has positive probability.
axis: target
source: "[[belrose2023leace]]"
locator: "Section 2"
review: draft
---

The concept label $z$ is one-hot: for a $k$-class concept, $z \in \{0,1\}^k$ with $\sum_{j=1}^k z_j = 1$, and every class has positive probability, $\mathbb{P}(z = e_j) > 0$ for each $j$, where $e_j$ is the $j$-th standard basis vector.

```quote
Consider a $k$-class classification task over jointly defined random vectors ${\mathrm{X}}$ (the input data) and ${\mathrm{Z}}$ (the one-hot labels), with ${\mathrm{X}}$ of finite first moment and taking values in $\mathbb{R}^{d}$, and ${\mathrm{Z}}$ taking values in $\mathcal{Z}=\{\mathbf{z}\in\mathbb{\{}0,1\}^{k}\ \big|\ \|\mathbf{z}\|_{1}=1\}$ [...] with each $\mathbb{P}({\mathrm{Z}}=j)>0$. Let $\eta(\cdot;{\boldsymbol{\theta}}):\mathbb{R}^{d}\to\mathbb{R}^{k}$ be a predictor chosen from a function class $\mathcal{V}=\{\eta(\cdot;{\boldsymbol{\theta}})\ |\ {\boldsymbol{\theta}}\in\Theta\}$ (presumed to contain all constant functions) so as to minimize the expectation $\mathbb{E}\big[\color[rgb]{0,0,0}\mathcal{L}(\eta({\mathrm{X}}),{\mathrm{Z}})\big]$ of some $\color[rgb]{0,0,0}\mathcal{L}:\mathbb{R}^{k}\times\mathcal{Z}\to[0,\infty)$ in a class $\mathfrak{L}$ of loss functions.
```

> [!notation]
> - $z$ — the random vector of concept labels, taking values in $\mathbb{R}^k$.
> - $e_j$ — the $j$-th standard basis vector of $\mathbb{R}^k$, the one-hot label of class $j$.

## Remarks

- The source calls the concept labels `Z` and writes the set of one-hot vectors as `\mathcal{Z}`; this note keeps $z$ for the label vector and describes its support in words.
- The condition makes the probe a finite classification task and guarantees that conditional expectations given each class are defined; it is the target-side part of the classification setup of Section 2.
