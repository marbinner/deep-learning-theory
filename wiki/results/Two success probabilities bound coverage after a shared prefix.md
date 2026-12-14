---
type: result
summary: "Knowing how often one continuation succeeds and how often two both succeed gives sharp bounds for any number of continuations. With a fixed number of restarts, spreading the continuations evenly maximizes coverage."
rigor: proved
kind: proposition
assumes: ["[[Independent continuations of a shared random prefix]]", "[[Pass-fail problems]]"]
architectures: ["[[Transformers]]"]
independent-of: [data, initialization, objective, regime]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Test-time compute scaling]]", "[[Dependence between sampled solutions]]"]
review: draft
---

A transformer samples a partial solution to one [[Pass-fail problems|pass-fail problem]], then draws $k$ [[Independent continuations of a shared random prefix|independent continuations given that prefix]]. What can a pilot run with just two continuations per prefix tell us about a larger budget?

Let $\mu=\mathbb{E}U$ be the chance that the first succeeds and $\nu=\mathbb{E}U^2$ the chance that **both** succeed. Suppose $0<\mu<1$, so $\mu^2\leq\nu\leq\mu$. Write $C_k$ for the probability that at least one succeeds. Then $C_1=\mu$ and for every integer $k\geq2$,

$$\frac{\mu^2}{\nu}\left[1-\left(1-\frac{\nu}{\mu}\right)^k\right]
\leq C_k\leq
1-(1-\mu)\left(\frac{1-2\mu+\nu}{1-\mu}\right)^{k-1}.$$

Each bound is attained by one law of $U$ for **all** budgets at once. For example, when $\mu=1/2$ and $\nu=3/8$, both laws give $C_2=5/8$. With arbitrarily many continuations, one approaches $2/3$ coverage and the other approaches one.

For a fixed number of independent prefixes and a fixed total budget, splitting the continuations as evenly as possible among the prefixes maximizes coverage. This allocation works for every law of $U$.

> [!notation]
> - $\mu$ — success probability of a single continuation.
> - $\nu$ — probability of two successes from the same prefix.
> - $C_k$ — probability of at least one success among $k$ continuations.

```figure
id: shared-prefix-coverage
title: Where two continuations stop telling the whole story
about: The chance of success on one continuation is held at one half, while the proposition states the bounds for every chance in (0, 1). Change the probability that two continuations both succeed. The two attainable coverage curves always agree at two draws and separate as the budget grows, except at the end pair = 1/2, where both bounds give the same value C_k = 1/2 at every budget, attained by the law that puts probability one half at each of U = 0 and U = 1. Read them at integer budgets.
x: continuations per prefix | 2 .. 24
y: chance of at least one success | 0.45 .. 1.02
control: pair | both succeed | 0.25, 0.3, 0.375, 0.45, 0.5 | 0.375
series: upper bound | 1-0.5*(2*pair)^(x-1)
series: lower bound | 0.25/pair*(1-(1-2*pair)^x)
```

## Proof

Condition on the prefix to get $C_k=1-\mathbb{E}(1-U)^k$. For the lower bound, factor $1-(1-U)^k=U g(U)$, where $g(u)=\sum_{j=0}^{k-1}(1-u)^j$ is convex on $[0,1]$. Conditioning on the first continuation succeeding weights the prefix law by $U/\mu$. Under this law $U$ has mean $\nu/\mu$. Jensen's inequality gives

$$C_k=\mu\,\mathbb{E}[g(U)\mid\text{first succeeds}]\geq\mu g(\nu/\mu).$$

Put probability $\mu^2/\nu$ at $U=\nu/\mu$ and the remainder at zero. This matches both moments and gives equality because success identifies the positive value.

For the upper bound put $V=1-U$. Given that the first continuation fails, the mean of $V$ is $h=\mathbb{E}V^2/\mathbb{E}V=(1-2\mu+\nu)/(1-\mu)$. Jensen's inequality now gives

$$1-C_k=(1-\mu)\mathbb{E}[V^{k-1}\mid\text{first fails}]\geq (1-\mu)h^{k-1}.$$

Put probability $(1-\mu)/h$ at $V=h$ and the rest at zero. Since $1-\mu\leq h\leq1$, this is a probability law. Its first two moments are $1-\mu$ and $1-2\mu+\nu$, giving the required moments of $U$ and equality.

Finally let $a_j=\mathbb{E}V^j$, with $a_0=1$. The chance of failure on every prefix is the product of the corresponding $a_j$ values. By Cauchy–Schwarz, $a_j^2\leq a_{j-1}a_{j+1}$ for $j\geq1$, so the ratios $a_{j+1}/a_j$ are nondecreasing. If $i+1<j$, then $a_{i+1}a_{j-1}\leq a_i a_j$. Moving one continuation from the larger group to the smaller cannot increase failure. Repeating until all counts differ by at most one proves the allocation claim.

> [!notation]
> - $g$ — geometric sum of the powers of the failure probability.
> - $u$ — a possible value of the conditional success probability.
> - $V$ — conditional failure probability.
> - $h$ — mean conditional failure probability after one failure.
> - $a_j$ — chance that all $j$ continuations fail.

## Remarks

The two inputs are population probabilities. Estimating them from finitely many prefixes adds uncertainty. The [[Coverage of repeated sampling|independent sampling baseline]] instead redraws the whole solution each time. Choosing how many prefixes to buy when prefixes and continuations have different costs is a separate question.
