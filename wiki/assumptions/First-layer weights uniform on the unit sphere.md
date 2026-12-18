---
type: assumption
summary: The rows of the first-layer weight matrix of a random features model are independent draws from the uniform distribution on the unit sphere in $d$ dimensions, and are not trained.
axis: initialization
source: "[[damour2020underspecification]]"
locator: "Section 3.2 and Appendix E.2"
implies: ["[[First-layer weights uniform on the sphere]]"]
review: draft
---

The rows $w_1, \dots, w_N$ of the first-layer weight matrix $W \in \mathbb{R}^{N \times d}$ of a [[Random features model (definition)|random features model]] are independent draws from the uniform distribution on the unit sphere $\mathbb{S}^{d-1}(1)$ in $\mathbb{R}^d$, the sphere of vectors of Euclidean norm one, and are not optimized over: they define the featurization map, and the [[Minimum-norm least squares estimator|minimum-norm least squares]] fit is over the second-layer weights alone. The choice of $W$ is the arbitrary choice $\tau$ of the training procedure: two draws of $W$ are two predictors the pipeline could return.

> [!notation]
> - $N$ — the number of first-layer units, the number of random features; the source writes it `N` where the wiki writes $m$ for the width.
> - $\tau$ — the arbitrary choice in the training procedure, such as initialization or step size schedule; the source identifies it with the first-layer weights, $\tau = W$.

```quote
We take $({\bm{w}}_{i})_{i\leq N}$ to be iid and uniformly random with $\|{\bm{w}}_{i}\|_{2}=1$. [...] Here $\sigma:{\mathbb{R}}\to{\mathbb{R}}$ is an activation function: it is understood that this applied to vectors entrywise. Further, ${\bm{W}}$ is a matrix of first-layer weights which are drawn randomly and are not optimized over. We will draw the rows $({\bm{w}}_{i})_{i\leq N}$ independently with ${\bm{w}}_{i}\sim{\rm Unif}(\mathbb{S}^{d-1}(1))$. [...] We identify the arbitrary training choice with the choice of this first-layer weights ${\tau}={\bm{W}}$.
```

## Remarks

- The condition is on the initialization only: nothing here says which second-layer weights are fitted or how. The source's main text fits them by min-norm interpolation on noiseless labels (Section 3.2), while its appendix derives the formulas under Gaussian label noise and a ridge penalty $\lambda > 0$, taking the penalty to zero after the proportional limit (Section 3.2; Appendix E.3, E.6).
- The radius one is the source's convention for the first layer, with the inputs on the sphere of radius $\sqrt{d}$ ([[Inputs uniform on the sphere]]); the wiki's existing condition [[First-layer weights uniform on the sphere]] puts both layers on the sphere of radius $\sqrt{d}$, following a different source, so this note states the source's own condition and names the other as stronger in `implies`.
- The condition rules out trained first layers and non-spherical draws, such as the Gaussian first layer of other conditions; whether the conclusions depend on the spherical law beyond its normalization is not tested in the source.
- [[First-layer weights on the unit sphere and Gaussian output weights]] states the same spherical first layer together with a condition on the output weights that this condition does not say anything about, so the two restrict different parts of the setup and no order between them is recorded.