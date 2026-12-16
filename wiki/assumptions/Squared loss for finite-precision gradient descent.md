---
type: assumption
summary: "Unless noted otherwise, the loss function is the square loss."
axis: objective
source: "[[abbe2021power]]"
locator: "Section 2"
review: draft
---

Unless noted otherwise, the results of [[abbe2021power]] take the loss function to be the square loss.

```quote
We consider learning a predictor $f:\mathcal{X}\to\mathbb{R}$ over an input space $\mathcal{X}$, so as to minimize its population loss $\mathcal{L}_{\mathcal{D}}(f):=\Ex_{(x,y)\sim\mathcal{D}}\,\ell(f(x),y)$ with respect to a source distribution $\mathcal{D}$ over $\mathcal{X}\times\mathcal{Y}$, where $\ell:\mathbb{R}\times\mathcal{Y}\to\mathbb{R}_{\geq 0}$ is a loss function. Unless noted otherwise, we take the loss function to be the square-loss $\ell_{\mathrm{sq}}(\hat{y},y)=\frac{1}{2}(\hat{y}-y)^{2}$. For concreteness, we always take $\mathcal{Y}=\{0,1\}$ and $\mathcal{X}=\{0,1\}^{n}$.
```

## Remarks

- The source states this standing convention in Section 2, before defining differentiable learning and the finite-precision descent methods.
- This is the objective condition of the finite-precision descent theorems of [[abbe2021power]].
