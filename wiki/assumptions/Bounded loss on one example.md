---
type: assumption
summary: The loss of one example takes values in a bounded interval, the condition the elementary PAC-Bayes bound is stated under.
axis: objective
source: "[[alquier2024introduction]]"
locator: "Section 2.1.1"
review: draft
---

The loss $\ell$ on one example takes values in a bounded interval, $0 \le \ell \le C$ for a constant $C$. The elementary PAC-Bayes bound is stated for such a loss; the 0--1 loss of classification, with $C = 1$, is one example of it.

```quote
From now, and until the end of these notes, let us fix a probability measure $\pi\in\mathcal{P}(\Theta)$. The measure $\pi$ will be called the prior, because of a connection with Bayesian statistics that will be discussed in Section 6. We recall that the loss function is bounded and takes values in $[0,C]$.
```

> [!notation]
> - $C$ — the upper bound on the loss of one example: the loss takes values in $[0, C]$.

## Remarks

- The source states the elementary PAC-Bayes bound under this condition together with independent, identically distributed observations; the tutorial sets out in Section 5 the extensions to unbounded losses and to dependent data, which are beyond its introduction.
- The source's proof uses the bounded loss with Hoeffding's inequality, so that the average loss over $n$ independent examples concentrates around its mean; the concentration is a consequence the proof relies on, not part of the condition, which is the boundedness.
- This is a condition on the loss, on the `objective` part of the setup; it is distinct from the condition on the data, that the examples are drawn independently from the data distribution.
- The 0--1 loss of binary classification takes the value $0$ or $1$, so $C = 1$; a convex surrogate such as the logistic loss is not bounded by $1$, and a bound stated for a $[0,C]$ loss has to say which $C$ it uses.
