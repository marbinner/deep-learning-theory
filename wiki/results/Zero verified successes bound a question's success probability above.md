---
type: result
summary: "After zero verified successes in a fixed number of independent samples, an exact one-sided binomial upper confidence bound on a question's success probability is one minus alpha to the power one over the number of samples."
rigor: proved
kind: proposition
provenance: published
source: "[[wu2025invisible]]"
locator: "Appendix F.2"
assumes: ["[[Pass-fail problems]]", "[[Repeated sampling from a language model]]"]
independent-of: [data, architecture, initialization, objective, regime]
about: ["[[Discovery versus reweighting of solutions]]"]
review: draft
---

For a fixed question, verifier and decoding policy, let $s$ be the probability that one sampled response passes verification, and draw $N$ independent responses by [[repeated sampling from a language model]]. The probability of at least one verified success is $1-(1-s)^N$. After zero verified successes, an exact one-sided $(1-\alpha)$ binomial upper confidence bound on $s$ is

$$u_N=1-\alpha^{1/N}\leq\frac{-\log\alpha}{N},$$

where $u_N$ solves $(1-u_N)^N=\alpha$.

```quote
For a fixed question, verifier, and decoding policy, let $s$ be the probability that one sampled response passes verification. With $n$ independent samples, the probability of at least one verified success is $1-(1-s)^{n}$. After zero successes, an exact one-sided $(1-\alpha)$ binomial upper confidence bound is $$u_{n}=1-\alpha^{1/n}\leq\frac{-\log\alpha}{n}.$$ The exact bound solves $(1-u_{n})^{n}=\alpha$; the inequality follows from $1-e^{-a}\leq a$ for $a\geq 0$.
```

> [!notation]
> - $s$ — the probability that one sampled response passes verification.
> - $N$ — the number of independent samples drawn for the question.
> - $\alpha$ — the failure probability of the one-sided confidence bound.
> - $u_N$ — the upper confidence bound on $s$ after zero verified successes in $N$ samples.

## Proof

In the source, Appendix F.2 solves the equation for the exact bound and derives the listed inequality from the standard exponential inequality.

## Remarks

- The source writes the number of samples as `n`; this note writes $N$ because $n$ is the wiki's training sample size.
- The bound is on a fixed question and decoding policy; it says an unobserved success probability is at most $u_N$ at confidence level $1-\alpha$, not that it is zero (Section F.2).
- The source illustrates the bound with 8,192 samples, where the 95% upper bound is about $3.656\times 10^{-4}$ (Section F.2).
