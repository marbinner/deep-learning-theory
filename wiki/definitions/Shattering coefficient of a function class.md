---
type: definition
kind: quantity
summary: The largest number of labelings of n inputs that a class of binary functions realizes.
source: "[[vonluxburg2008statistical]]"
locator: "Section 5.3"
review: draft
---

Let $\mathcal{F}$ be a class of binary functions on an input space $\mathcal{X}$, and let $n$ be a positive integer. The **shattering coefficient** of $\mathcal{F}$ at $n$, written $\Pi_{\mathcal{F}}(n)$, is the largest number of distinct labelings of $n$ inputs that functions in $\mathcal{F}$ realize, the maximum taken over every choice of the $n$ inputs.

```quote
Let us, moreover, denote the maximum number of functions that can be distinguished in this way as $\mathcal{N}(\mathcal{F},n)$, where the maximum runs
over all possible choices of samples, that is [...] The quantity $\mathcal{N}(\mathcal{F},n)$ is referred to as the shattering
coefficient of the function class $\mathcal{F}$ with respect to sample size
$n$.
```

> [!notation]
> - $\Pi_{\mathcal{F}}(n)$ — the shattering coefficient of the function class $\mathcal{F}$ at $n$ inputs: the largest number of labelings of $n$ inputs that its functions realize.

## Remarks

- The source writes the shattering coefficient as `\mathcal{N}(\mathcal{F},n)`; this wiki writes it $\Pi_{\mathcal{F}}(n)$, because $\mathcal{N}$ is the normal distribution here.
- The coefficient is at most $2^n$, since a set of $n$ binary inputs has $2^n$ labelings. A class of infinite VC dimension has $\Pi_{\mathcal{F}}(n) = 2^n$ for every $n$.
- Like the [[VC dimension (definition)|VC dimension]], the coefficient depends on the function class and not on a distribution, so a bound written with it holds for every distribution of the inputs and the labels.
