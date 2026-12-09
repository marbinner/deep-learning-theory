---
type: definition
kind: object
summary: The limiting distribution of the eigenvalues of the sample covariance of a matrix of pure noise, with a density on an interval and, when there are more variables than samples, a point mass at zero.
source: "[[bryson2021marchenko]]"
locator: "Equation (1.1)"
models: ["[[Linear regression]]"]
review: draft
---

Let the $n$ training inputs of a [[linear model with additive noise|linear regression]] be the rows of the design matrix $X \in \mathbb{R}^{n \times p}$, with [[isotropic features with independent entries]] and [[proportional asymptotics]] $p/n \to \gamma$, and let $\hat\Sigma = X^\top X / n$ be the sample covariance of the inputs. The **Marchenko–Pastur distribution** with parameter $\gamma$, written $\mu_\gamma$, is the limit of the empirical spectral distribution of $\hat\Sigma$ in the limit $n \to \infty$. Its density away from the origin is

$$g_\gamma(x) = \frac{1}{2\pi\gamma x}\sqrt{\big[(\gamma_+ - x)(x - \gamma_-)\big]_+}, \qquad \gamma_\pm = (1 \pm \sqrt{\gamma})^2 ,$$

on the interval $[\gamma_-, \gamma_+]$, together with a point mass of $(1 - 1/\gamma)^+$ at $x = 0$. The bracket $[\cdot]_+$ is the positive part, so the density is zero outside the interval, and the point mass is absent when $\gamma \le 1$.

> [!notation]
> - $\mu_\gamma$ — the Marchenko–Pastur distribution with parameter $\gamma$: the limiting distribution of the eigenvalues of the sample covariance.
> - $g_\gamma$ — the density of the part of $\mu_\gamma$ that is not its point mass at zero.
> - $\gamma_-$ and $\gamma_+$ — the edges of the interval that carries that density: $(1 - \sqrt{\gamma})^2$ and $(1 + \sqrt{\gamma})^2$.

```quote
Consider a $p\times m$ random matrix $X$ with independent entries that have zero mean and unit variance. The limiting distribution of eigenvalues $\lambda_{i}(W)$ of the sample covariance matrix $W=\frac{1}{m}XX^{\mathsf{T}}$ is determined by the celebrated Marchenko-Pastur law [36]. This result is valid in the regime where the dimensions of $X$ increase to infinity but the aspect ratio converges to a constant, i.e. $p\to\infty$ and $p/m\to\lambda\in(0,\infty)$. Then, with probability $1$, the empirical spectral distribution of the $p\times p$ matrix $W$ converges weakly to a deterministic distribution that is now called the Marchenko-Pastur law with parameter $\lambda$.

$$f_{\lambda}(x)=\frac{1}{2\pi\lambda x}\sqrt{\big[(\lambda_{+}-x)(x-\lambda_{-})\big]_{+}},\quad\text{with}\quad\lambda_{\pm}=(1\pm\sqrt{\lambda})^{2}.$$

[...]

A similar result also holds for $\lambda>1$, but in that case the the limiting distribution has an additional point mass of $1-1/\lambda$ at the origin.
```

## Remarks

- The two sources write the same law with different letters. [[yaskov2016short]] writes the parameter as `c` and the two edges as `(1 - sqrt(c))^2` and `(1 + sqrt(c))^2`, and the point mass as `(1 - 1/c)^+`; [[bryson2021marchenko]] writes the parameter as $\lambda$ and the edges as $\lambda_\pm$. This note uses $\gamma$, the wiki's ratio of parameters to samples, and the edges $\gamma_\pm$.
- The point mass at zero is the fraction of directions in which the samples carry no information: $n$ samples span at most an $n$-dimensional subspace of $\mathbb{R}^p$, and the rest lies in the kernel of $\hat\Sigma$.
- The interval widens as $\gamma$ grows and shrinks to the point $1$ as $\gamma \to 0$. Its lower edge $\gamma_-$ reaches $0$ exactly at $\gamma = 1$, which is the interpolation threshold of [[Linear regression]]: below it $\hat\Sigma$ is almost surely invertible, and at and above it the smallest eigenvalues crowd against zero.
- The density vanishes like a square root at both edges and is divided by $x$, so it is largest near the lower edge and falls towards the upper one. At $\gamma = 1$ the two edges meet at $1$ and the density becomes $\frac{1}{2\pi x}\sqrt{(2 - x)\,x}$ on $[0, 2]$.
- The law is a statement about the whole spectrum in the limit. It says nothing about an individual eigenvalue and nothing about a finite $n$ and $p$.