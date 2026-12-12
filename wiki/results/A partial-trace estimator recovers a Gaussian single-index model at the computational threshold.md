---
type: result
summary: "A partial-trace estimator recovers the direction of a Gaussian single-index model from a number of samples of order the input dimension to the power half its generative exponent, plus a term set by the accuracy."
rigor: proved
kind: theorem
provenance: published
source: "[[damian2024computational]]"
locator: "Theorem 4.1"
assumes: ["[[Gaussian single-index model (definition)]]"]
uses: ["[[Generative exponent]]"]
independent-of: [architecture, initialization, objective, regime]
models: ["[[Single-index models]]"]
review: draft
---

Let $(x, y)$ follow a [[Gaussian single-index model (definition)|Gaussian single-index model]] whose law $\mathcal{P}$ is known to the algorithm, with generative exponent $k^\star$. Then there is an algorithm, Algorithm 1 of the source, that runs in time polynomial in $d$ and, for every $\delta > 0$, returns an estimate $\hat w$ with

$$(\hat w \cdot w^\star)^2 \ge 1 - \delta^2$$

with probability at least $1 - 2\exp(-d^{\varrho})$ from $n \gtrsim \tilde\nu_{k^\star}^{-2}\,d^{k^\star/2} + \tilde\nu_{k^\star}^{-2}\,\delta^{-2}\,d$ samples, up to logarithmic factors, where $\tilde\nu_{k}=\nu_{k}/\log^{k}(3/\nu_{k})$ is the signal strength of the source after the logarithmic correction and $\varrho$ is a constant that depends only on $k^\star$.

```quote
Let $\{(x_{i},y_{i})\}_{i=1}^{n}$ be i.i.d. samples from $\mathbb{P}_{w^{\star},\mathsf{P}}$. For any $\epsilon>0$ and $k\geq 1$, there exists a constant $C_{k}$ depending only on $k$ and a denoiser $\mathcal{T}:\mathbb{R}\to\mathbb{R}$ such that if $\tilde{\lambda}_{k}=\lambda_{k}/\log^{k}(3/\lambda_{k})$ and $n\geq C_{k}[d^{k/2}/\tilde{\lambda}_{k}^{2}+d/(\tilde{\lambda}_{k}^{2}\epsilon^{2})],$ Algorithm 1 applied to samples $\{(x_{i},\mathcal{T}(y_{i}))\}_{i=1}^{n}$ returns a vector $\hat{w}$ with $(\hat{w}\cdot w^{\star})^{2}\geq 1-\epsilon^{2}$ with probability greater than $1-2e^{-d^{c}}$ for a constant $c=c(k)$ depending only on $k$.
```

> [!notation]
> - $\delta$ — the accuracy to which the direction is recovered.
> - $\tilde\nu_{k}$ — the signal strength $\nu_k$ divided by $\log^{k}(3/\nu_{k})$, the logarithmic correction of the source.
> - $\varrho$ — the exponent in the failure probability, which depends only on the generative exponent.

## Proof

The source proves the statement in Appendix F. The algorithm transforms each label by a denoiser built from the conditional Hermite moment $\zeta_{k^\star}$, forms the $k^\star$-th Hermite tensor of each input weighted by the transformed label, and reduces it by a partial trace: for even $k^\star$ to a matrix, whose top eigenvector is the estimate, and for odd $k^\star$ to a vector, refined by tensor power iterations. Corollary 4.4 chooses the exponent by a goodness of fit on a held-out sample when it is unknown, under the source condition of Assumption 4.3.

## Remarks

- The source's Theorem 1.4 states the result informally, as an efficient algorithm that succeeds from $n \gtrsim d^{\max(1, k^\star/2)}$ samples, even when the law is misspecified; the precise statement is Theorem 4.1 above, whose rate carries the term $\tilde\nu_{k^\star}^{-2}\delta^{-2}d$ that the accuracy sets, with the signal strength after the logarithmic correction.
- The leading term matches the [[Statistical-query algorithms need polynomially more samples for a Gaussian single-index model|statistical-query lower bound]] at $n \asymp d^{k^\star/2}$.
- The source assumes throughout that the law $\mathcal{P}$ is known to the algorithm; the version for an unknown law and unknown exponent is Corollary 4.4, under the source condition of Assumption 4.3 (Section 1.1 and Section 4).
- The source notes that the power iterations are not themselves statistical queries, so the comparison with the statistical-query lower bound is not exact (Section 7).
- The algorithm is stated for the [[Single-index models|single-index model]]; it is not a training procedure for a neural network.
