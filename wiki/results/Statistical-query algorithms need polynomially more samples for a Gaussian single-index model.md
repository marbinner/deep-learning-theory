---
type: result
summary: "No polynomial-time statistical-query algorithm recovers the direction of a Gaussian single-index model from fewer samples than the input dimension to the power half its generative exponent."
rigor: proved
kind: theorem
provenance: published
source: "[[damian2024computational]]"
locator: "Theorem 1.2"
assumes: ["[[Gaussian single-index model (definition)]]", "[[Statistical query algorithm (definition)]]"]
uses: ["[[Generative exponent]]"]
independent-of: [architecture, initialization, objective, regime]
models: ["[[Single-index models]]"]
review: draft
---

Let $(x, y)$ follow a [[Gaussian single-index model (definition)|Gaussian single-index model]] with generative exponent $k^\star$. Then any algorithm that uses $q = d^{r}$ queries to the VSTAT oracle, with $r \le d^{1/4}$ and $\nu_{k^\star}^2 \ge r\,d^{-1/2}$, and that returns a direction $\hat w$ with $|\hat w \cdot w^\star|$ above $d^{-1/2}$ up to logarithmic factors, needs

$$n \ge c_{k^\star}\,\nu_{k^\star}^{-2}\,(d/r^{2})^{k^\star/2}$$

samples; under the standard heuristic that the VSTAT oracle measures the complexity of an algorithm that uses $n$ samples, a polynomial number of queries needs $n \gtrsim d^{k^\star/2}$.

```quote
Given $\mathsf{P}\in\mathcal{G}$ and $n$ i.i.d. samples from $\mathbb{P}_{w^{\star},\mathsf{P}}$, there exists an explicit exponent ${k^{\star}}={k^{\star}}(\mathsf{P})<\infty$ such that no polynomial time SQ-algorithm can succeed in recovering $w^{\star}$ unless $n\gtrsim d^{{k^{\star}}/2}$.
```

> [!notation]
> - $q$ — the number of statistical queries that an algorithm asks.
> - $r$ — the exponent in the number of queries, $q = d^r$.
> - $c_{k^\star}$ — a constant that depends only on the generative exponent.

## Proof

The precise form is Theorem 3.2, proved in Section E.2. The proof bounds the statistical-query dimension of the model: by Lemma 3.1 the relative chi-squared divergence of two planted models with directions $w$ and $w'$ is $\sum_{k \ge k^\star} (w \cdot w')^k \nu_k^2$, whose first non-zero term is of order $d^{-k^\star/2}$, and the bound on the dimension of the resulting family of distributions gives the sample lower bound.

## Remarks

- The source states the precise form as Theorem 3.2 and reads off from it the informal Theorem 1.2, quoted above: under the VSTAT heuristic, no polynomial-time SQ algorithm recovers $w^\star$ unless $n \gtrsim d^{k^\star/2}$.
- The theorem bounds the samples needed to return a direction correlated with $w^\star$ at the rate $d^{-1/2}$, up to logarithmic factors; it is a lower bound on the samples that an algorithm of this class needs, not on the time of an arbitrary algorithm.
- The source also proves a low-degree lower bound (Theorem 3.5 and Corollary 3.6), under the conjecture that low-degree polynomials detect what polynomial-time algorithms can detect (Conjecture 3.4).
- The statement is for the [[Single-index models|single-index model]] class; it does not mention a network, and the algorithm that the bound rules out is any statistical-query algorithm, not a particular training procedure.
