---
type: definition
kind: property
summary: Features are linearly represented with interference ε when one fixed read-off vector recovers each of them within ε on every input.
source: "[[hanni2024mathematical]]"
locator: "Definition 2"
review: draft
---

Let $\mathcal{X}$ be a set of inputs, let $a(x) \in \mathbb{R}^m$ be the vector of activations of a layer on the input $x$, and let $u_1, \ldots, u_N$ be features, each a function from $\mathcal{X}$ to $\{0,1\}$. The features are **linearly represented with interference** $\varepsilon$ when there is a read-off matrix $M \in \mathbb{R}^{N \times m}$ with rows $r_1, \ldots, r_N$ such that for every feature $k$ and every input $x \in \mathcal{X}$,

$$\lvert r_k^\top a(x) - u_k(x) \rvert < \varepsilon .$$

The paper calls this an *ε-linear representation*. The interference is the largest error with which the fixed read-off vectors recover the features, over all the inputs, and it is what distinguishes this from a feature that is merely linearly separable: a separable feature has a margin that may be arbitrarily small, and the paper shows that the conjunction of two such features need not be linearly separable even after an MLP layer.

> [!notation]
> - $N$ — the number of features.
> - $u_k$ — the $k$-th feature: a function from the inputs to $\{0,1\}$.
> - $a(x)$ — the vector of activations of a layer on the input $x$.
> - $M$ — the read-off matrix, whose row $r_k$ recovers feature $k$.
> - $r_k$ — the read-off vector of feature $k$.
> - $\varepsilon$ — the interference: the largest error with which the read-off recovers a feature.

```quote
Let $X$ be a set of inputs and $a\colon X\to\mathbb{R}^{d}$ be the activations of a neural network (in a particular position/layer in a given model). We say that $f_{1},\ldots,f_{m}$ are linearly represented with interference $\varepsilon$ (or $\varepsilon$-linearly represented from these activation vectors) if there exists a read-off matrix $\mathbf{R}\in\mathrm{Mat}_{m\times d}$ with rows $\vec{r}_{1},\ldots,\vec{r}_{m}\in\mathbb{R}^{d}$ such that for all $k\in\{1,\ldots,m\}$ and all $x\in X$, we have

$\displaystyle|\vec{r}_{k}\cdot\vec{a}(x)-f_{k}(x)|<\varepsilon.$
```

## Remarks

The paper's `f_k` is the feature $u_k$ here, because $f$ is the output of the model in this wiki's notation, its `d` is the width $m$, and its `R` is the read-off matrix $M$, because $R$ is the risk here. The error is bounded on every input, not on average; the paper contrasts this with the ReLU-linear representation of [[elhage2022superposition]], which reads features off with a ReLU layer and bounds only the mean squared error over the inputs.

The definition is the sense in which [[A single-layer ReLU network computes all pairwise ANDs of sparse features in superposition]] says that a network computes the pairwise conjunctions: every conjunction is recovered from the layer's activations by one fixed vector, up to $\varepsilon$.
