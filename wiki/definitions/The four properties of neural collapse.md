---
type: definition
summary: The four limiting properties of last-layer features and classifier that together are called neural collapse.
source: "[[papyan2020prevalence]]"
locator: "Section 2.10"
uses: ["[[Simplex equiangular tight frame]]"]
review: draft
---

**Neural collapse** is the conjunction of four properties of the last-layer features and the linear classifier of a trained classifier network, as the training time grows (written $\to$). With the notation of the [[Simplex equiangular tight frame|simplex equiangular tight frame]]:

- **(NC1) Variability collapse.** The within-class covariance of the features vanishes: $\Xi \to 0$.
- **(NC2) Convergence to a simplex ETF.** The centred class means have equal norm, and the matrix $\dot M$ of centred class means satisfies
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

## Remarks

The definition is stated as a limit, as in [[papyan2020prevalence]]. Their measurements are of the four quantities approaching the stated values, so a page that reports the measurements should say how far each quantity moved and over what training time. The paper centres the class means by their global mean $\bar h$ and calls the centred vectors the class means; this note keeps the distinction explicit. Its symbol for the global mean is `\mu_G`, and its within-class covariance is `\Sigma_W`; the covariance of the whole feature set is its `\Sigma_T`.

[[hui2022limitations]] separates the same property (NC1) on the training set from its analogue on the test distribution, and states that the two need not hold together.
