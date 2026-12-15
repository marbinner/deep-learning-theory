---
type: assumption
summary: Sample covariance of i.i.d. design entries with a random positive definite population covariance whose limiting spectrum is bounded away from zero.
axis: data
source: "[[ledoit2009eigenvectors]]"
locator: "(H1), (H2) and (H4)"
review: draft
---

Let $X \in \mathbb{R}^{n \times p}$ be the design matrix of $n$ samples with $p$ features, with i.i.d. entries of mean zero and variance one whose twelfth absolute central moment is bounded by a constant independent of $n$ and $p$. Let $\Sigma$ be a $p \times p$ random positive definite Hermitian matrix independent of $X$. The empirical spectral distribution of $\Sigma$ converges almost surely to a nonrandom limit $\nu$ supported in a compact interval $[h_1, h_2]$ with $0 < h_1 \le h_2 < \infty$. The sample covariance is $\hat\Sigma = n^{-1}\Sigma^{1/2}X^\top X\Sigma^{1/2}$.

```quote
$(H_{1})$ $X_{N}$ is a $N\times p$ matrix of real or complex iid random variables with zero mean, unit variance, and $12^{\rm th}$ absolute central moment bounded by a constant $B$ independent of $N$ and $p$;
[...]
$(H_{2})$ the population covariance matrix $\Sigma_{N}$ is a $N$-dimensional random Hermitian positive definite matrix independent of $X_{N}$;
[...]
$(H_{4})$ $(\tau_{1},\ldots,\tau_{N})$ is a system of eigenvalues of $\Sigma_{N}$, and the empirical spectral distribution (e.s.d.) of the population covariance given by $H_{N}(\tau)=\frac{1}{N}\sum_{j=1}^{N}{\bf 1}_{[\tau_{j},+\infty)}(\tau)$ converges a.s. to a nonrandom limit $H(\tau)$ at every point of continuity of $H$. $H$ defines a probability distribution function, whose support ${\sf Supp}(H)$ is included in the compact interval $[h_{1},h_{2}]$ with $0<h_{1}\leq h_{2}<\infty$.
```

> [!notation]
> - $\nu$ — the limiting spectral distribution of the population covariance; the source calls it $H$.
> - $h_1$ — the left endpoint of the compact interval that contains the support of $\nu$.
> - $h_2$ — the right endpoint of that interval.
> - $\hat\Sigma$ — the sample covariance $n^{-1}\Sigma^{1/2}X^\top X\Sigma^{1/2}$.

## Remarks

- The source writes the dimension and the number of samples with the letters of its own notation; this note follows the wiki, with $p$ the feature dimension and $n$ the number of samples, so the source's ratio is the reciprocal of the wiki's ratio of features to samples.
- The source works over the real or complex field; this note states the real case, as every result on the page uses it.
