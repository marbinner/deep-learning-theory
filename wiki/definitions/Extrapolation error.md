---
type: definition
kind: quantity
summary: The expected loss of a trained model on a distribution whose support lies outside the support of the training distribution.
source: "[[xu2021how]]"
locator: "Definition 1"
review: draft
---

Let $f$ be a model trained on $n$ examples whose inputs lie in the support $\mathcal{S} \subset \mathcal{X}$ of the training distribution, with target function $f^\star$. Let $\mathcal{P}$ be a distribution on $\mathcal{X} \setminus \mathcal{S}$ and $\ell$ a loss. The **extrapolation error** of $f$ is the expected loss

$$\mathbb{E}_{x \sim \mathcal{P}}\bigl[\ell(f(x), f^\star(x))\bigr].$$

It is measured on inputs that no training example can produce, so it is the loss on what the model computes outside the support of its training data, and a model *extrapolates well* when this error is small.

> [!notation]
> - $\mathcal{S}$ — the support of the training distribution: the set of inputs that the training distribution can produce.
> - $\mathcal{P}$ — the distribution over inputs outside $\mathcal{S}$ on which the extrapolation error is measured.

```quote
Let $f:\mathcal{X}\rightarrow\mathbb{R}$ be a model trained on $\{(\bm{x}_{i},y_{i})\}_{i=1}^{n}\subset\mathcal{D}$ with underlying function $g:\mathcal{X}\rightarrow\mathbb{R}$. Let $\mathcal{P}$ be a distribution over $\mathcal{X}\setminus\mathcal{D}$ and let $\ell:\mathbb{R}\times\mathbb{R}\rightarrow\mathbb{R}$ be a loss function. We define the extrapolation error of $f$ as $\mathbb{E}_{\bm{x}\sim\mathcal{P}}[\ell(f(\bm{x}),g(\bm{x}))]$.
```

## Remarks

- The source writes `\mathcal{D}` for the support of the training distribution and `g` for the underlying function. This note writes $\mathcal{S}$ for the support, because $\mathcal{D}$ is the distribution of the data in this wiki, and $f^\star$ for the target function.
- The definition is about a trained model and a fixed target. It says nothing about how the model was trained, and two models with the same extrapolation error may differ everywhere else.
- [[xu2021how]] also uses the phrase for a model whose extrapolation error is small, which is a property of the model and the test distribution together.
