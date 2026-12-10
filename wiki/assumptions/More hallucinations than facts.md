---
type: assumption
summary: The facts are exponentially fewer than the hallucinations, so no more than a fraction of the plausible factoids are true.
axis: target
source: "[[kalai2024calibrated]]"
locator: "Assumption 1"
review: draft
---

There is a number $s$ such that, with probability one over the world distribution, the number of [[Hallucination|facts]] is at most $\mathrm{e}^{-s}$ times the number of hallucinations:

$$|F| \le \mathrm{e}^{-s} |G| .$$

The exponent is written this way to say that the facts are exponentially fewer than the plausible falsehoods, as with citations, of which vastly more are plausible than exist.

```quote
Assumption 1 ($s$-Sparse facts) . There are many fewer facts than hallucinations. Specifically, there exists $s\in{\mathbb{R}}$ such that, with probability 1 over $D_{L}\sim D_{\mathrm{world}}$: $$|F|\leq e^{-s}|H|.$$
```

> [!notation]
> - $s$ — the sparsity exponent of the facts: the number of facts is at most $\mathrm{e}^{-s}$ times the number of hallucinations.

## Remarks

- The condition is about the size of the set of facts, not about how often they occur. A world can have few facts that are described often, or many that are described rarely; the sparsity says nothing about either.
- The source states that with semi-regular facts alone the bound carries a constant factor and is meaningful when the sparsity $s$ is larger than the logarithm of the number of training documents (Corollary 2 and Section 5).
