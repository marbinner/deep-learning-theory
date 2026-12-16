---
type: result
summary: "No polynomial test of degree O(log d)^2 distinguishes a planted subspace of a Gaussian multi-index model from the null built from its leap decomposition below the sample size d to the power half the generative leap exponent."
rigor: proved
kind: theorem
provenance: published
source: "[[damian2025generative]]"
locator: "Theorem 1"
models: ["[[Multi-index models]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Bounded number of latent coordinates as the dimension grows]]"]
uses: ["[[Weak recovery of a signal]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
review: draft
---

Let the inputs be standard Gaussian in $\mathbb{R}^d$ and let the labels follow a law whose dependence on the input runs through an unknown subspace of $r = O_d(1)$ directions, with $d \gg \max(r, k^\star)$, where $k^\star$ is the exponent of the largest leap of the model. Consider the detection problem between the planted model, in which the residual input carries a further planted structure of dimension larger than the first leap, and the null distribution built from the same label law and a Gaussian residual input. Fix any degree $D = O(\log(d)^2)$ and any sample size $n = O(d^{k^\star/2 - \gamma})$ with $\gamma > 0$. Then the likelihood ratio of the two hypotheses has projection onto polynomials of degree at most $D$ of $L_2$ norm $1 + o_d(1)$ under the null, so no polynomial of degree $D$ in the $n$ samples weakly separates the two hypotheses, in the sense that [[Weak recovery of a signal|weak recovery]] is out of reach: no low-degree polynomial test detects the planted structure from fewer than $\tilde\Omega(d^{k^\star/2})$ samples.

```quote
Consider $d\gg\max(r,{k^{\star}})$, $D=O(\log(d)^{2})$, and $n=O(d^{{k^{\star}}/2-\gamma})$ for any $\gamma>0$. [...] In other words, any degree-$D$ polynomial test needs $n\geq\tilde{\Omega}(d^{{k^{\star}}/2})$ samples to weakly detect $\mathbb{H}_{1}$ from $\mathbb{H}_{0}$.
```

> [!notation]
> - $r$ — the dimension of the index subspace of the multi-index model.
> - $k^\star$ — the exponent of the largest leap of the model: the generative leap exponent, the largest of the leap exponents of its leap decomposition.
> - $D$ — the degree of the polynomial test: the largest total degree in the samples.
> - $\gamma$ — the exponent by which the sample size falls short of $d^{k^\star/2}$.

## Proof

The source proves it in Appendix B. The proof bounds the low-degree moments of the likelihood ratio of the two hypotheses by the Hermite tensors of the leap decomposition, and shows that below the sample size the ratio is close in $L_2$ of the null to its projection on polynomials of degree at most $D$; a projection of norm $1 + o_d(1)$ rules out weak separation, which the source cites from Proposition 6.2 of reference [12] in its own numbering.

## Remarks

- The source writes the two hypotheses `$\mathbb{H}_1$` and `$\mathbb{H}_0$`; the detection problem is built in Section 3 from the leap decomposition of the model: $\bar S$ is the subspace of dimension $r_0$ associated with the largest leap, and the null hypothesis is the product of the label law with a Gaussian residual input.
- A bound on the norm of the projection is a statement about tests that are polynomials of degree at most $D$ in the samples, and the source says that polynomial tests of degree growing faster than $\log d$ are a step towards ruling out all noise-tolerant polynomial-time algorithms (Section 3). It is not a bound for every efficient algorithm.
- The detection problem is dominated by the estimation problem: the source says that detecting planted structure is a necessary byproduct of estimating the index space (Section 3), following reference [35] in its own numbering, so the same sample size is a lower bound for every low-degree estimator of the index space.
- The source extends the low-degree lower bound of the single-index setting of reference [35] to this setting, and says that a statistical-query translation of it picks up extra dimension factors for asymmetric structures, as in tensor PCA; it cites reference [41], which establishes statistical-query lower bounds of order $\Theta(d^{k^\star})$ queries for the multi-index setting, and references [27, 26], which obtain sample-size lower bounds of order $\Theta(d^{k^\star/2})$.
- The source writes the exponent `k^*`, the degree `D` and the dimension `d`; this note keeps them.
