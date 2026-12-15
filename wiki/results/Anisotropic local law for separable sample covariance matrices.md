---
type: result
summary: The resolvents of a separable sample covariance matrix and its Gram matrix are approximated in weak operator sense by explicit deterministic matrices with high probability uniformly down to spectral scales.
rigor: proved
kind: theorem
provenance: published
source: "[[knowles2014anisotropic]]"
locator: "Corollary 3.9"
assumes: ["[[Separable sample covariance with independent entries]]", "[[Regular spectral edges and bulk components]]", "[[Proportional asymptotics]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
uses: ["[[Deterministic equivalent of a resolvent]]", "[[Stieltjes transform of a measure]]"]
about: ["[[Deterministic equivalents]]"]
frameworks: ["[[Deterministic equivalents]]", "[[Random matrix theory]]"]
review: draft
---

Let $X \in \mathbb{R}^{n \times p}$ and $\Sigma$ satisfy the [[separable sample covariance with independent entries]] condition, let the edges and bulk components of the asymptotic eigenvalue density be [[regular spectral edges and bulk components|regular]], and let $p/n \to \gamma$ under [[proportional asymptotics]]. Write $Q = n^{-1}\Sigma^{1/2}X^\top X\Sigma^{1/2}$, let $\mathcal{P}(z) = (Q - zI_p)^{-1}$ and $\mathcal{Q}(z) = (n^{-1}X\Sigma X^\top - zI_n)^{-1}$, and let $s(z)$ be the Stieltjes transform of the asymptotic eigenvalue density $\varrho$ of $Q$, the unique solution with positive imaginary part of

$$\frac{1}{s(z)} = -z + \gamma\int \frac{x}{1 + s(z)x}\,\mathrm{d}\nu(x),$$

where $\nu$ is the empirical spectral distribution of $\Sigma$. For $z = E + \mathrm{i}r$ with $r > 0$, write $q(z)$ for the imaginary part of $s(z)$, and set $\Psi(z) = \sqrt{q(z)/(n r)} + 1/(n r)$. Then for every fixed $\rho > 0$, uniformly over $z$ with $|z| \ge \rho$, $|E| \le \rho^{-1}$ and $n^{-1+\rho} \le r \le \rho^{-1}$, the resolvents satisfy

$$\mathcal{Q}(z) - s(z) I_n = O_{\prec}(\Psi(z))$$

and

$$\Sigma^{-1/2}\!\left(\mathcal{P}(z) + \frac{1}{z}\left(I_p + s(z)\Sigma\right)^{-1}\right)\!\Sigma^{-1/2} = O_{\prec}(\Psi(z)).$$

The first statement is in normalized trace and weak operator sense, and the second in weak operator sense; the deterministic equivalent of the sample covariance resolvent is $-z^{-1}(I_p + s(z)\Sigma)^{-1}$.

```quote
#### Corollary 3.9 (Anisotropic local laws for $X^{*}T^{*}TX$ and $TXX^{*}T^{*}$) .

Fix $\tau>0$. Suppose that Assumption 2.1 holds. Suppose moreover that every edge $k=1,\dots,2p$ satisfying $a_{k}\geqslant\tau$ and every bulk component $k=1,\dots,p$ is regular in the sense of Definition 2.7. Then

$$R_{N}-m(z)\;=\;O_{\prec}(\Psi(z))$$

(3.13)

and

$$\Sigma^{-1/2}\biggl({R_{M}-\frac{-1}{z(1+m(z)\Sigma)}}\biggr)\Sigma^{-1/2}\;=\;O_{\prec}(\Psi(z))$$

(3.14)

uniformly in $z\in\bm{\mathrm{D}}$.
```

> [!notation]
> - $Q$ — the separable sample covariance $n^{-1}\Sigma^{1/2} X^\top X \Sigma^{1/2}$.
> - $\mathcal{P}(z)$ — the resolvent $(Q - zI_p)^{-1}$.
> - $\mathcal{Q}(z)$ — the resolvent $(n^{-1}X\Sigma X^\top - zI_n)^{-1}$.
> - $s(z)$ — the Stieltjes transform of the asymptotic eigenvalue density of the model; the source writes it $m(z)$.
> - $\varrho$ — the asymptotic eigenvalue density associated with $s$.
> - $\nu$ — the empirical spectral distribution of $\Sigma$; the source writes it $\pi$.
> - $z$ — the complex spectral parameter in the upper half plane.
> - $E$ — the real part of $z$.
> - $r$ — the imaginary part of $z$, positive; the source writes it `η`.
> - $q(z)$ — the imaginary part of $s(z)$.
> - $\Psi(z)$ — the error parameter $\sqrt{q(z)/(n r)} + 1/(n r)$.
> - $O_{\prec}$ — stochastic domination in the weak operator sense.

## Proof

In the source, Sections 3 and 7–11, by the self-consistent comparison method for anisotropic local laws.

## Remarks

- The source writes the sample size and the dimension with letters of its own, and denotes the two resolvents by those letters. This note translates to the wiki's $n$ samples and $p$ features, and writes the resolvents $\mathcal{P}$ and $\mathcal{Q}$ to keep the risk symbol $R$ free.
- The source states the result for a general deterministic factor between two matrix sizes and uses the symmetric case where the factor is $\Sigma^{1/2}$; the condition note states that symmetric case, in which the sample covariance is $n^{-1}\Sigma^{1/2}X^\top X\Sigma^{1/2}$.
- The error parameter $\Psi(z)$ depends on the spectral scale through the imaginary part of $s(z)$ and grows as the spectral parameter approaches the real axis. The regularity of the edges and bulk components is used to keep the Stieltjes transform bounded there.
