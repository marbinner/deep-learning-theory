---
type: assumption
summary: The scorer is linear in a learned feature map, one weight vector per class, and the class weight vectors have norm at most a fixed bound.
axis: architecture
source: "[[zhu2026reducing]]"
locator: "Proposition 1"
review: draft
---

Let $\psi:\mathcal{X}\to\mathbb{R}^{d}$ be a feature map and let the scorer be

$$f(x,y)=w_y^\top\psi(x),$$

for classes $y\in[c]$, with class weight vectors $w_y\in\mathbb{R}^{d}$ satisfying $\lVert w_y\rVert_2\le\Lambda$ for every $y$.

```quote
#### Proposition 1 .

For $\bm{\gamma}>\mathbf{0}$, consider $\mathcal{F}=\{(\mathbf{x},y)\mapsto\mathbf{w}_{y}^{\top}\phi(\mathbf{x})\mid\mathbf{w}_{y}\in\mathbb{R}^{d},\|\mathbf{w}\|_{2}\leq\Lambda\}$. Let $\{\|\hat{\bm{\mu}}\|_{2}^{2}\}_{k=1}^{K}$ and $\{\|\hat{\mathbf{s}}\|_{2}^{2}\}_{k=1}^{K}$ denote the per-class squared norms of the feature means and the mean squared deviations, respectively. Then, the following bound holds for all $f\in\mathcal{F}$:

$$\mathcal{R}(f)\leq\frac{1}{\ln 2}\widehat{\mathcal{R}}_{\mathcal{D}}^{\bm{\gamma},\mathsf{ce}}(f)+\frac{4\sqrt{2}\Lambda K}{\sqrt{N}}\sqrt{\sum_{k=1}^{K}\frac{\|\hat{\bm{\mu}}_{k}\|_{2}^{2}+\|\hat{\mathbf{s}}_{k}\|_{2}^{2}}{\gamma_{k}^{2}}}+\mathcal{O}(1/\sqrt{N}).$$
```

> [!notation]
> - $c$ — the number of classes.
> - $\psi$ — the feature map from inputs to $\mathbb{R}^d$. The source writes it `$\phi$`.
> - $\Lambda$ — the bound on the norm of the class weight vectors.

## Remarks

The feature map is unrestricted in the bound: the classwise feature mean and mean squared deviation are computed from the features of the training sample. The source uses the same symbol for the feature map that this wiki uses for the activation, so the note writes $\psi$ and records the change.
