---
type: assumption
summary: The initial estimate of truncated amplitude flow is the leading eigenvector of the sample covariance of the measurement vectors whose normalized amplitude is smallest, scaled to the norm the labels give.
axis: initialization
source: "[[wang2021taf]]"
locator: "Section II-B, Eqs. (14)–(23); Algorithm 1, steps 2–3"
models: ["[[Phase retrieval]]"]
review: draft
---

Under [[Phase retrieval (definition)|phase retrieval]] with [[Gaussian design for phase retrieval|Gaussian inputs]], the initial estimate $\theta_0$ of truncated amplitude flow is built in three steps. First, keep the indices $i$ in a set $\mathcal{I}_0$ of fewer than $n$ measurements: those whose amplitude relative to the norm of the input, $\lvert x_i^\top \theta^\star \rvert / \lVert x_i \rVert$, is among the smallest. Second, take $\tilde\theta_0$, the leading eigenvector of the sample covariance of the remaining inputs, each divided by the square of its own norm,
$$\tilde{Y} = \frac{1}{|\mathcal{I}_0^{\,\complement}|}\sum_{i \in \mathcal{I}_0^{\,\complement}} \frac{x_i x_i^\top}{\lVert x_i \rVert^2},$$

where $\mathcal{I}_0^{\,\complement}$ is the complement of $\mathcal{I}_0$; the paper writes the sum over that complement with an underline over the index set. Third, scale $\tilde\theta_0$ to the norm the labels give,

$$\theta_0 = \sqrt{\frac{1}{n}\sum_{i=1}^{n} y_i}\;\tilde\theta_0 ,$$

with $y_i$ the observed squared projection of Eq. (2) and $\lVert \theta_0 \rVert$ taken to approximate $\lVert \theta^\star \rVert$. The source takes one sixth of the measurements out of the covariance by default and solves for the eigenvector by power iterations, so the initialization costs no more than a few matrix-vector products per iteration.

```quote
Define $\bm{S}:=\left[\bm{a}_{1}/\|\bm{a}_{1}\|~\cdots~\bm{a}_{m}/\|\bm{a}_{m}\|\right]^{\mathcal{T}}\in\mathbb{R}^{m\times n}$, and form $\accentset{{\cc@style\underline{\mskip 9.5mu}}}{\bm{S}}_{0}$ by removing the rows of $\bm{S}$ whose indices belong to ${\mathcal{I}}_{0}$. Seeking the smallest eigenvalue of $\bm{Y}_{0}=\frac{1}{|\mathcal{I}_{0}|}\bm{S}_{0}^{\mathcal{T}}\bm{S}_{0}$ then reduces to computing the largest eigenvalue of the matrix

$$\accentset{{\cc@style\underline{\mskip 9.5mu}}}{\bm{Y}}_{0}:=\frac{1}{|\accentset{{\cc@style\underline{\mskip 9.5mu}}}{\mathcal{I}}_{0}|}\accentset{{\cc@style\underline{\mskip 9.5mu}}}{\bm{S}}^{\mathcal{T}}_{0}\accentset{{\cc@style\underline{\mskip 9.5mu}}}{\bm{S}}_{0},$$ (18)

namely,

$$\tilde{\bm{z}}_{0}:=\arg\max_{\|\bm{z}\|=1}~~\bm{z}^{\mathcal{T}}\accentset{{\cc@style\underline{\mskip 9.5mu}}}{\bm{Y}}_{0}\bm{z}\vskip 0.0pt$$ (19)

which can be efficiently solved via simple power iterations.

When $\|\bm{x}\|\neq 1$, the estimate $\tilde{\bm{z}}_{0}$ from (19) is scaled so that its norm matches approximately that of $\bm{x}$, which is estimated as $\sqrt{\frac{1}{m}\sum_{i=1}^{m}y_{i}}$, or more accurately $\sqrt{\frac{n\sum_{i=1}^{m}y_{i}}{\sum_{i=1}^{m}\|\bm{a}_{i}\|^{2}}}$. [...] For simplicity, we choose to work with the first norm estimate

$$\bm{z}_{0}=\sqrt{\frac{\sum_{i=1}^{m}y_{i}}{m}}\tilde{\bm{z}}_{0}.$$ (23)
```

> [!notation]
> - $\mathcal{I}_0$ — the set of measurement indices whose amplitude relative to the norm of the input is kept out of the initialization; its complement is the set the covariance is computed over.
> - $\tilde\theta_0$ — the leading eigenvector of $\tilde{Y}$, before the scaling of Eq. (23).
> - $\tilde{Y}$ — the sample covariance of the normalized inputs of the indices kept out of $\mathcal{I}_0$.

## Remarks

- The source writes the signal `x`, the inputs `a_i`, the amplitudes `\psi_i`, the estimate `z_0`, the index set `\mathcal{I}_0` and its complement with an underline, and the covariance with an underline over `Y`; this note writes them $\theta^\star$, $x_i$, $\theta_0$, $\mathcal{I}_0$ and $\tilde{Y}$, with the complement written $\complement$, and writes the amplitude of a measurement as $\lvert x_i^\top \theta^\star \rvert$ rather than with a symbol of its own. The source's dimension is `n` and its number of measurements is `m`; here the inputs live in $\mathbb{R}^d$ and there are $n$ of them, so one sixth of the source's measurements is one sixth of $n$ here.
- The set $\mathcal{I}_0$ is chosen from the data through the amplitudes: the source defines it as the indices of the smallest squared normalized inner products (Eq. (14) and the paragraph after it), and Algorithm 1, step 2, takes out of the covariance the measurements whose amplitude relative to the norm of the input is largest, which is the same set written the other way round. The covariance itself uses no label: the labels enter only through which indices are left out and through the scale of Eq. (23).
- The condition is a condition on the initialization of one algorithm, not on the model: [[Phase retrieval below one half measurement per dimension is information-theoretically impossible]] and [[A spectral estimator weakly recovers phase retrieval above one half measurement per dimension]] name no initialization, and [[Spectral estimator of phase retrieval]] is a different estimate, built from all the labels rather than from a covariance of the inputs alone.
- The source motivates the initialization by the fact that in high dimension a random vector is nearly orthogonal to most other random vectors, so the signal is well approximated by a vector nearly orthogonal to the inputs whose amplitudes are kept (Section II-B, Eqs. (14)–(16)); it also notes that the matrix of Eq. (18) does not depend on the labels explicitly, and so does not suffer from the heavy fourth moments of the labels that the spectral initialization of the literature does (the remark after Eq. (22)).
