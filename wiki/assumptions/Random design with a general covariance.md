---
type: assumption
summary: The design matrix is Z Sigma^{1/2} with i.i.d. centered unit-variance entries, a deterministic positive semidefinite covariance of bounded operator norm, and a limiting spectral distribution on the nonnegative half line.
axis: data
source: "[[dobriban2015high]]"
locator: "Assumption A and Theorem 2.1"
models: ["[[Linear regression]]"]
review: draft
---

The design matrix $X \in \mathbb{R}^{n \times p}$ is generated as $X = Z \Sigma^{1/2}$, where $Z$ has i.i.d. entries with mean zero and variance one and a finite twelfth moment uniformly bounded, and $\Sigma$ is a deterministic $p \times p$ positive semidefinite covariance matrix with uniformly bounded operator norm. The empirical spectral distribution of $\Sigma$ converges weakly to a limiting probability distribution supported on $[0, \infty)$.

```quote
The data $X\in\mathbb{R}^{n\times p}$ is generated as
$\smash{X=Z\,\Sigma^{1/2}}$ for an $n\times p$ matrix $Z$ with i.i.d. entries satisfying $\smash{\mathbb{E}\left[Z_{ij}\right]=0}$ and $\smash{\operatorname{Var}\left[Z_{ij}\right]=1}$, and a deterministic $p\times p$ positive semidefinite covariance matrix $\Sigma$.
[...]
The spectral distribution $\smash{F_{\Sigma}}$ of $\Sigma$ converges to a limit probability distribution $H$ supported $\smash{[0,\,\infty)}$, called the population spectral distribution (PSD).
[...]
suppose moreover that the eigenvalues of $\Sigma$ are uniformly bounded above: [...]
$\|\Sigma\|_{op}\leq C$, for all $p$. Also assume $\smash{\mathbb{E}\left[Z_{ij}^{12}\right]<C}$ for all $p$.
```

> [!notation]
> - $Z$ — the $n \times p$ matrix with i.i.d. entries of mean zero and variance one; the design is $X = Z\Sigma^{1/2}$.

## Remarks

- The source also assumes the proportional limit of the aspect ratio, which is stated separately as [[proportional asymptotics]].
- The source calls the limiting spectral distribution of the population covariance by another letter and uses a single constant for the uniform bounds on the operator norm and the twelfth moment.
