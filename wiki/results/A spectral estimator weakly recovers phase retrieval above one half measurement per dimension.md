---
type: result
summary: In real phase retrieval with Gaussian sensing vectors, above one half measurement per dimension a spectral estimator has a positive correlation with the signal as the noise vanishes.
rigor: proved
kind: theorem
provenance: published
source: "[[mondelli2019fundamental]]"
locator: "Remark 2, Eqs. (47)–(49); Theorem 4"
assumes: ["[[Generalized linear model (definition)]]", "[[Gaussian design for phase retrieval]]", "[[Signal uniform on the sphere]]", "[[Proportional growth of the sample and the input dimension]]", "[[Spectral estimator of phase retrieval]]"]
independent-of: [architecture, initialization, objective]
shows: ["[[Weak recovery of a signal]]"]
about: ["[[Generalized linear model]]"]
models: ["[[Generalized linear model]]"]
review: draft
---

Let the data follow a [[Generalized linear model (definition)]] whose output function is the square, $\varphi(z) = z^2$, and which has no noise variable, with [[Gaussian design for phase retrieval]], [[signal uniform on the sphere]], and additive Gaussian noise of variance $\sigma^2$, so that the labels are $y_i = (x_i^\top \theta^\star/\sqrt{d})^2 + \varepsilon_i$. In the proportional regime of [[Proportional growth of the sample and the input dimension]], with $\omega = n/d$ samples per dimension, suppose that $\omega > 1/2$. Under [[Spectral estimator of phase retrieval]], let $\hat\theta$ be the principal eigenvector of the weighted empirical covariance matrix $D$, with the pre-processing function $T$ of that condition. Then, almost surely, the correlation of the estimate with the signal is bounded below by a positive constant in the limit as the dimension grows and then the noise vanishes:

$$\lim_{\sigma \to 0} \lim_{d \to \infty} \frac{\lvert \hat\theta^\top \theta^\star \rvert}{\lVert \hat\theta \rVert\, \lVert \theta^\star \rVert} > \kappa .$$

That is, the estimate [[Weak recovery of a signal|weakly recovers]] the signal.

> [!notation]
> - $\kappa$ — a positive constant: the correlation that weak recovery guarantees.

```quote
By calculations similar to those in Lemma 8 contained in Appendix B, one can prove that, if the distribution $p(\cdot\mid G)$ appearing in (31) is given by (30), then $$\lim_{\sigma\to 0}\delta_{\rm u}(\sigma^{2})=1/2.$$ (47) Furthermore, by following a proof analogous to that of Corollary 2 in Appendix B, one can prove the following result. For any $\delta>1/2$, set the pre-processing function $\mathcal{T}$ to the function $\mathcal{T}_{\delta}^{*}$ given by (with $y_{+}=\max(y,0)$) $$\mathcal{T}^{*}_{\delta}(y)=\frac{y_{+}-1}{y_{+}+\sqrt{2\delta}-1}.$$ (48) Then, we have that, almost surely, $$\lim_{\sigma\to 0}\lim_{n\to\infty}\frac{|\langle\hat{{\bm{x}}},{\bm{x}}\rangle|}{\left\lVert\hat{{\bm{x}}}\right\rVert_{2}\,\left\lVert{\bm{x}}\right\rVert_{2}}>\varepsilon,$$ (49) for some $\varepsilon>0$. Note that, for real phase retrieval, the spectral upper bound matches the information-theoretic lower bound.
```

## Proof

In the source ([[mondelli2019fundamental]], Section 5 and Appendix B). The principal eigenvalue of the weighted covariance matrix is computed by free probability, and its eigenvector is shown to have a correlation bounded away from zero when the pre-processing function is the one stated. The paper notes that the threshold of the spectral method is optimal among spectral methods (Section 1).

## Remarks

- The source writes the number of measurements per dimension as `\delta` and the pre-processing function as `\mathcal{T}`; this note writes them $\omega$ and $T$.
- The source states the result for a signal drawn uniformly from the sphere of radius $\sqrt{d}$ and for sensing vectors of variance $1/d$; this note writes the signal with the same norm $\sqrt{d}$ and the inputs of [[Gaussian design for phase retrieval]], whose covariance is the identity. The two are the same model after rescaling the inputs by $\sqrt{d}$: the projection $x^\top \theta^\star/\sqrt{d}$ has the same distribution as the source's `A_i x` ([[Signal uniform on the sphere]]).
- The source says that the assumption that the signal is uniform on the sphere can be dropped for this upper bound, and that it keeps it only for the information-theoretic lower bound (Section 1).
- The result says that some estimator attains a positive correlation; it does not say that the correlation tends to one, nor that the estimate can be refined to exact recovery without a further algorithm.
- Together with [[Phase retrieval below one half measurement per dimension is information-theoretically impossible]], it locates a sharp threshold at one half measurement per dimension in the limit of vanishing noise: below it no estimator does better than the trivial one, and above it a spectral estimator does.
