---
type: conjecture
summary: For ridgeless kernel regression, a spectrum that decays slower than every power law with exponent greater than one fits benignly, a power-law spectrum fits in a tempered way, and a decay faster than every power law fits catastrophically.
status: open
provenance: published
source: "[[mallinar2022benign]]"
locator: "Section 3, after Theorem 3.1"
assumes: ["[[Gaussian design ansatz]]", "[[Kernel ridge regression (definition)]]", "[[Squared loss]]", "[[Additive label noise with mean zero]]", "[[No explicit regularization]]"]
independent-of: [initialization, regime]
uses: ["[[Effective rank of a covariance]]"]
shows: ["[[Benign overfitting]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel methods]]", "[[Tempered and catastrophic overfitting]]"]
review: draft
---

Keep the setup of [[A power-law kernel spectrum is tempered with a fixed excess]]: [[Kernel ridge regression (definition)|kernel ridge regression]] without a penalty, the [[Gaussian design ansatz]], the [[Squared loss|squared loss]] and [[Additive label noise with mean zero|label noise]] of variance $\sigma^2 > 0$. The source proves the three clauses of its Theorem 3.1 for three particular families of spectra, and states the general rule they suggest as a heuristic that it leaves unproved: a kernel whose eigenvalues decay slower than every power law $i^{-a}$ with $a > 1$ fits benignly, $\lim_{n \to \infty} R(\hat{f}_0) = \sigma^2$; a kernel whose eigenvalues decay like a power law fits in a tempered way, with a limit between $\sigma^2$ and infinity; and a kernel whose eigenvalues decay faster than every power law fits catastrophically, with the limit infinite.

```quote
This theorem strongly suggests the satisfying heuristic that decay slower than any $\alpha>1$ powerlaw is benign, powerlaw decay itself is tempered, and decay faster than any powerlaw is [...] We leave a complete proof of this heuristic as an open problem.
```

## Remarks

- The source states the heuristic right after Theorem 3.1 and says it leaves a complete proof as an open problem. The three proved clauses are [[A ridge penalty or a slowly decaying spectrum fits benignly]] and [[A power-law kernel spectrum is tempered with a fixed excess]], and the catastrophic clause of that theorem covers spectra that decay at least as fast as $i^{-\log i}$.
- The source notes that, to its knowledge, no well-known kernel in a finite dimension has a decay slower than every power law with exponent greater than one, and that finding one in closed form — which would give a ridgeless kernel regression that overfits benignly — is an interesting open problem.
- The heuristic is about the decay of the spectrum only; the target function does not enter the limit, as [[A power-law kernel spectrum is tempered with a fixed excess]] shows.
- [[Benign, tempered and catastrophic overfitting are separated by the effective ranks]] gives a characterization of the three classes in terms of the effective ranks of the spectrum, which is a different quantity from the decay rate and does not settle the heuristic: the source presents its Theorem 6 as a resolution of an open problem of the earlier paper, and the two descriptions agree on the examples they share.