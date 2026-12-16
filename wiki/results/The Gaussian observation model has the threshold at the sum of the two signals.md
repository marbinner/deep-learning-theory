---
type: result
summary: "In the Gaussian observation model of the contextual stochastic block model, the planted partition is weakly recovered exactly when the two signals add above one: below, no estimator correlates; above, a fixed matrix's top eigenvector does."
rigor: proved
kind: theorem
provenance: published
source: "[[deshpande2018contextual]]"
locator: "Theorem 6"
models: ["[[Contextual stochastic block model]]"]
assumes: ["[[A two-cluster contextual block model with known strengths]]", "[[The Gaussian observation model]]", "[[Proportional asymptotics]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
shows: ["[[Weak recovery of a signal]]"]
review: draft
---

In the [[Contextual stochastic block model (definition)|contextual stochastic block model]] under the [[The Gaussian observation model|Gaussian observation model]], with $v$ drawn uniformly from $\{\pm 1\}^n$ and $p, n \to \infty$ with $p/n \to 1/\gamma$:

- If $\psi^2 + \zeta^2/\gamma < 1$, then for every estimator $\widehat{v}$ of norm $\sqrt{n}$, $\limsup_{n\to\infty} |\langle \widehat{v}, v \rangle|/n = 0$: no estimator correlates with the planted partition.
- If $\psi^2 + \zeta^2/\gamma > 1$, the estimator that is the normalized top eigenvector of

$$M(\xi_\star) = A + \frac{2\zeta^2}{\psi^2\gamma^2\xi_\star} C^\top C + \frac{\xi_\star}{2} I_n, \qquad \xi_\star = \arg\min_{\xi > 0} \lambda_{\max}(M(\xi))$$

satisfies $\liminf_{n\to\infty} |\langle \widehat{v}, v \rangle|/n > 0$ in probability. The source writes the degree separation as `$\lambda$`, the covariate strength as `$\mu$`, the covariate matrix as `B` and the graph observation as `A`; this wiki writes them $\psi$, $\zeta$, $C$, $A$ ([[Contextual stochastic block model (definition)]]).

```quote
Suppose $v$ is uniformly distributed in $\{\pm 1\}^{n}$ and we observe $A,B$ as in (8), (9). Consider the limit $p,n\to\infty$ with $p/n\to 1/\gamma$. [...] If $\lambda^{2}+\mu^{2}/\gamma<1$, then for any estimator $\widehat{v}:(A,B)\mapsto\widehat{v}(A,B)$, with $\|\widehat{v}(A,B)\|_{2}=\sqrt{n}$, we have $\limsup_{n\to\infty}|\langle\widehat{v},v\rangle|/n=0$. [...] If $\lambda^{2}+\mu^{2}/\gamma>1$, let $\widehat{v}(A,B)$ be normalized so that $\|\widehat{v}(A,B)\|_{2}=\sqrt{n}$, and proportional the maximum eigenvector of the matrix $M(\xi_{*})$, where

$\displaystyle M(\xi)=A+\frac{2\mu^{2}}{\lambda^{2}\gamma^{2}\xi}\,B^{{\sf T}}B+\frac{\xi}{2}\,{\rm I}_{n}\,,$ (12)

and $\xi_{*}=\arg\min_{\xi>0}\lambda_{\max}(M(\xi))$. Then, $\liminf_{n\to\infty}|\langle\widehat{v},v\rangle|/n>0$ in probability.
```

> [!notation]
> - $A$ — the symmetric matrix of Gaussian graph observations; the source writes its off-diagonal entries as `$A_{ij}$`.
> - $C$ — the $p \times n$ matrix of the covariates, one column per node; the source writes it `B`, which this wiki uses for the batch size.
> - $M$ — the matrix whose top eigenvector is the spectral estimator of the theorem; the source writes it `$M(\xi)$`.
> - $\xi$ — the positive parameter of $M(\xi)$, chosen to minimize its largest eigenvalue.
> - $\xi_\star$ — the minimizer $\arg\min_{\xi>0}\lambda_{\max}(M(\xi))$, the value of $\xi$ at which the estimator is taken.
> - $\psi$ — the normalized degree separation, the planted signal in the graph; the source writes it `$\lambda$`, which this wiki uses for the strength of a penalty.
> - $\gamma$ — the limit of $n/p$: the ratio of the graph's vertices to the covariate dimension; the sources write $p/n \to 1/\gamma$ (deshpande2018contextual) and $n/p \to \gamma$ (lu2020contextual), the same limit.

## Proof

In the source, Appendix A. The proof shows that the planted model is contiguous to the null model $(\psi, \zeta) = (0, 0)$ when $\psi^2 + \zeta^2/\gamma < 1$ (Lemmas 11 and 12), so no estimator correlates with the partition; above the threshold it bounds the largest eigenvalue of the random part of $M(\xi_\star)$ and shows that its top eigenvector has a positive projection onto $v$.

## Remarks

- The theorem is the exact threshold of the Gaussian observation model, where the graph entries are Gaussian instead of Bernoulli; it is the rigorous form of the source's cavity prediction for that model. For the graph model itself the threshold holds up to $o_\nu(1)$ at large degree ([[The partition is weakly recovered above the threshold up to a vanishing term at large degree]]) and exactly for every $\nu > 1$ ([[The threshold of the contextual model is sharp above average degree one]]).
- The estimator is a fixed matrix's top eigenvector, computed by a spectral method; the theorem does not say it is the best estimator, only that it correlates with the partition above the threshold.
- The matrix $M(\xi)$ combines the graph observation and the covariates through $C^\top C$, the Gram matrix of the covariates, scaled by the strength of the graph signal $\psi$: the two sources of information enter the same spectral problem, which is why one threshold covers both.
