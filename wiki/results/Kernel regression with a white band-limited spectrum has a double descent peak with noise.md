---
type: result
summary: In kernel regression with a white band-limited spectrum, the risk is given explicitly in the samples per mode; with label noise it is non-monotonic and the optimal ridge penalty equals the noise variance.
rigor: heuristic
provenance: published
source: "[[canatar2021spectral]]"
locator: "Eqs. (7), (8) and Results, band-limited section"
assumes: ["[[Additive label noise with mean zero]]", "[[Squared loss]]", "[[Kernel ridge regression (definition)]]", "[[Exact minimizer of the training objective]]", "[[Samples per mode held fixed]]"]
independent-of: [data, initialization]
shows: ["[[Double descent]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel regression learning curves]]"]
review: draft
---

Let the kernel have $N$ equal nonzero eigenvalues $\mu_\rho = 1/N$ and zero eigenvalues beyond, the target have normalized power $\sum_{\rho \le N} (w_\rho^\star)^2 = N$, and the labels carry [[Additive label noise with mean zero|additive noise]] of variance $\sigma^2$. Let the fit be as in [[The typical generalization error of kernel regression has a closed form]], with penalty $\lambda \ge 0$, and let the sample size $n$ and $N$ grow with $n/N \to \alpha$ held fixed ([[Samples per mode held fixed]]). Then the risk $R$ of the fit is

$$R(\alpha, \lambda, \sigma^2) = \frac{\varpi(\alpha)^2 + \sigma^2 \alpha}{(\varpi(\alpha) + \alpha)^2 - \alpha}, \qquad \varpi(\alpha) = \frac{1}{2}\left[(1 + \lambda - \alpha) + \sqrt{(1 + \lambda - \alpha)^2 + 4\lambda\alpha}\right],$$

independently of the target's weights as long as they are normalized. Then:

- With no noise and no penalty, the risk falls linearly in $\alpha$ to zero at $\alpha = 1$; with noise it diverges as $\alpha \to 1$, a first-order phase transition at the interpolation point, where the number of samples equals the number of nonzero modes.
- With no noise and a penalty, the risk falls monotonically, as $\lambda^2/\alpha^2$ asymptotically.
- With noise, the risk is non-monotonic exactly when

$$\sigma^2 > \begin{cases} g(\lambda) & \lambda < 1 \\ 2\lambda + 1 & \lambda \ge 1 \end{cases}$$

with $g$ an explicit function of $\lambda$; the peak is at $\alpha \approx 1 + \lambda$ and the risk falls as $\sigma^2/\alpha$ beyond it. In the non-monotonic region there is a single local maximum when $\sigma^2 > 2\lambda + 1$; when $\sigma^2 \le 2\lambda + 1$ there is a local minima followed by a local maxima, which the source calls the double-descent peak.
- The penalty that minimizes the risk at every sample size is $\lambda^\star = \sigma^2$.

```quote
We study this model in the thermodynamic limit. We find that the natural scaling is to take $P\to\infty$ and $N\to\infty$ with $\alpha=P/N\sim\mathcal{O}(1)$, and $D\sim O(1)$ (or $D=N\sim\mathcal{O}(P)$ in the linear regression case), leading to the generalization error: [...] Note that the result is independent of the teacher weights as long as they are properly normalized. [...] We find that $E_{g}(\alpha)$ is non-monotonic when the noise level in target satisfies the following inequality (Fig. 3d and Supplementary Note 3): [...] By inspecting the derivative $\frac{\partial E_{g}}{\partial\lambda}=0$, we find that $\lambda^{*}=\sigma^{2}$ (yellow dashed line in Fig. 3d) is the optimal choice for ridge parameter
```

> [!notation]
> - $\rho$ — the index of the modes of the kernel, ordered by decreasing eigenvalue.
> - $N$ — the number of nonzero eigenvalues of the kernel, the dimension of the feature space the kernel spans.
> - $\alpha$ — the ratio of the sample size to the number of nonzero modes, held fixed in the limit.
> - $\varpi(\alpha)$ — the explicit function of $\alpha$ and $\lambda$ above; the source writes it as a symbol of its own.
> - $g(\lambda)$ — the explicit function of $\lambda$ that bounds the noise for non-monotonicity when $\lambda < 1$; the source gives it in the line after Eq. (8).
> - $\lambda^\star$ — the value of the penalty that minimizes the risk at every sample size.

## Derivation

In the source, Results (band-limited section) and its Supplementary Note 3: the implicit equation of [[The typical generalization error of kernel regression has a closed form]] is evaluated for the white band-limited spectrum, where the sums over modes are geometric and the equation closes; the non-monotonicity condition is the sign of the derivative of the risk in $\alpha$, and the optimal penalty comes from setting its derivative in $\lambda$ to zero.

## Remarks

- The source writes the sample size, the number of modes, the ridge parameter and the generalization error each as a symbol of its own; this note writes $n$ and $R$, as in [[The typical generalization error of kernel regression has a closed form]]. The ratio $\alpha$ is kept, because no note on this page uses it for anything else.
- Linear regression with isotropic inputs is the special case $N = d$ of this model (source, Results, band-limited section), so the result covers the peak of [[Double descent]] in that case too.
- The non-monotonicity comes from the variance of the estimator alone: the bias of the average estimator approaches the target monotonically (source, Results, first section and band-limited section).
- The peak is a phase transition only at $\lambda = 0$; for $\lambda > 0$ Eq. (8) is a phase boundary between monotone and non-monotone curves, not a non-analyticity (source, line after Eq. (8)).
- [[bordelon2020spectrum]] reach the same picture for rotationally invariant kernels on the sphere, where each learning stage reduces to this band-limited model with an effective noise and an effective ridge parameter (Section 3.1 of that paper; Eq. (9) of [[canatar2021spectral]]).