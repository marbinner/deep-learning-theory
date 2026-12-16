---
type: assumption
summary: The first-layer weights are independent uniform draws from the unit sphere and the output weights are independent small Gaussians scaled by the width.
axis: initialization
source: "[[moniri2023theory]]"
locator: "Section 2.1"
review: draft
---

The first-layer weights $w_{0,j}$ are independent draws from the uniform distribution on the unit sphere $\mathbb{S}^{d-1}$. The output weights are initialized as $a_{\mathrm{NN},j} = a_j / \sqrt{m}$, where the $a_j$ are independent centered Gaussian random variables with variance $1/m$, and $m$ is the width.

```quote
First, we initialize ${\bm{a}}_{\rm NN}$ with $N^{-1/2}\,{\bm{a}}$ where ${\bm{a}}=(a_{1},\dots,a_{N})^{\top}$ in which $a_{i}\stackrel{{\scriptstyle\text{i.i.d.}}}{{\sim}}{\sf N}\left(0,1/{N}\right)$, and initialize $\mathbf{W}_{\rm NN}$ with $\mathbf{W}_{0}=\begin{bmatrix}{\bm{w}}_{0,1},\dots,{\bm{w}}_{0,N}\end{bmatrix}^{\top}\in\mathbb{R}^{N\times d},$ ${\bm{w}}_{0,i}\stackrel{{\scriptstyle\text{i.i.d.}}}{{\sim}}\operatorname{Unif}(\mathbb{S}^{d-1})$
where $\mathbb{S}^{d-1}$ is the unit sphere in $\mathbb{R}^{d}$ and $\operatorname{Unif}(\mathbb{S}^{d-1})$ is the uniform measure over it.
```

> [!notation]
> - $a_j$ — the unscaled Gaussian coefficient of unit $j$ at initialization, with variance $1/m$; the scaled output weight is $a_{\mathrm{NN},j} = a_j / \sqrt{m}$.

## Remarks

- The source writes the width as `N`; this note writes $m$.
- The source says the initialization is chosen for a simpler analysis and that many arguments hold if the first-layer weights are Gaussian instead (Section 2.1).
