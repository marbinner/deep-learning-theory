---
type: result
summary: "For a single spike with more samples than variables, the squared overlap between the sample eigenvector and the spike direction tends to a positive constant above the BBP threshold and to zero below it."
rigor: proved
kind: theorem
provenance: published
source: "[[benaychgeorges2011eigenvalues]]"
locator: "Theorem 2.8 and Section 3.2"
assumes: ["[[Spiked covariance model (definition)]]", "[[Proportional asymptotics]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
models: ["[[Spiked covariance model]]"]
frameworks: ["[[Random matrix theory]]"]
review: draft
---

Let the inputs be drawn from the [[Spiked covariance model (definition)|spiked covariance model]] with a single spike: population eigenvalue $\rho > 1$ and unit direction $u$. Let $\hat\Sigma$ be the sample covariance, $\nu_1$ its largest eigenvalue, and $v$ a unit eigenvector of $\hat\Sigma$ associated with $\nu_1$. Assume [[Proportional asymptotics]] $p/n \to \gamma$ with $0 < \gamma < 1$. Then, almost surely,

$$|\langle u, v\rangle|^2 \to \begin{cases} c(\rho)^2 = \dfrac{1 - \gamma/(\rho-1)^2}{1 + \gamma/(\rho-1)}, & \rho \ge \rho_+, \\[2mm] 0, & \rho < \rho_+, \end{cases}$$

with $\rho_+ = 1+\sqrt{\gamma}$. Above the threshold the sample eigenvector keeps a positive overlap with the spike direction, but the overlap is strictly below one, so the direction is not recovered exactly. At and below the threshold the overlap vanishes.

> [!notation]
> - $\nu_j$ — the $j$-th largest eigenvalue of the sample covariance, in decreasing order.
> - $v$ — a unit eigenvector of the sample covariance associated with its largest eigenvalue.
> - $c(\rho)$ — the limiting cosine between the sample eigenvector and the spike direction, as a function of the population eigenvalue.
> - $\rho_+$ — the BBP threshold, $1 + \sqrt{\gamma}$.

```quote
In the setting where $r=1$ and $P=\theta\,uu^{*}$, let $l=\theta+1$ and let $\widetilde{u}$ be a unit-norm eigenvector of $X_{n}(I+P_{n})$ associated with its largest (or smallest, depending on whether $l>1$ or $l<1$) eigenvalue. [...] Let $\widetilde{v}$ be a unit eigenvector of $S_{n}=(I_{n}+P_{n})^{1/2}X_{n}(I_{n}+P_{n})^{1/2}$ associated with its largest (or smallest, depending on whether $l>1$ or $l<1$) eigenvalue. Then, by Theorem 2.8 and Remark 2.10, we have

$$|\langle\widetilde{v},u\rangle|^{2}\overset{\textrm{a.s.}}{\longrightarrow}\begin{cases}\frac{1-\frac{c}{(l-1)^{2}}}{1+\frac{c}{l-1}}&\textrm{if \(|l-1|\geq\sqrt{c}\),}\\
0&\textrm{if \(|l-1|<\sqrt{c}\).}\end{cases}$$

The result has been established in [30] for the eigenvector associated with the largest eigenvalue. We generalize it to the eigenvector associated with the smallest one.
```

## Proof

In [[benaychgeorges2011eigenvalues]], Theorem 2.8 gives the limiting projection of the eigenvector of the multiplicatively perturbed matrix onto the spike, and Section 3.2 evaluates it for the Marchenko–Pastur bulk: the squared projection is the ratio in the display above the square root of the aspect ratio and zero below it. Remark 2.10 transfers the statement to the symmetric sample covariance $(I_n+P_n)^{1/2} X_n (I_n+P_n)^{1/2}$.

## Remarks

- The source writes the aspect ratio as `c`, the population eigenvalue as `l` and the sample eigenvector as `\widetilde{v}`; this note writes them $\gamma$, $\rho$ and $v$. The source's `\widetilde{u}` is the eigenvector of $X_n(I_n+P_n)$, a different vector with the same limiting projection onto $u$.
- Above the threshold the overlap is strictly less than one, and $c(\rho)^2 \to 1$ only as $\rho \to \infty$. This is the eigenvector inconsistency of the model: knowing the sample eigenvector does not give the spike direction exactly, however many samples are taken at fixed $p/n$.
- The result is for one spike. For several spikes the source's Theorem 2.7 gives the projection onto each perturbing eigenspace, and the projections onto the other spike directions tend to zero; the single-spike formula above is the case displayed in Section 3.2.
- The source's case is $c < 1$, that is $\gamma < 1$ here. The result is asymptotic and does not give a finite-sample confidence region for the angle.

## See also

- [[Spiked covariance model]] — the model system this result is about.
- [[The sample eigenvalue of a spike leaves the bulk above the BBP threshold]] — the eigenvalue counterpart.
- [[No test detects a spike below the BBP threshold under a spherical prior]] — the statistical optimality of the same threshold.
