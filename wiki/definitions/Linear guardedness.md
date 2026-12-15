---
type: definition
kind: property
summary: A representation linearly guards a concept when no affine predictor predicts the concept better than the best constant predictor against any convex loss.
source: "[[belrose2023leace]]"
locator: "Definitions 2.1 and 2.3"
review: draft
---

Let $x \in \mathbb{R}^d$ be a representation and $z \in \mathbb{R}^k$ a one-hot vector of [[One-hot concept labels with positive class probability|concept labels]], jointly distributed. The representation $x$ **linearly guards** $z$ if, for every loss $\ell$ that is nonnegative and convex in its first argument, no affine predictor $h(x) = c + T x$, with $c \in \mathbb{R}^k$ and $T \in \mathbb{R}^{k \times d}$, achieves a lower expected loss $\mathbb{E}[\ell(h(x), z)]$ than the best constant predictor. Equivalently, the conditional distribution of $x$ given $z$ is among the worst possible for predicting $z$ from $x$ with affine predictors and convex losses.

```quote
We say ${\mathrm{X}}$ $(\mathcal{V},\mathfrak{L})-$guards ${\mathrm{Z}}$ if, for all losses $\color[rgb]{0,0,0}\mathcal{L}\in\mathfrak{L}$, it maximizes the minimum expected loss: [...] In other words, its conditional distribution $\mathbb{P}({\mathrm{X}}\mid{\mathrm{Z}}=\cdot)$ is among the worst possible distributions for predicting ${\mathrm{Z}}$ from ${\mathrm{X}}$ using a predictor of the form $\eta(\cdot;{\boldsymbol{\theta}})\in\mathcal{V}$ and a loss function in $\mathfrak{L}$. [...] If ${\mathrm{X}}$ $(\mathcal{V},\mathfrak{L})$-guards ${\mathrm{Z}}$, where $\mathfrak{L}$ is the class of nonnegative loss functions which are convex in their first argument, and $\mathcal{V}$ is the class of linear predictors $\eta(\mathbf{x})=\mathbf{b}+\mathbf{W}\mathbf{x}$, we say that ${\mathrm{X}}$ linearly guards ${\mathrm{Z}}$.
```

> [!notation]
> - $z$ — the random vector of concept labels, taking values in $\mathbb{R}^k$.
> - $h$ — an affine predictor from a representation to class scores.
> - $T$ — the linear-part matrix of an affine predictor, of size $k \times d$.
> - $c$ — the bias vector of an affine predictor, in $\mathbb{R}^k$.

## Remarks

- The source defines guardedness for a class of predictors and a class of losses, and specializes both here to affine predictors and nonnegative losses convex in their first argument (Definitions 2.1 and 2.3). The source writes the bias and weight matrix as `\mathbf{b}` and `\mathbf{W}`; this note writes $c$ and $T$ because the wiki reserves $W$ for the weight matrix of a layer.
- A predictor may include a bias term here, unlike the wiki's definition of [[Linear predictor]]; appending a constant coordinate to $x$ would identify the two.
- The source notes that guardedness can be defined equivalently through the information a predictor class has about the concept and its entropy; Appendix G shows the definitions agree when the loss class contains only cross-entropy loss.
