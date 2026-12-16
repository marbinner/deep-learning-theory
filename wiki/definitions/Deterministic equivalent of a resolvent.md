---
type: definition
kind: object
summary: A deterministic matrix or scalar that approximates a random resolvent, uniformly against deterministic test vectors or in normalized trace.
source: "[[knowles2014anisotropic]]"
locator: "Definition 3.3 and Corollary 3.9"
frameworks: ["[[Deterministic equivalents]]", "[[Random matrix theory]]"]
uses: ["[[Stieltjes transform of a measure]]"]
review: draft
---

Let $X \in \mathbb{R}^{n \times p}$ be the design matrix of a separable sample covariance model and let $\Sigma$ be the deterministic population covariance. For a spectral parameter $z$ in the upper half plane, let $s(z)$ be the Stieltjes transform of the asymptotic eigenvalue density, defined by the scalar equation of the model, and let $\mathcal{P}(z)$ and $\mathcal{Q}(z)$ be the resolvents of the sample covariance $Q=n^{-1}\Sigma^{1/2}X^\top X\Sigma^{1/2}$ and of the Gram matrix $n^{-1}X\Sigma X^\top$. The **deterministic equivalent** replaces the random resolvents by the deterministic matrices

$$\mathcal{P}(z) \approx -\frac{1}{z}\left(I_p + s(z)\Sigma\right)^{-1}, \qquad \mathcal{Q}(z) \approx s(z) I_n .$$

In the linearizing block formulation, where $G(z)$ is the inverse of a block matrix built from $\Sigma$ and $X$, the deterministic equivalent is the block diagonal matrix $\Pi(z)$ of the source.

```quote
Next, we introduce a deterministic matrix $\Pi$, which we shall prove is close to $G$ with high probability (in the sense of Definition 3.4 (iii) below).

#### Definition 3.3 (Deterministic equivalent of $G$) .

For $z\in\mathbb{C}_{+}$ we define the $\mathcal{I}\times\mathcal{I}$ deterministic matrix

$$\Pi(z)\;\equiv\;\Pi^{\Sigma}(z)\;\mathrel{\vbox{\hbox{.}\hbox{.}}}=\;\begin{pmatrix}-\Sigma(1+m(z)\Sigma)^{-1}&0\\
0&m(z)\end{pmatrix}\,.$$

(3.5)
```

> [!notation]
> - $Q$ — the separable sample covariance $n^{-1}\Sigma^{1/2} X^\top X \Sigma^{1/2}$.
> - $s(z)$ — the Stieltjes transform of the asymptotic eigenvalue density of the model; the source writes it $m(z)$.
> - $z$ — the complex spectral parameter in the upper half plane.
> - $\mathcal{P}(z)$ — the resolvent $(Q - zI_p)^{-1}$.
> - $\mathcal{Q}(z)$ — the resolvent $(n^{-1}X\Sigma X^\top - zI_n)^{-1}$.
> - $G(z)$ — the linearizing block matrix built from $\Sigma$ and $X$.
> - $\Pi(z)$ — the deterministic block matrix that approximates the linearizing matrix $G(z)$.

## Remarks

- The deterministic equivalent is a matrix whose closeness to the random resolvent is measured in a norm that controls quadratic forms with deterministic vectors, called anisotropic in the source; a scalar deterministic equivalent controls only the normalized trace.
- The resolvent form displayed above is Corollary 3.9 of the source, obtained from the block form of Definition 3.3 by Schur complement.
