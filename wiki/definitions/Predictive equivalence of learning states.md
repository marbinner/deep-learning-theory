---
type: definition
kind: property
summary: "Two learning states are predictively equivalent for a specified collection of future training protocols if every protocol gives the same response from either state."
source: "[[wang2026fiber]]"
locator: "Section 2.2, Definition 2.3, Equations (2.5)–(2.6) and the proof of Theorem 2.5"
review: draft
---

Two complete learning states in the same setting have **predictive equivalence** when every allowed sequence of future training actions gives the same specified response from both. For a finite horizon, compare only the sequences within that horizon.

```quote
$\displaystyle x\sim_{c}^{\infty}y$ $\displaystyle\iff\Sigma_{c,q}(x)=\Sigma_{c,q}(y)\quad\forall q\in\mathcal{P}(c),$ (2.5)
[...]
Equality of $z_{c}(x)$ and $z_{c}(y)$ implies equality of every response that factors through $z_{c}$, so $x\sim_{c}^{\infty}y$.
```

## Remarks

For example, the actions could be updates on selected minibatches and the response could be the prediction on a fixed input after the last update. The complete state includes any optimizer memory used by the updates. If the chosen response is a probability distribution, equality refers to the distributions. The answer depends on the allowed tests and on what each test records ([[wang2026fiber]], Sections 2.1–2.2).
