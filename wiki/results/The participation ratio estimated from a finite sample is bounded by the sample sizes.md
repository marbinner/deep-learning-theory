---
type: result
summary: "For a representation with uniform centered row and column norms, the naive participation ratio of a finite sample obeys a harmonic law: its inverse expectation is the sum of the inverses of the sample sizes and the true ratio."
rigor: heuristic
provenance: published
source: "[[chun2025estimating]]"
locator: "Section 3.1, Appendix B"
assumes: ["[[Uniform centered rows and columns of a representation]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Participation ratio (definition)]]"]
models: ["[[Linear regression]]"]
review: draft
---

Let a representation of $n$ stimuli by $p$ neurons form the activation matrix $\Phi \in \mathbb{R}^{n \times p}$, a random submatrix of the population activation matrix $\Phi^{(\infty)}$, and let $\gamma$ be the [[Participation ratio (definition)|participation ratio]] of the population covariance of the activations. Under [[Uniform centered rows and columns of a representation]], and for $n$, $p$ and $\gamma$ large, the participation ratio $\hat\gamma$ estimated by substituting $\Phi$ for $\Phi^{(\infty)}$ in the definition obeys

$$\mathbb{E}\left[\frac{1}{\hat\gamma}\right] \approx \frac{1}{n} + \frac{1}{p} + \frac{1}{\gamma} .$$

The estimate is therefore approximately the harmonic mean of $n$, $p$ and $\gamma$, up to a constant factor, "much like the law of parallel resistance": the estimated dimensionality of a representation is bounded above by the smaller of the number of stimuli and the number of neurons, however large the true dimensionality is. One example generative process that satisfies the assumptions is the activation $\varphi(x, w) = x^\top G w$ with $G$ a constant matrix of large dimensionality, the inputs and neuron parameters isotropic random vectors with finite variance.

```quote
We find that the naive PR estimate, i.e., the dimensionality of the sample matrix, scales as [...] under the assumptions that the norms of the rows (and also columns) of $\Phi^{(\infty)}$ are uniform and centered, and $P$, $Q$, and $\gamma$ are large (see Sec. B for details). This provides a remarkably intuitive insight: $\gamma_{\text{naive}}$ is approximately a harmonic mean of $P$, $Q$, and $\gamma$, up to a constant factor, much like the law of parallel resistance.
```

> [!notation]
> - $\hat\gamma$ — the participation ratio estimated from the finite sample, by substituting the sample activation matrix for the population one.
> - $\Phi$ — the activation matrix of the finite sample: one row per stimulus, one column per neuron.
> - $G$ — a constant matrix of large dimensionality in the example generative process.

## Derivation

The source derives the law in Appendix B by expanding the numerator and denominator of the participation ratio in indices of the population matrix and keeping the terms in which the row and column indices do not overlap: each overlapping pair contributes a term of order one against the $n^2 p^2$ terms of the average, and the leftover terms are what biases the estimate. The statement is asymptotic in $n$, $p$ and $\gamma$, and the source presents it as an approximate scaling law, not a theorem with constants.

## Remarks

- The law is about the estimator, not about the representation: a representation can have any $\gamma$ and the finite sample still reports of order $\min(n, p)$. This is why the source builds a bias-corrected estimator that averages over mutually distinct indices ([[chun2025estimating]], Section 4).
- The assumptions are uniform row and column norms of the population matrix and large $n$, $p$, $\gamma$. The source verifies the law on a noisy linear generative model in which the true dimensionality is known, and reports that the corrected estimator recovers it across wide ranges of finite $n$ and $p$ where the naive one does not (Section 4.3).
- The source writes the numbers of stimuli and neurons as `P` and `Q` and the estimate as `\gamma_{\text{naive}}`; this wiki writes them $n$ and $p$ and the estimate $\hat\gamma$.