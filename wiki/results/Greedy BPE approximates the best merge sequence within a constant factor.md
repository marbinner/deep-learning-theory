---
type: result
summary: "The greedy BPE algorithm, which makes the merge that locally maximizes the compression utility at each step, is a constant-factor approximation of the best merge sequence, the factor set by the total backward curvature at the optimum."
rigor: proved
kind: theorem
provenance: published
source: "[[zouhar2023formal]]"
locator: "Theorem 3.10"
assumes: ["[[BPE training on a single string]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
about: ["[[Tokenization]]"]
review: draft
---

Consider the BPE training problem of [[BPE training on a single string]]: a training string $\bm{x}$ over a finite alphabet, and the length-$M$ merge sequence $\bm{\mu}^\star$ that maximizes the compression utility $\kappa_{\bm{x}}$. The greedy algorithm — at each of its $M$ iterations, the valid merge that locally maximizes the compression utility, in practice the most frequent pair — returns a merge sequence $\bm{\mu}^\dagger$ whose compression utility is within a constant factor of the optimum, for every string $\bm{x}$:

$$\frac{\kappa_{\bm{x}}(\bm{\mu}^\dagger)}{\kappa_{\bm{x}}(\bm{\mu}^\star)} \ge \frac{1}{c(\mu^\star)}\bigl(1 - \exp(-c(\mu^\star))\bigr) ,$$

where $c(\mu^\star)$ is the total backward curvature of the compression utility with respect to $\bm{\mu}^\star$: $1$ minus, for the merge sequence $\bm{\mu}$ of length at most $M$ that makes it largest, the ratio of $\kappa_{\bm{x}}(\bm{\mu}\bm{\mu}^\star)-\kappa_{\bm{x}}(\bm{\mu}^\star)$ to $\kappa_{\bm{x}}(\bm{\mu})$ — how much prepending $\bm{\mu}$ to $\bm{\mu}^\star$ costs, measured against what $\bm{\mu}$ alone is worth. The paper estimates $c(\mu^\star)$ by enumeration over short strings: $\hat c = 2.5$ over all strings on an alphabet of size $5$, giving the bound $\approx 0.37$, and $\hat c_{\mathrm{Eng}} = 2.0$ restricted to English text, giving $\approx 0.43$.

```quote
#### Theorem 3.10 .

The greedy algorithm for BPE training, i.e., for learning a length $M$ merge sequence $\bm{\mu}^{\dagger}$, is $\big(\frac{1}{{\sigma(\bm{\mu}^{\star})}}(1-e^{-{\sigma(\bm{\mu}^{\star})}})\big)$-optimal: for every string $\bm{x}\in\Sigma^{*}$

$$\frac{\kappa_{\bm{x}}(\bm{\mu}^{\dagger})}{\kappa_{\bm{x}}(\bm{\mu}^{\star})}\geq\frac{1}{{\sigma(\bm{\mu}^{\star})}}(1-e^{-{\sigma(\bm{\mu}^{\star})}})$$

(10)

with respect to the optimal length $M$ merge sequence $\bm{\mu}^{\star}$.
```

> [!notation]
> - $\bm{\mu}^\dagger$ — the merge sequence the greedy algorithm returns; the source writes it bold with a dagger.
> - $\bm{\mu}^\star$ — the optimal length-$M$ merge sequence: the one that maximizes the compression utility of the training string.
> - $c(\mu^\star)$ — the total backward curvature of the compression utility with respect to $\bm{\mu}^\star$; the source writes it `\sigma(\bm{\mu}^{\star})`, and this wiki writes it $c$ because `\sigma` is the standard deviation, as declared in [[zouhar2023formal]].
> - $\hat c$, $\hat c_{\mathrm{Eng}}$ — the estimates of $c(\mu^\star)$ by enumeration over strings of length at most $15$ and merge sequences of length at most $4$: $\hat c = 2.5$ over all strings on an alphabet of size $5$, and $\hat c_{\mathrm{Eng}} = 2.0$ over English text; the source writes the second `\hat\sigma_N`, with `N` for natural language.
> - $\kappa_{\bm{x}}(\cdot)$, $\bm{x}$, $\mathcal{C}$, $M$ — the compression utility, the training string, its alphabet and the number of merges, as in [[BPE training on a single string]], which declares them.

## Proof

The source proves it in Appendix A, through hierarchical sequence submodularity of the compression utility (Proposition 3.8) and the definition of the total backward curvature (Definition 3.9): submodularity bounds the loss of the greedy sequence against any other, and the curvature converts that bound into the constant factor above.

## Remarks

- The guarantee is about the compression utility of the training string — the number of characters the merge sequence removes from it — and says nothing about the downstream language-model loss or about how the tokenizer behaves on fresh strings.
- The factor $\frac{1}{c}(1-\exp(-c))$ is constant in the length of the string: the greedy algorithm cannot be arbitrarily suboptimal as the sequence grows. The paper's own remark is that "more important than the particular bound value is that it is constant".
- The total backward curvature has no formal bound: the constants $0.37$ and $0.43$ are estimates from enumeration over strings of length at most $15$ and merge sequences of length at most $4$, not theorems (Section 3.3).