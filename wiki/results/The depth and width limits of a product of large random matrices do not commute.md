---
type: result
summary: "For a product of Gaussian random matrices the depth and width limits of the log-norm do not commute: the two iterated limits differ, and the joint limit gives a Gaussian log-norm that neither reaches."
rigor: proved
kind: theorem
provenance: published
source: "[[hanin2019products]]"
locator: "Section 1.1, Eqs. (9) and the sentences around it"
assumes: ["[[Joint scaling limit of the number of factors and the widths]]"]
independent-of: [data, target, objective, algorithm]
shows: []
quantity: []
uses: ["[[Input-output Jacobian]]"]
models: []
architectures: []
about: ["[[Vanishing and exploding gradients]]", "[[Free probability and random matrices]]"]
review: draft
---

> [!notation]
> - $Z_d$ — the quantity $\frac{n_0}{n_d} \lVert M^{(d)} u \rVert_2^2$, whose logarithm the source calls the free energy; $M^{(d)}$ the product of $d$ random matrices and $u$ the fixed unit vector, as in [[The log-norm of a product of many large random matrices is asymptotically Gaussian]].
> - $\chi^2_n$ — the chi-squared random variable with $n$ degrees of freedom.

Let the factors of the product $M^{(d)} = X^{(d)} \cdots X^{(1)}$ have $p = 1$ and standard Gaussian entries — the source's "$p=1$ and $\mu=\mathcal{N}(0,1)$, the standard Gaussian measure" — and let $u$ be a fixed unit vector; the widths $n_1, \dots, n_d$ of the factors are the numbers the source sends to infinity, keeping $n_0$ fixed, as in [[Joint scaling limit of the number of factors and the widths]]. Then, by the rotational invariance of the i.i.d. Gaussian matrices,

$$Z_d \stackrel{d}{=} \prod_{i=1}^{d} \chi^2_{n_i} / n_i ,$$

a product of independent chi-squared variables (the source's Eq. (9)). This representation makes the two iterated limits explicit, and they differ:

- **Width first, at a fixed number of factors.** With $d$ fixed and $\min\{n_i\} \to \infty$, each factor satisfies $\chi^2_{n_i}/n_i \approx 1 + O(n_i^{-1/2})$, so $\log Z_d \to 0$ almost surely: the log-norm degenerates to zero.
- **Depth first, at bounded widths.** If the widths $n_i$ are uniformly bounded, then $\log Z_d \to \infty$ almost surely; and with $n_i \equiv n$ fixed, $\log Z_d$ needs a $\frac{1}{d}$ rescaling to converge, to $\mathbb{E}[\log \lVert M^{(1)} u \rVert^2]$ almost surely.

In particular,

$$\lim_{d\to\infty}\,\lim_{n_1,\dots,n_d\to\infty} \log Z_d \;\neq\; \lim_{n_1,\dots,n_d\to\infty}\,\lim_{d\to\infty} \log Z_d ,$$

neither iterated limit being the Gaussian limit of [[The log-norm of a product of many large random matrices is asymptotically Gaussian]]: the joint scaling limit in which the number of factors and the widths grow together, with $\sum_i 1/n_i$ bounded, is a third regime, reached along paths such as $n_i = 2\beta^{-1} d$, and it gives $\log Z_d \to \mathcal{N}(-\beta/2, \beta)$. The source relates the non-commutativity to the local statistics of the singular values of $M^{(d)}$ being sensitive to the order of the limits, and notes that the global density of the Lyapunov exponents can be the same triangular law in both iterated orders while the local behavior, such as the fluctuations of the top Lyapunov exponent, differs (Section 1.2).

```quote
This asymptotic normality for $\ln(Z_{d}(\vec{u}))$ cannot be seen by taking the limits $d\to\infty$ and $\min\{n_{i}\}$ to infinity one after the other. [...] In the limit where $d$ is fixed and $\min\{n_{i},\,i\geq 1\}\to\infty,$ we have $\chi_{n_{i}}^{2}/n_{i}\approx 1+O(n_{i}^{-1/2})$ and so [...] $\lim_{\min{n_{i}}\to\infty}\mathcal{\ln}(Z_{d}(\vec{u})) = 0\qquad\text{almost surely.}$ On the other hand, if the $n_{i}$ are uniformly bounded, then we have [...] $\lim_{d\to\infty}\mathcal{\ln}(Z_{d}(\vec{u})) = \infty\qquad\text{almost surely.}$ [...] $\lim_{d\to\infty}\lim_{n_{1},\ldots,n_{d}\to\infty}\mathcal{\ln}(Z_{d}(\vec{u}))\neq\lim_{n_{1},\ldots,n_{d}\to\infty}\lim_{d\to\infty}\ln(Z_{d}(\vec{u})),$ making (8) an interesting regime for $\ln(Z_{d}(\vec{u}))$. The non-commutativity of the $n_{i},d\to\infty$ limits is well-known [1, 7, 19] and is related to the fact that the local statistics of the singular values of ${M}^{(d)}$ are sensitive to the order in which the limits above are taken.
```

## Proof

In the source, Section 1.1. The equality in distribution (9) follows from the rotational invariance of i.i.d. Gaussian matrices: for $p = 1$ the squared norm of the product applied to a fixed unit vector is, up to the deterministic factor $n_0/n_d$, a product of independent chi-squared variables divided by their degrees of freedom. The width-first limit then follows from $\chi^2_n/n \to 1$ almost surely as $n \to \infty$ at fixed $d$, and the depth-first limit from the almost-sure behavior of $\log(\chi^2_n/n)$ at fixed $n$; for $n_i \equiv n$ fixed, the source states that the logarithm of $Z_d$ converges only with an additional $1/d$ rescaling, to $\mathbb{E}[\log \lVert M^{(1)} u \rVert^2]$ almost surely.

## Remarks

- The result holds for no model system or architecture of the wiki: it is a statement about a product of random matrices, and its only neural-network reading is the ReLU-Jacobian corollary of the same paper, which the wiki records separately ([[The input-output Jacobian of a deep ReLU network with iid weights has a log-norm that is asymptotically Gaussian in the joint depth-width limit]]). The two setup parts the source does not pin down are left out: the architecture of the product (none — it is a matrix product) and the initialization (the i.i.d. entry distribution with the paper's four conditions, which the assumption note [[Joint scaling limit of the number of factors and the widths]] states for the widths and the source's conditions (i)–(iv) for the entries).
- Through Proposition 2 and Corollary 3 of the same paper, the joint limit transfers to the log-norm of the [[Input-output Jacobian]] of a deep ReLU network, which is Gaussian with the variance $\beta$ of [[The input-output Jacobian of a deep ReLU network with iid weights has a log-norm that is asymptotically Gaussian in the joint depth-width limit]]. The paper proves the non-commutativity of the two iterated limits only for the matrix product itself, in the case $p=1$ with Gaussian entries (Section 1.1); it proves no iterated limit for the Jacobian. For Gaussian entries the same chi-squared computation as for $p=1$ suggests the two iterated limits also differ at $p=\frac{1}{2}$, where the Jacobian lives, but this is an inference, not a statement of the source.
- The result does not say which observables of a *trained* network depend on the order of the limits: every statement above is at initialization, with the weights random and nothing trained. For a trained network the question is raised as future work with no theorem behind it ([[peluchetti2019infinitely]], Section 5 and Appendix C); the page [[Interaction between depth and width limits]] collects what is known about it.