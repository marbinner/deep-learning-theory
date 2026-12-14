---
type: definition
kind: object
axis: objective
summary: The expected squared distance between the score of the model and the score of the data, which score matching minimizes.
source: "[[song2020sliced]]"
locator: "Section 2.1, Eq. (1)"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **score matching objective** is the expected squared distance between the [[score function]] of the model and that of the data:

$$J(\theta) := \frac{1}{2}\mathbb{E}_{x\sim\mathcal{D}}\left[\lVert r_\theta(x) - r(x)\rVert^2\right].$$

```quote
To avoid this, score matching (Hyvärinen, 2005) minimizes the Fisher divergence between $p_{d}$ and $p_{m}(\cdot,{\boldsymbol{\theta}})$, which is defined as

$$L({\boldsymbol{\theta}})\triangleq\frac{1}{2}\mathbb{E}_{p_{d}}[\left\lVert\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}})-\mathbf{s}_{d}(\mathbf{x})\right\rVert^{2}_{2}].$$
```

> [!notation]
> - $J(\theta)$ — the score matching objective, as a function of the parameters.

## Remarks

- The factor $\frac{1}{2}$ is part of the definition. The source calls the same quantity the Fisher divergence and writes it $L(\theta)$; this note calls it the score matching objective and writes it $J(\theta)$, because $L$ is a loss in this wiki.
- The objective is a function of the parameters only; the data enter through the expectation, which is why the next result is needed before it can be minimized on a sample.
- $J$ is not the training loss of a network: the model here is a density, and the parameters are those of that density.