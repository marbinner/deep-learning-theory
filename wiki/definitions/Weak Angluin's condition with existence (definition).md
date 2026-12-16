---
type: definition
kind: property
summary: "For every language in a collection there is a finite subset that no proper sublanguage containing it can omit infinitely many strings of the language."
source: "[[charikar2024exploring]]"
locator: "Section 6.1, condition (7)"
review: draft
---

A language collection $\mathcal{C}$ in the sense of the [[Language generation in the limit (definition)|language generation in the limit]] task satisfies **Weak Angluin's Condition with Existence** if for every language $C\in\mathcal{C}$ there is a finite subset $T\subseteq C$ such that every language $C'\in\mathcal{C}$ that contains $T$ and is a proper subset of $C$ satisfies $\lvert C\setminus C'\rvert<\infty$.

```quote
A collection $\mathcal{C}=\{L_{1},L_{2},\ldots\}$ satisfies
Weak Angluin’s Condition with Existence, if for every

language $L\in\mathcal{C}$, there exists a finite subset $T\subseteq L$, such that every $L^{\prime}\in\mathcal{C}$ that contains $T$ and is

a proper subset of $L$ satisfies $|L\setminus L^{\prime}|<\infty$.
```

> [!notation]
> - $C$ — a language in the collection.
> - $T$ — a finite subset of $C$ witnessing the condition for $C$.

## Remarks

The condition weakens Angluin's Condition with Existence by allowing a proper sublanguage $C'\subset C$ that contains $T$ so long as $C\setminus C'$ is finite; like Angluin's Condition with Existence, it requires only that the witnesses $T$ exist and not that they be computably enumerable (that requirement belongs to Angluin's Condition with Enumeration). The source shows that it characterizes exhaustive generation (Theorem 4). Since generation with breadth implies exhaustive generation (Section 5.3.1), the condition is also necessary for generation with breadth; Proposition 5.3 directly establishes necessity of the stronger Angluin's Condition with Existence.
