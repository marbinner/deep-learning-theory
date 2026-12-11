---
type: result
summary: "Majority voting over k samples converges almost surely, as k grows, to the accuracy of the model's most probable answer, and the expected accuracy approaches it at an exponential rate."
rigor: proved
kind: theorem
provenance: published
source: "[[wu2025inference]]"
locator: "Theorem 1, Section 3.1; proof in Appendix A.1"
assumes: ["[[Pass-fail problems]]", "[[Majority voting]]"]
independent-of: [data, architecture, initialization, objective]
about: ["[[Test-time compute scaling]]"]
review: draft
---

Let a finite set of [[pass-fail problems]] be given, each with a true answer, and let a language model answer a problem by a reasoning path that ends in an answer of at most $T$ tokens. Draw $k$ samples for each problem and answer by [[majority voting]]. Then the accuracy converges almost surely, as $k$ grows without bound, to the fraction of problems whose true answer is the most probable answer of the model, where the probability of an answer is summed over all the reasoning paths that end in it. The expected accuracy differs from that limit by at most a constant times $\gamma^{-k}$ for some $\gamma > 1$, so the convergence is exponential in the number of samples.

```quote
Consider a dataset ${\mathcal{D}}=\{(x_{i},y_{i})\}_{i=1}^{m}$ where $x_{i}$ and $y_{i}$ denotes input and true answer, respectively. For a language model $\pi$, denote by $\mathrm{acc}_{n}^{\mathrm{MV}}({\mathcal{D}};\pi)$ the accuracy on ${\mathcal{D}}$ using majority voting with $n$ samples. [...] Theorems 1 & 2 state the convergence of the accuracy with increasing number of samples, indicating that the performance gains of using more samples will saturate for any fixed models.
```

> [!notation]
> - $T$ — the largest number of tokens of an answer.
> - $\delta$ — the difference between the probabilities of the two most probable answers of one problem.
> - $\mathcal{A}$ — the finite set of answers of at most $T$ tokens.
> - $\gamma$ — the base of the exponential rate at which the expected accuracy approaches its limit.

## Proof

Appendix A.1 of [[wu2025inference]]. For one problem, let $y^\star$ be the answer of largest total probability and $y'$ the second largest, and let $\delta$ be the difference of their probabilities. The event that majority voting fails is contained in the event that the second answer is drawn at least as often as the first, whose probability is at most $\exp(-k\delta^2/2)$ by Hoeffding's inequality; a union bound over the answers gives a probability at most $|\mathcal{A}|\exp(-k\delta^2/2)$, where $\mathcal{A}$ is the finite set of answers of at most $T$ tokens. Summing over $k$ gives a convergent series, so the Borel–Cantelli lemma gives almost-sure convergence, and the same bound gives the exponential rate of the expectation, with $\gamma$ the smallest base over the problems of the set.

## Remarks

- The paper writes the number of samples as `n` and the base of its bound as `c`; this note writes the number of samples $k$ and the base $\gamma$.
- The limit is a property of the model and the set of problems: it is the accuracy of always answering with the model's most probable answer, and it does not depend on the number of samples beyond the approach to it. This is what the paper calls saturation (Section 3.1, Remarks).
- The theorem covers majority voting and weighted majority voting (Theorem 2), not tree search: the paper leaves the analysis of its tree search to future work (Section 4.3).
- The proof needs the two most probable answers of a problem to differ in probability: its bound is exponential in $k \delta^2 / 2$, with $\delta$ that difference, so a set of problems on which two answers are tied for most probable is outside the argument. The statement of the theorem does not mention ties, and this note does not claim a limit for that case.
