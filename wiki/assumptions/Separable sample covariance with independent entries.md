---
type: assumption
summary: A separable sample covariance with independent centered entries of bounded moments and a positive definite deterministic population covariance with largest eigenvalue uniformly bounded above and whose spectrum is not concentrated at zero.
axis: data
source: "[[knowles2014anisotropic]]"
locator: "Equations (2.4), (2.5), (2.7), (2.8) and (2.9), Assumption 2.1"
review: draft
---

The data matrix $X \in \mathbb{R}^{n \times p}$ has independent real entries with mean zero and variance one. For every positive integer $k$, the entries have a uniformly bounded $k$-th moment. The population covariance $\Sigma$ is deterministic, $p \times p$, positive definite, with largest eigenvalue at most $1/\tau$ for some $\tau > 0$, and the fraction $\pi([0,\tau])$ of its eigenvalues lying in $[0,\tau]$ is at most $1 - \tau$. The sample covariance is the separable matrix $Q = n^{-1}\Sigma^{1/2} X^\top X \Sigma^{1/2}$.

```quote
We assume that the entries $X_{i\mu}$ of the $\widehat{M}\times N$ matrix $X$ are independent (but not necessarily identically distributed) real-valued random variables satisfying

$$\mathbb{E}X_{i\mu}\;=\;0\,,\qquad\mathbb{E}\lvert X_{i\mu}\rvert^{2}\;=\;\frac{1}{N}$$

(2.4)

for all $i$ and $\mu$.
In addition, we assume that, for all $p\in\mathbb{N}$, the random variables $\sqrt{N}X_{i\mu}$ have a uniformly bounded $p$-th moment. In other words, we assume that for all $p\in\mathbb{N}$ there is a constant $C_{p}$ such that

$$\mathbb{E}\bigl\lvert\sqrt{N}X_{i\mu}\bigr\rvert^{p}\;\leqslant\;C_{p}$$

(2.5)

for all $i$ and $\mu$.
[...]
We denote the eigenvalues of $\Sigma$ by

$$\sigma_{1}\;\geqslant\;\sigma_{2}\;\geqslant\;\cdots\;\geqslant\;\sigma_{M}\;\geqslant\;0\,.$$

Let

$$\pi\;\mathrel{\vbox{\hbox{.}\hbox{.}}}=\;\frac{1}{M}\sum_{i=1}^{M}\delta_{\sigma_{i}}$$

(2.6)

denote the empirical spectral density of $\Sigma$.
We suppose that

$$\sigma_{1}\;\leqslant\;\tau^{-1}$$

(2.7)

and that

$$\pi([0,\tau])\;\leqslant\;1-\tau\,.$$

(2.8)

This latter assumption means that the spectrum of $\Sigma$ cannot be concentrated at zero.
[...]
Sometimes it will be convenient to make the following stronger assumption on $T$:

$$\widehat{M}=M\text{\rm{ and }}T=T^{*}=\Sigma^{1/2}>0\,.$$

(2.9)
```

> [!notation]
> - $\tau$ — a positive constant controlling the bounds on the spectrum and the moments.
> - $Q$ — the separable sample covariance $n^{-1}\Sigma^{1/2} X^\top X \Sigma^{1/2}$.

## Remarks

- The source states the model with a general deterministic factor between two matrix sizes and uses the stronger symmetric case where the factor is the square root of the population covariance; this note states that symmetric case, with $n$ samples and $p$ features.
- The source writes its data matrix transposed relative to the wiki design matrix and divides its entries by the square root of the sample size; the note uses the wiki design matrix with independent entries of mean zero and variance one, for which the two sample covariances agree.
