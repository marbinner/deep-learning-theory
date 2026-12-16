---
type: assumption
summary: "The input space is the set of binary vectors of dimension d and the label space is the set of binary labels."
axis: [data, target]
source: "[[abbe2021power]]"
locator: "Section 2"
review: draft
---

The input space is $\mathcal{X}=\{0,1\}^d$ and the label space is $\mathcal{Y}=\{0,1\}$.

```quote
We consider learning a predictor $f:\mathcal{X}\to\mathbb{R}$ over an input space $\mathcal{X}$, so as to minimize its population loss $\mathcal{L}_{\mathcal{D}}(f):=\Ex_{(x,y)\sim\mathcal{D}}\,\ell(f(x),y)$ with respect to a source distribution $\mathcal{D}$ over $\mathcal{X}\times\mathcal{Y}$, where $\ell:\mathbb{R}\times\mathcal{Y}\to\mathbb{R}_{\geq 0}$ is a loss function. Unless noted otherwise, we take the loss function to be the square-loss $\ell_{\mathrm{sq}}(\hat{y},y)=\frac{1}{2}(\hat{y}-y)^{2}$. For concreteness, we always take $\mathcal{Y}=\{0,1\}$ and $\mathcal{X}=\{0,1\}^{n}$.
```

## Remarks

- The source writes the input dimension as `n` and states that for concreteness it always takes these input and label spaces; this note writes the wiki's input dimension $d$.
- This condition restricts the data and target of the finite-precision descent theorems of [[abbe2021power]].
