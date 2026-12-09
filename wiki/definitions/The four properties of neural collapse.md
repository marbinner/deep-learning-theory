---
type: definition
kind: property
summary: The four limiting properties of last-layer features and classifier that together are called neural collapse.
source: "[[papyan2020prevalence]]"
locator: "Section 2.10"
uses: ["[[Simplex equiangular tight frame]]"]
review: source-checked
checked-by: "Claude Fable 5.2"
---

**Neural collapse** is the conjunction of four properties of the last-layer features of the training examples and the linear classifier of a classifier network, as the training time grows (written $\to$). With the notation of the [[Simplex equiangular tight frame|simplex equiangular tight frame]]:

- **(NC1) Variability collapse.** The within-class covariance of the features vanishes: $\Xi \to 0$.
- **(NC2) Convergence to a simplex ETF.** The norms of the centred class means become equal, and the matrix $\dot M$ of centred class means satisfies
  $$\frac{\dot M^\top \dot M}{\lVert \dot M\rVert_{\mathrm{F}}^2} \to \frac{1}{C-1}\left(I_C - \frac{1}{C}\mathbf{1}_C\mathbf{1}_C^\top\right).$$
- **(NC3) Self-duality.** Up to scale the classifier equals the centred class means: $\dfrac{W^{(L)\top}}{\lVert W^{(L)}\rVert_{\mathrm{F}}} \to \dfrac{\dot M}{\lVert \dot M\rVert_{\mathrm{F}}}$.
- **(NC4) Nearest class center.** For every last-layer feature vector $h$, the predicted class agrees with the nearest class mean: $\arg\max_c\left(\langle w_c, h\rangle + b^{(L)}_c\right) \to \arg\min_c \lVert h - \mu_c\rVert$.

> [!notation]
> - $C$ — the number of classes.
> - $c$ — the index of a class.
> - $h$ — a last-layer feature vector.
> - $\bar h$ — the global mean of the last-layer features.
> - $\mu_c$ — the mean of class $c$ of the last-layer features.
> - $\dot M$ — the matrix whose columns are the centred class means $\mu_c - \bar h$.
> - $\Xi$ — the within-class covariance of the last-layer features.
> - $\mathrm{F}$ — the Frobenius norm, in $\lVert\cdot\rVert_{\mathrm{F}}$.

```quote
With the above notation, we now present a more mathematical description of Neural Collapse, where $\to$ indicates convergence as training progresses:

(NC1) Variability collapse:

$\bm{\Sigma}_{W}\to\mathbf{0}$

(NC2) Convergence to Simplex ETF:

$$\displaystyle\left|\left\|\bm{\mu}_{c}-\bm{\mu}_{G}\right\|_{2}-\left\|\bm{\mu}_{c^{\prime}}-\bm{\mu}_{G}\right\|_{2}\right|\to 0\quad\forall\ c,c^{\prime}$$

$$\displaystyle\left\langle\tilde{\bm{\mu}}_{c},\tilde{\bm{\mu}}_{c^{\prime}}\right\rangle\to\frac{C}{C-1}\delta_{c,c^{\prime}}-\frac{1}{C-1}\quad\forall\ c,c^{\prime}.$$

(NC3) Convergence to self-duality:

$$\left\|\frac{\bm{W}^{\top}}{\|\bm{W}\|_{F}}-\frac{\dot{\bm{M}}}{\|\dot{\bm{M}}\|_{F}}\right\|_{F}\to 0$$ (5)

(NC4): Simplification to NCC:

$$\arg\max_{c^{\prime}}\left<\bm{w}_{c^{\prime}},\bm{h}\right>+b_{c^{\prime}}\to\argmin_{c^{\prime}}\|\bm{h}-\bm{\mu}_{c^{\prime}}\|_{2}$$

where $\tilde{\bm{\mu}}_{c}=(\bm{\mu}_{c}-\bm{\mu}_{G})/\|\bm{\mu}_{c}-\bm{\mu}_{G}\|_{2}$ are the renormalized the class-means, $\dot{\bm{M}}=[\bm{\mu}_{c}-\bm{\mu}_{G},c=1,\dots,C]\in\mathbb{R}^{p\times C}$ is the matrix obtained by stacking the class-means into the columns of a matrix, and $\delta_{c,c^{\prime}}$ is the Kronecker delta symbol.
```

## Remarks

The definition is stated as a limit, as in [[papyan2020prevalence]]. The class means, the global mean and the within-class covariance are those of the training examples (their Section 2.9). The source states (NC2) as two limits: the norms of the centred class means become equal, and the inner products of the centred class means divided by their norms tend to $1$ for a class with itself and to $-1/(C-1)$ for two different classes. Given the first, the second is the one limit of $\dot M^\top \dot M$ written above. Their measurements are of the four quantities approaching the stated values, so a page that reports the measurements should say how far each quantity moved and over what training time. The paper centres the class means by their global mean $\bar h$ and calls the centred vectors the class means; this note keeps the distinction explicit. Its symbol for the global mean is `\mu_G`, and its within-class covariance is `\Sigma_W`; the covariance of the whole feature set is its `\Sigma_T`.

[[hui2022limitations]] separates the property (NC1) on the training set from its analogue on the test distribution, and reports that in its experiments the first often occurs and the second does not.
