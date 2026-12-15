---
type: assumption
summary: A representation vector drawn from its distribution has a finite first moment, the expectation of its Euclidean norm.
axis: data
source: "[[belrose2023leace]]"
locator: "Section 2"
review: draft
---

A representation $x \in \mathbb{R}^d$, drawn jointly with its concept label, has a finite first moment:

$$\mathbb{E}\lVert x \rVert < \infty .$$

```quote
Consider a $k$-class classification task over jointly defined random vectors ${\mathrm{X}}$ (the input data) and ${\mathrm{Z}}$ (the one-hot labels), with ${\mathrm{X}}$ of finite first moment and taking values in $\mathbb{R}^{d}$, and ${\mathrm{Z}}$ taking values in $\mathcal{Z}=\{\mathbf{z}\in\mathbb{\{}0,1\}^{k}\ \big|\ \|\mathbf{z}\|_{1}=1\}$ [...] with each $\mathbb{P}({\mathrm{Z}}=j)>0$. Let $\eta(\cdot;{\boldsymbol{\theta}}):\mathbb{R}^{d}\to\mathbb{R}^{k}$ be a predictor chosen from a function class $\mathcal{V}=\{\eta(\cdot;{\boldsymbol{\theta}})\ |\ {\boldsymbol{\theta}}\in\Theta\}$ (presumed to contain all constant functions) so as to minimize the expectation $\mathbb{E}\big[\color[rgb]{0,0,0}\mathcal{L}(\eta({\mathrm{X}}),{\mathrm{Z}})\big]$ of some $\color[rgb]{0,0,0}\mathcal{L}:\mathbb{R}^{k}\times\mathcal{Z}\to[0,\infty)$ in a class $\mathfrak{L}$ of loss functions.
```

## Remarks

- The source states this condition for the input vector `X` at the start of Section 2 and keeps it throughout the theoretical results; it is the weakest moment condition needed to define the expectation in the definition of [[Linear guardedness]].
- The condition is weaker than [[Finite second moment of the data distribution]]; a representation with a finite second moment has a finite first moment.
