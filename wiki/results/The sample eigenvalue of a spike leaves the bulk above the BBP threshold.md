---
type: result
summary: "Under proportional asymptotics with more samples than variables, a population eigenvalue above one plus the root of the aspect ratio produces a sample eigenvalue outside the Marchenko–Pastur bulk, and one below it does not."
rigor: proved
kind: theorem
provenance: published
source: "[[benaychgeorges2011eigenvalues]]"
locator: "Theorem 2.6 and Section 3.2"
assumes: ["[[Spiked covariance model (definition)]]", "[[Proportional asymptotics]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
models: ["[[Spiked covariance model]]"]
frameworks: ["[[Random matrix theory]]"]
review: draft
---

Let $x_1, \dots, x_n$ be independent draws from the [[Spiked covariance model (definition)|spiked covariance model]] with population eigenvalues $\rho_1 > \cdots > \rho_r > 1$, and let

$$\hat\Sigma = \frac{1}{n} \sum_{i=1}^{n} x_i x_i^\top$$

be the sample covariance. Assume [[Proportional asymptotics]] $p/n \to \gamma$ with $0 < \gamma < 1$. Then for each $j = 1, \dots, r$ the $j$-th largest eigenvalue $\nu_j$ of $\hat\Sigma$ satisfies, almost surely,

$$\nu_j \to \begin{cases} \rho_j\left(1 + \dfrac{\gamma}{\rho_j - 1}\right), & \rho_j > \rho_+, \\[2mm] (1 + \sqrt{\gamma})^2, & \rho_j \le \rho_+, \end{cases}$$

where $\rho_+ = 1 + \sqrt{\gamma}$ is the BBP threshold. A population eigenvalue above $\rho_+$ therefore produces a sample eigenvalue that separates from the [[Marchenko-Pastur law|Marchenko–Pastur]] bulk, and one at or below it does not.

> [!notation]
> - $\hat\Sigma$ — the sample covariance, the $p \times p$ matrix $X^\top X / n$ whose rows are the $n$ training inputs.
> - $\nu_j$ — the $j$-th largest eigenvalue of the sample covariance, in decreasing order.
> - $\rho_+$ — the BBP threshold, $1 + \sqrt{\gamma}$.

```quote
When $c>1$, there is an atom at zero so that the smallest eigenvalue of $X_{n}$ is identically zero. For simplicity, let us consider the setting when $c<1$ so that the extreme eigenvalues of $X_{n}$ converge almost surely to $a$ and $b$. Thus for $P_{n}$ with $r$ non-zero eigenvalues $\theta_{1}\geq\cdots\geq\theta_{s}>0>\theta_{s+1}\geq\cdots\geq\theta_{r}$, with $l_{i}:=\theta_{i}+1$, for $c<1$, by Theorem 2.6, we have for $1\leq i\leq s$,

$$\lambda_{i}(X_{n}(I_{n}+P_{n}))\overset{\textrm{a.s.}}{\longrightarrow}\begin{cases}l_{i}\left(1+\frac{c}{l_{i}-1}\right)&\textrm{ if }|l_{i}-1|>\sqrt{c}\\
b&\textrm{otherwise},\end{cases}$$

as $n\longrightarrow\infty$.
```

## Proof

In [[benaychgeorges2011eigenvalues]], Theorem 2.6 gives the eigenvalue limit for the multiplicative perturbation $X_n(I_n + P_n)$ of a Wishart matrix $X_n$, and Section 3.2 evaluates its transforms for the Marchenko–Pastur distribution: a spike separates when its strength exceeds the square root of the aspect ratio, the separated limit is $\rho_j(1+\gamma/(\rho_j-1))$, and the bulk edge is $(1+\sqrt{\gamma})^2$. Remark 2.10 transfers the limit to the symmetric sample covariance $(I_n+P_n)^{1/2} X_n (I_n+P_n)^{1/2}$, which has the same eigenvalues.

## Remarks

- The source writes the aspect ratio as `c`, the population eigenvalue as `l_i` and the sample eigenvalue as `\lambda_i`; this note writes them $\gamma$, $\rho_i$ and $\nu_i$. The source's `b` is the bulk edge $(1+\sqrt{\gamma})^2$, the upper edge of the [[Marchenko-Pastur law|Marchenko–Pastur]] interval.
- The displayed case of the source is `c < 1`, which is $\gamma < 1$ here: more samples than variables. The theorem is stated for a fixed number of spikes whose strengths do not grow with $n$ or $p$.
- The result is about the limiting eigenvalue. It does not state the fluctuations of the sample eigenvalue, and it does not state a rate of convergence.
- A spike below the threshold is not absent from the data; it is invisible in the sample spectrum, because its sample eigenvalue stays at the edge of the bulk. The next result says that its sample eigenvector carries no information about its direction either.

## See also

- [[Spiked covariance model]] — the model system this result is about.
- [[The sample eigenvector of a spike aligns with its direction only above the BBP threshold]] — the eigenvector counterpart.
- [[No test detects a spike below the BBP threshold under a spherical prior]] — the statistical optimality of the same threshold.
