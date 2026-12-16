---
type: result
summary: In the proportional limit, a weighted trace of the sample covariance resolvent converges almost surely to an explicit integral against the limiting population spectrum and the Stieltjes transform of the sample spectrum.
rigor: proved
kind: theorem
provenance: published
source: "[[ledoit2009eigenvectors]]"
locator: "Theorem 1.2"
assumes: ["[[Sample covariance with a population covariance]]", "[[Proportional asymptotics]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
uses: ["[[Stieltjes transform of a measure]]"]
about: ["[[Deterministic equivalents]]"]
frameworks: ["[[Deterministic equivalents]]", "[[Random matrix theory]]"]
review: draft
---

Let the design matrix $X \in \mathbb{R}^{n \times p}$ and population covariance $\Sigma$ satisfy the [[sample covariance with a population covariance]] condition, and let $p/n \to \gamma$ under [[proportional asymptotics]]. Write $\hat\Sigma = n^{-1}\Sigma^{1/2}X^\top X\Sigma^{1/2}$ for the sample covariance, $F$ for its limiting eigenvalue distribution, and $s_F(z)$ for the [[Stieltjes transform of a measure|Stieltjes transform]] of $F$. Let $g$ be a bounded real function on the support of the limiting population spectrum with finitely many discontinuities. Then for every $z$ in the upper half plane, the weighted trace

$$\Phi_n^g(z) = \frac{1}{p}\operatorname{tr}\!\left[(\hat\Sigma - zI_p)^{-1} g(\Sigma)\right]$$

converges almost surely as $n \to \infty$ to the nonrandom function

$$\Gamma^g(z) = \int_{-\infty}^{\infty} \left\{\tau\left[1 - \gamma - \gamma z\, s_F(z)\right] - z\right\}^{-1} g(\tau)\,\mathrm{d}\nu(\tau),$$

where $\nu$ is the limiting spectral distribution of the population covariance. The convergence is for every $z$ in the upper half plane, and the limit is a weighted version of the Marchenko–Pastur equation: with $g \equiv 1$ it is the equation for the Stieltjes transform of the limiting sample eigenvalue distribution.

```quote
#### Theorem 1.2 .

Assume that conditions $(H_{1})-(H_{4})$ are satisfied.
Let $g$ be a (real-valued) bounded function defined on $[h_{1},h_{2}]$ with finitely many points of discontinuity. Then there exists a nonrandom function $\Theta^{g}$ defined over $\mathbb{C}^{+}$ such that $\Theta_{N}^{g}(z)=N^{-1}{\sf Tr}\left[(S_{N}-zI)^{-1}g(\Sigma_{N})\right]$ converges a.s. to $\Theta^{g}(z)$ for all $z\in\mathbb{C}^{+}$. Furthermore, $\Theta^{g}$ is given by:

$$\forall z\in\mathbb{C}^{+},\;\Theta^{g}(z)=\int_{-\infty}^{+\infty}\left\{\tau\left[1-\gamma^{-1}-\gamma^{-1}zm_{F}(z)\right]-z\right\}^{-1}g(\tau)dH(\tau).$$

(5)
```

> [!notation]
> - $F$ — the limiting spectral distribution of the sample covariance $\hat\Sigma$.
> - $s_F(z)$ — the Stieltjes transform of the asymptotic eigenvalue density of the model; the source writes it $m(z)$.
> - $g$ — a bounded real-valued function on the support of the population spectrum with finitely many discontinuities.
> - $\Phi_n^g(z)$ — the weighted trace $p^{-1}\operatorname{tr}[(\hat\Sigma - zI_p)^{-1}g(\Sigma)]$; the source writes it with the letter $\Theta$.
> - $\Gamma^g(z)$ — the deterministic limit of the weighted trace; the source writes it with the letter $\Theta$.
> - $z$ — the complex spectral parameter in the upper half plane.
> - $\mathbb{C}^{+}$ — the complex upper half plane.
> - $\tau$ — the variable of integration over the support of $\nu$.

## Proof

In the source, Section 2. It follows the arguments of the Marchenko–Pastur equation and passes through an induction on polynomial weights before extending to bounded functions with finitely many discontinuities.

## Remarks

- The source writes the dimension and the number of samples with letters of its own, and its ratio runs from samples to dimension; the wiki writes $p$ for the feature dimension and $n$ for the samples, so the source's ratio is the reciprocal of the wiki's $\gamma = p/n$ and its factor $\gamma^{-1}$ becomes $\gamma$ in the displayed kernel. The note writes $s_F$ for the source's $m_F$.
- The source states the result for real or complex entries with a finite twelfth moment; the note states the real case of the condition.
- The theorem is about the inputs and the covariance alone: it holds whatever the labels, model or estimator are, which is why those parts are listed under `independent-of`.
- Choosing $g$ to be an indicator function gives the asymptotic projections of sample eigenvectors onto population eigenvectors, and choosing $g(\tau)=\tau$ gives the optimal nonlinear shrinkage of the sample eigenvalues; these applications are Sections 1.2 and 1.3 of the source.
