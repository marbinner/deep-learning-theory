---
type: result
title: "A diagonal example shows the constants of the bound are sharp"
summary: "On diagonal matrices the distance of the two eigenspaces reaches the constant of the second Davis-Kahan bound up to a factor of 1 plus epsilon, which is what the source means by the constants being sharp."
rigor: proved
kind: proposition
provenance: published
source: "[[yu2014useful]]"
locator: "Section 2, the diagonal sharpness example"
uses: ["[[Symmetric matrix perturbation setting]]", "[[The Davis-Kahan bound with a population eigen-gap]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
review: draft
---

Take $\Sigma = \mathrm{diag}(\mu_1, \dots, \mu_n)$ and $\hat\Sigma = \mathrm{diag}(\hat\mu_1, \dots, \hat\mu_n)$ with $\mu_1 = \dots = \mu_{n/2} = 3$ and $\mu_{n/2+1} = \dots = \mu_n = 1$, and $\hat\mu_1 = \dots = \hat\mu_{n/2} = 2 - \varepsilon$ and $\hat\mu_{n/2+1} = \dots = \hat\mu_n = 2$, where $\varepsilon > 0$ and $n$ is even. Since $2 - \varepsilon < 2$, the top eigenvalues of $\hat\Sigma$ are its last $n/2$ entries, so $V = (e_1, \dots, e_{n/2})$ and $\hat V = (e_{n/2+1}, \dots, e_n)$: the two top eigenspaces are orthogonal. With $q = n/2$ the population eigen-gap of the block is $\mu_q - \mu_{q+1} = 2$, and the perturbation has operator norm $\lVert \hat\Sigma - \Sigma \rVert = 1 + \varepsilon$ and Frobenius norm $\lVert \hat\Sigma - \Sigma \rVert_{\mathrm{F}} = (q(1+\varepsilon)^2 + q)^{1/2} > q^{1/2}(1 + \varepsilon)$, so the minimum in the numerator of the bounds of [[The Davis-Kahan bound with a population eigen-gap]] is $q^{1/2}\lVert \hat\Sigma - \Sigma \rVert = (n/2)^{1/2}(1 + \varepsilon)$.

For every orthogonal $q \times q$ matrix $\hat O$ with $q = n/2$,

$$\lVert \hat V \hat O - V \rVert_{\mathrm{F}} = 2^{1/2} \, \lVert \operatorname{Sin}(\hat V, V) \rVert_{\mathrm{F}} = n^{1/2} \le n^{1/2}(1 + \varepsilon) = \frac{2^{3/2}(n/2)^{1/2}\lVert \hat\Sigma - \Sigma \rVert}{\mu_q - \mu_{q+1}},$$

since $2^{3/2}(n/2)^{1/2}(1 + \varepsilon)/2 = n^{1/2}(1 + \varepsilon)$. The distance of the two eigenspaces reaches the second bound up to the factor $1 + \varepsilon$, which is what makes the constant $2^{3/2}$ sharp.

```quote
The constants presented in Theorem 2 are sharp, as the following example illustrates. Let $\Sigma=\mathrm{diag}(\lambda_{1},\ldots,\lambda_{p})$ and $\hat{\Sigma}=\mathrm{diag}(\hat{\lambda}_{1},\ldots,\hat{\lambda}_{p})$, where $\lambda_{1}=\ldots=\lambda_{d}=3$, $\lambda_{d+1}=\ldots=\lambda_{p}=1$ and $\hat{\lambda}_{1}=\ldots=\hat{\lambda}_{p-d}=2-\epsilon$, $\hat{\lambda}_{p-d+1}=\ldots=\hat{\lambda}_{p}=2$, where $\epsilon>0$ and where $d\in\{1,\ldots,\lfloor p/2\rfloor\}$. [...] for every orthogonal matrix $\hat{O}\in\mathbb{R}^{d\times d}$,

$$\|\hat{V}\hat{O}-V\|_{\mathrm{F}}=2^{1/2}\|\sin\Theta(\hat{V},V)\|_{F}=(2d)^{1/2}\leq(2d)^{1/2}(1+\epsilon)=\frac{2^{3/2}d^{1/2}\|\hat{\Sigma}-\Sigma\|_{\mathrm{op}}}{\lambda_{d}-\lambda_{d+1}}.$$
```

> [!notation]
> - $\mathrm{diag}$ — the diagonal matrix with the listed entries on its diagonal.
> - $\varepsilon$ — the distance of the sample eigenvalues from the midpoint $2$ of the gap; the source writes it `$\epsilon$`.
> - $e_j$ — the $j$-th standard basis vector of $\mathbb{R}^n$.
> - $q$ — the number of eigenvalues in the block, $q = n/2$ here; the block is the top half of the spectrum.
> - $\mathrm{op}$ — the label of the operator norm in the quote; the source writes the operator norm with this label, and the wiki writes it without.

## Remarks

- The source writes the block size as `d` and the matrix size as `p`, with eigenvalues `\lambda`; this note writes the block size as $q = n/2$ (half of the matrix size $n$) and keeps its numbers $3$, $1$, $2$. The quote keeps the source's own letters.
- The example is deterministic: it says what the bound cannot do as a function of the gap and the perturbation, not what an estimator does on any data.
- The source presents the example with the equality of the chain above and the inequality `$\le (2d)^{1/2}(1+\epsilon)$` between it and the bound: the constant $2^{3/2}$ is sharp up to the factor $1+\varepsilon$ that goes to one as $\varepsilon \to 0$. The bound (2) on the sines is not attained in this example, and the source does not claim that it is.

## See also

- [[The Davis-Kahan bound with a population eigen-gap]] — the bound the example shows to be sharp.