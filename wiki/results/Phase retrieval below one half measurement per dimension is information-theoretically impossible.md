---
type: result
summary: In real phase retrieval with Gaussian sensing vectors, below one half measurement per dimension the matrix minimum mean-square error of every estimator tends to its trivial value as the noise vanishes.
rigor: proved
kind: theorem
provenance: published
source: "[[mondelli2019fundamental]]"
locator: "Remark 1, Eqs. (40)–(41); Theorem 3"
assumes: ["[[Generalized linear model (definition)]]", "[[Gaussian design for phase retrieval]]", "[[Signal uniform on the sphere]]", "[[Proportional growth of the sample and the input dimension]]"]
independent-of: [architecture, initialization, objective, algorithm]
excludes: ["[[Weak recovery of a signal]]"]
about: ["[[Generalized linear model]]"]
models: ["[[Generalized linear model]]"]
review: draft
---

Let the data follow a [[Generalized linear model (definition)]] whose output function is the square, $\varphi(z) = z^2$, with [[Gaussian design for phase retrieval]], [[signal uniform on the sphere]], and additive Gaussian noise of variance $\sigma^2$. In the proportional regime of [[Proportional growth of the sample and the input dimension]], with $\omega = n/d$ samples per dimension, suppose that $\omega < 1/2$. Then the matrix minimum mean-square error of the signal tends to the value it has for the estimator that ignores the data, as the dimension grows and then the noise vanishes:

$$\lim_{\sigma \to 0} \lim_{d \to \infty} \frac{1}{d^2}\, \mathbb{E}\left\lVert \theta^\star \theta^{\star\top} - \mathbb{E}\left[\theta^\star \theta^{\star\top} \mid y, X\right]\right\rVert_{\mathrm{F}}^2 = 1 ,$$

and no estimator [[Weak recovery of a signal|weakly recovers]] the signal.

> [!notation]
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

```quote
For the special case of phase retrieval, a more explicit error metric is given by the matrix minimum mean square error, defined as $${\sf MMSE}_{\rm PR}(\delta_{n})=\frac{1}{d^{2}}{\mathbb{E}}\left\{\Bigl\lVert{\bm{X}}{\bm{X}}^{{\mathsf{T}}}-{\mathbb{E}}\bigl\{{\bm{X}}{\bm{X}}^{{\mathsf{T}}}\mid{\bm{Y}},\{{\bm{A}}_{i}\}_{1\leq i\leq n}\bigr\}\Bigl\lVert_{F}^{2}\right\}.$$ [...] one can prove that, if the distribution $p(\cdot\mid G)$ appearing in (31) is given by (30), then $$\lim_{\sigma\to 0}\delta_{\mathrm{IT}}(\sigma^{2})=1/2.$$ (40) Consequently, by following a proof analogous to that of Corollary 1 in Appendix A, we conclude that, for any $\delta<1/2$, $$\lim_{\sigma\to 0}\lim_{n\to\infty}{\sf MMSE}_{\rm PR}(\delta_{n})=1.$$
```

## Proof

In the source, by the second-moment method applied to the conditional entropy of the labels given the design ([[mondelli2019fundamental]], Section 4.2 and Appendix A). The matrix minimum mean-square error is normalized so that the estimator that ignores the data has the value one in the limit, and the threshold is the largest number of samples per dimension at which the function of Eq. (33) of the source is maximized at zero.

## Remarks

- The source states the result for a signal drawn uniformly from the sphere of radius $\sqrt{d}$ and for sensing vectors of variance $1/d$; this note writes the signal with the same norm $\sqrt{d}$ and the inputs of [[Gaussian design for phase retrieval]], whose covariance is the identity. The two are the same model after rescaling the inputs by $\sqrt{d}$: the projection $x^\top \theta^\star/\sqrt{d}$ has the same distribution as the source's `A_i x` ([[Signal uniform on the sphere]]).
- The limit is taken first in the dimension and then in the noise, as the source states it; the threshold one half is the limit of the information-theoretic threshold of the source as the noise vanishes, not the threshold at a positive noise level.
- The result is about the existence of an estimator, not about an algorithm: it says that no estimator of any computational cost can do better than the trivial one, and it names no estimator that attains the bound.
- The estimator in the formula is the Bayes estimator $\mathbb{E}\left[\theta^\star \theta^{\star\top} \mid y, X\right]$ of the signal's own outer product, the conditional expectation of the true second moment given the data; the signal $\theta^\star$ here is the random signal of the model, drawn from the sphere, and the error is measured against that same random outer product, not against a fixed signal and a separate estimate of it. This is the source's `MMSE_PR` of Eq. (39), where the signal is `X` on both sides.
- The source proves the general lower bound in the complex case (Theorem 1) and in the real case (Theorem 3); the threshold one half is the real case.
