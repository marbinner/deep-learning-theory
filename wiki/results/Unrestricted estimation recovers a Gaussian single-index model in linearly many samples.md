---
type: result
summary: "A procedure with no limit on its running time recovers the direction of a Gaussian single-index model from a number of samples linear in the input dimension."
rigor: proved
kind: theorem
provenance: published
source: "[[damian2024computational]]"
locator: "Theorem 6.1"
assumes: ["[[Gaussian single-index model (definition)]]"]
uses: ["[[Generative exponent]]"]
independent-of: [architecture, initialization, objective, algorithm]
models: ["[[Single-index models]]"]
review: draft
---

Let $(x, y)$ follow a [[Gaussian single-index model (definition)|Gaussian single-index model]] whose law $\mathcal{P}$ is known to the procedure, with generative exponent $k^\star$. Then, for every $\delta > 0$, there is a procedure — with no restriction on its running time — that returns an estimate $\hat w$ with

$$(\hat w \cdot w^\star)^2 \ge 1 - \delta^2$$

with probability at least $1 - 2\exp(-d)$ from $n$ of order $d/(\nu_{k^\star}^2 \delta^2)$, up to logarithmic factors.

```quote
For all $k\geq 1$, there exists a procedure which returns $\hat{w}$ with $(w\cdot w^{\star})^{2}\geq 1-\epsilon^{2}$ with probability at least $1-2e^{-d}$ if $n=\tilde{\Theta}\left(\frac{d}{\lambda_{k}^{2}\epsilon^{2}}\right)$.
```

> [!notation]
> - $\delta$ — the accuracy to which the direction is recovered.

## Proof

The source proves the statement in Appendix H. The procedure maximizes a certain correlation over the sphere, which needs no restriction on computation, and a corrector step applied after it gives the dependence on $\delta$ (Section 6).

## Remarks

- The source states the sample complexity as a two-sided order, `\tilde{\Theta}`; this note writes it out in words, because $\Theta$ is the neural tangent kernel in this wiki's notation.
- The theorem is stated for every integer $k \ge 1$ with $\nu_k \ne 0$; the statement above takes $k = k^\star$.
- This is the statistical side of the comparison: the rate is linear in $d$, while a statistical-query algorithm needs $n \gtrsim d^{k^\star/2}$ ([[Statistical-query algorithms need polynomially more samples for a Gaussian single-index model]]).
- The source assumes throughout that the law $\mathcal{P}$ is known to the procedure, and Appendix H builds the estimator from its conditional Hermite moment (Section 1.1 and Appendix H).
- The procedure is not efficient, and the source does not claim a running time for it.
