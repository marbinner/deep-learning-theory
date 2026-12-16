---
type: definition
kind: property
summary: "A language collection is non-trivial for generation if some string belongs to a finite subcollection whose total intersection is finite."
source: "[[kalavasis2024limits]]"
locator: "Definition 18"
review: draft
---

In the [[Statistical language generation (definition)|statistical language generation]] setting, a countable language collection $\mathcal{C}$ is **non-trivial for generation** if there is a string $x\in\mathcal{X}$ and a finite subcollection $\mathcal{C}'\subseteq\mathcal{C}$ such that every language in $\mathcal{C}'$ contains $x$ and the intersection of all languages in $\mathcal{C}'$ is finite.

```quote
A language collection $\euscr{L}$ is non-trivial
for generation if there exists
some $x\in\euscr{X}$ and a finite set of languages
$\euscr{L}^{\prime}\subseteq\euscr{L}$ such that:

- •

each $L\in\euscr{L}^{\prime}$ contains $x$; and

- •

the intersection of all languages in $\euscr{L}^{\prime}$ is finite, i.e., $\left|\cap_{L\in\euscr{L}^{\prime}}L\right|<\infty.$
```

## Remarks

The collection being non-trivial is the condition under which the source proves that the rate $\mathrm{e}^{-n}$ for consistent generation cannot be improved (Theorem 3.2). Trivial collections admit exact generation from very few samples (Lemma 5.9 of the source), so no lower bound applies to them.
