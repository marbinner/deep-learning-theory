---
type: definition
kind: object
aliases: [Spiked covariance, Spiked model, Spiked population model]
summary: "A Gaussian input distribution whose covariance is the identity plus a few strong directions: a fixed number of population eigenvalues above one, with the rest equal to one."
axis: data
source: "[[donoho2018optimal]]"
locator: "Section 1.1, [Spike(ℓ1, ..., ℓr)]"
models: ["[[Spiked covariance model]]"]
review: draft
---

The **spiked covariance model** is a Gaussian distribution on $\mathbb{R}^p$ whose covariance $\Sigma$ has $r$ eigenvalues $\rho_1 > \cdots > \rho_r \ge 1$ and whose remaining $p-r$ eigenvalues are all $1$. The inputs $x_1, \dots, x_n$ are independent draws from $\mathcal{N}(0, \Sigma)$. Writing $u_1, \dots, u_r$ for orthonormal eigenvectors of the $r$ large eigenvalues, the covariance is

$$\Sigma = I_p + \sum_{j=1}^{r} (\rho_j - 1)\, u_j u_j^\top .$$

The $r$ directions $u_j$ are the **spikes**, the numbers $\rho_j$ are their population eigenvalues, and $\rho_j - 1$ is the strength of spike $j$ above the noise floor. The remaining directions carry variance one and are the bulk. The model is usually studied together with [[Proportional asymptotics]], $p/n \to \gamma \in (0,\infty)$.

```quote
Suppose we observe $p$-dimensional Gaussian vectors $X_{i}\stackrel{{\scriptstyle i.i.d}}{{\sim}}\mathcal{N}(0,\Sigma_{p})$, $i=1,\dots,n$, with $\Sigma=\Sigma_{p}$ the underlying $p$-by-$p$ population covariance matrix. [...] [Spike($\ell_{1},\ldots,\ell_{r}$)] The $r$ “spikes” $\ell_{1}>\ldots>\ell_{r}\geq 1$ are fixed independently of $n$ and $p_{n}$, and $\ell_{r+1}=\ldots=\ell_{p_{n}}=1$.
```

> [!notation]
> - $\rho_j$ — the population eigenvalue of spike $j$: the variance of the inputs along the direction $u_j$. The source writes it `\ell_j`.
> - $u_j$ — the unit population eigenvector of spike $j$, one of the spike directions.
> - $r$ — the number of spikes, fixed as $p$ and $n$ grow.
> - $P$ — the rank-$r$ perturbation matrix of the source's multiplicative form, whose non-zero eigenvalues are $\rho_j - 1$.

## Remarks

- The definition fixes the distribution of the inputs and nothing else. The labels, the estimator that is applied and the sizes of $p$ and $n$ are separate parts of a setup; a result that holds for the model names them itself.
- The source states the model through the eigenvalues of $\Sigma$ alone, with the remaining eigenvalues equal to one. The display above is the same statement in terms of orthonormal eigenvectors, by the spectral theorem.
- The source takes $p/n \to \gamma$ with $0 < \gamma \le 1$, so that the sample covariance has no atom at zero. The definition itself does not restrict $\gamma$; the results on this page state the range in which each holds.
- The model is the signal-in-noise counterpart of the null model of [[Marchenko-Pastur law]]: setting every $\rho_j = 1$ leaves isotropic Gaussian inputs whose sample covariance has the Marchenko–Pastur spectrum. A spike is a direction whose population variance is above that noise floor.
- The single-spike case is written $\Sigma = I_p + (\rho - 1) u u^\top$, with one population eigenvalue $\rho \ge 1$ and one direction $u$. The source's `[Spike(\ell_1, ..., \ell_r)]` is the general case; the notation of this page drops the index where there is one spike.
- [[benaychgeorges2011eigenvalues]] write the same model multiplicatively, as the sample covariance $(I_n + P_n)^{1/2} X_n (I_n + P_n)^{1/2}$ of a Wishart matrix $X_n$, with $P_n$ of rank $r$ and non-zero eigenvalues $\rho_j - 1$. Their `c` is the wiki's $\gamma$, and their `l_j` is the wiki's $\rho_j$.

## See also

- [[Spiked covariance model]] — the model system this definition introduces.
- [[Proportional asymptotics]] — the limit in which its spectrum is usually studied.
- [[Marchenko-Pastur law]] — the spectrum when every spike is absent.
