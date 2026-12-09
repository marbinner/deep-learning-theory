---
type: result
summary: In the proportional limit, the eigenvalues of the sample covariance of isotropic features fill an interval whose edges are set by the ratio of parameters to samples, and crowd against zero exactly at the interpolation threshold.
rigor: proved
kind: theorem
provenance: published
source: "[[bryson2021marchenko]]"
locator: "Section 1.1, Equation (1.1)"
assumes: ["[[Isotropic features with independent entries]]", "[[Proportional asymptotics]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
uses: ["[[Marchenko-Pastur distribution]]"]
models: ["[[Linear regression]]"]
frameworks: ["[[Random matrix theory]]"]
review: draft
---

Let the $n$ training inputs be the rows of the design matrix $X \in \mathbb{R}^{n \times p}$, with [[isotropic features with independent entries]] and [[proportional asymptotics]] $p/n \to \gamma$. Then with probability one the empirical spectral distribution of the sample covariance $\hat\Sigma = X X^\top / n$ converges weakly to the [[Marchenko-Pastur distribution]] $\mu_\gamma$: its density lives on the interval $[(1 - \sqrt{\gamma})^2,\, (1 + \sqrt{\gamma})^2]$, and it carries a point mass of $1 - 1/\gamma$ at $x = 0$ when $\gamma > 1$. The result is about the inputs alone; it holds whatever the labels are.

> [!notation]
> - $\hat\Sigma$ — the sample covariance $X X^\top / n$ of the training inputs.

```quote
Consider a $p\times m$ random matrix $X$ with independent entries that have zero mean and unit variance. The limiting distribution of eigenvalues $\lambda_{i}(W)$ of the sample covariance matrix $W=\frac{1}{m}XX^{\mathsf{T}}$ is determined by the celebrated Marchenko-Pastur law [36]. This result is valid in the regime where the dimensions of $X$ increase to infinity but the aspect ratio converges to a constant, i.e. $p\to\infty$ and $p/m\to\lambda\in(0,\infty)$. Then, with probability $1$, the empirical spectral distribution of the $p\times p$ matrix $W$ converges weakly to a deterministic distribution that is now called the Marchenko-Pastur law with parameter $\lambda$.

$$f_{\lambda}(x)=\frac{1}{2\pi\lambda x}\sqrt{\big[(\lambda_{+}-x)(x-\lambda_{-})\big]_{+}},\quad\text{with}\quad\lambda_{\pm}=(1\pm\sqrt{\lambda})^{2}.$$

[...]

A similar result also holds for $\lambda>1$, but in that case the the limiting distribution has an additional point mass of $1-1/\lambda$ at the origin.
```

## Proof

In the source. It is the original Marchenko–Pastur theorem, stated in Section 1.1 of [[bryson2021marchenko]] with a pointer to its proof in the book they cite as [17]; [[yaskov2016short]] gives a short proof by the Cauchy–Stieltjes resolvent method, and the standard proof through the Stieltjes transform is Chapter 3 of that book.

## Remarks

- The result is about the whole spectrum in the limit, not about individual eigenvalues, and not about a finite $n$ and $p$.
- The lower edge $(1 - \sqrt{\gamma})^2$ reaches zero exactly at $\gamma = 1$: below the interpolation threshold the sample covariance is almost surely invertible, and at and above it the smallest eigenvalues crowd against zero. This is the origin of the divergence of the risk at the threshold in [[Asymptotic risk of minimum-norm least squares with isotropic features]].
- The point mass at zero is the fraction of directions the samples do not span: $n$ samples span at most an $n$-dimensional subspace of $\mathbb{R}^p$, and the rest lies in the kernel of $\hat\Sigma$.
- The independent entries of the statement can be weakened to the [[Independent entries with a Lindeberg condition]]: [[yaskov2016short]] proves the law under that condition, which does not require a moment of order beyond the fourth.