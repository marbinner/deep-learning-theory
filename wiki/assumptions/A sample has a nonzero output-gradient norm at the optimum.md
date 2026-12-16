---
type: assumption
summary: Some sample in the data distribution, drawn with nonzero probability, has a nonzero gradient of the loss with respect to the model output at the optimum.
axis: data
source: "[[singh2022phenomenology]]"
locator: "Section 4.1, Assumption A1"
review: draft
---

There is a sample in the data distribution, with nonzero probability, at which the gradient of the loss with respect to the model output, evaluated at the optimum, is nonzero.

```quote
Assumption A1 .

There exists a sample $(\bm{x},\bm{y})\sim{\mathcal{D}}$ with non-zero probability $\alpha$ such that $\sigma^{2}_{(\bm{x},\bm{y})}:=\|\nabla_{\bm{f}}\bm{\ell}({\bm{f}}_{{\boldsymbol{\theta}}^{\star}}(\bm{x}),\bm{y})\|^{2}>0\,$.
```

## Remarks

- The source's Assumption A1 uses `\alpha` for the probability of the sample; this note does not name it, because the letter names other ratios in the wiki.
- The norm is of the gradient of the loss with respect to the model output, not with respect to the parameters. The assumption makes the lower bound non-trivial by requiring at least one sample on which that output gradient does not vanish.
