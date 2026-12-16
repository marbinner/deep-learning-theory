---
type: definition
kind: property
summary: "An algorithm identifies a target language in the limit when its guesses eventually become a fixed correct index, for every enumeration of the language."
source: "[[kalavasis2024limits]]"
locator: "Definition 10"
review: draft
---

In the [[Language generation in the limit (definition)|language generation in the limit]] setup, an identification algorithm observes the seen set $\mathcal{S}_t$ at each step $t$ and outputs an index $i_t$ guessing a language $C_{i_t}$ from the collection $\mathcal{C}$. It **identifies the target language $\mathcal{K}$ in the limit** if there is a finite $t^\star$ such that for every $t>t^\star$ the guess satisfies $i_t=i_{t-1}$ and $C_{i_t}=\mathcal{K}$. A collection $\mathcal{C}$ is **identifiable in the limit** if one identifier does this for every $\mathcal{K}\in\mathcal{C}$ and every enumeration of $\mathcal{K}$.

```quote
Fix some language $K$ from collection $\euscr{L}$.
The identification algorithm $\mathpzc{I}$ identifies $K$ in the limit if there is some $t^{*}\in\mathbb{N}$ such that for all steps $t>t^{*}$, the identifier’s guess $i_{t}$ satisfies $i_{t}=i_{t-1}$ and $L_{i_{t}}=K.$
The language collection $\euscr{L}$ is identifiable in the limit if there is an identifier that identifies in the limit any $K\in\euscr{L},$ for any enumeration of $K$.
```

## Remarks

Identification asks for the index of the target language, whereas [[Language generation in the limit (definition)|generation in the limit]] asks only for new valid strings. The classical Gold–Angluin results show that many countable collections are not identifiable in the limit, even though every countable collection can be generated in the limit.
