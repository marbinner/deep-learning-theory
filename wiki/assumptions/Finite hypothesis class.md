---
type: assumption
summary: The hypothesis class contains finitely many predictors, so its capacity is measured by the logarithm of its size.
axis: architecture
source: "[[vanerven2015fast]]"
locator: "Section 2.1"
review: draft
---

The [[Hypothesis class|hypothesis class]] $\mathcal{F}$ is finite, with $N = |\mathcal{F}|$ predictors.

```quote
In the simplest case, with $\mathcal{F}$ finite, complexity is invariably bounded
independently of $n$ (usually as $\log|\mathcal{F}|$), and whenever for a
decision problem $(\ell,\mathcal{P},\mathcal{F},\mathcal{F}_{\textnormal{d}})$ with finite $\mathcal{F}$ there exists a learning algorithm achieving the rate $O(1/n)$,
we say that the problem allows for fast rates.
```

> [!notation]
> - $N$ — the number of predictors in the finite class: $N = |\mathcal{F}|$.

## Remarks

- The source treats the finite class as the simplest case, in which the complexity term $\log|\mathcal{F}|$ is bounded independently of the sample size. Its fast-rate bound for empirical risk minimization on a finite class has this logarithm in place of a capacity term (Theorem 7.56).
- This is a condition on the `architecture` part of the setup in the wiki's sense: it restricts the function class. A finite class is one with finite VC dimension and logarithmic metric entropy, the class of classes to which the survey's statements apply.
- The source also extends its fast-rate result to VC-type classes with a covering-number bound (Theorem 7.57); this note is only the finite-class condition.
