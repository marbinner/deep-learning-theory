---
type: definition
kind: quantity
summary: The largest loss of a model over all directed graphs with N vertices and all depth-first searches on them, where a step counts as correct if it is any allowed move.
source: "[[ma2026transformers]]"
locator: "Section 4, Eq. (14)"
uses: ["[[Depth-first search on a directed graph as a token sequence]]"]
review: draft
---

A model gives a probability to each vertex as the next move of a [[Depth-first search on a directed graph as a token sequence|depth-first search]]. The loss of one step is minus the logarithm of the total probability of all correct moves: all unvisited children of the current vertex if there are any, and otherwise its stack parent. The loss of a search is the sum over its steps. The **worst-case loss** $\mathcal L_{\mathrm{worst}}$ is the supremum of this sum over all directed graphs on $N$ vertices and all searches that follow the rule.

```quote
The generalization loss is the supremum over all directed graphs on $N$ vertices and all valid nonterminated DFS traces, $\displaystyle{\mathcal{L}}_{\text{gen}}=\sup_{{\mathcal{E}},\tau}\ -\sum_{t=1}^{\text{len}(\tau)}\log\Bigl(\sum_{v\in C_{t}(\tau)}p_{\theta}(v;\tau_{\text{Prompt}},\tau[:t-1])\Bigr).$
```

> [!notation]
> - $\mathcal L_{\mathrm{worst}}$ — the worst-case loss of the model.
> - $N$ — the number of vertices of the graph.

## Remarks

- If the worst-case loss is below $\log 2$, the correct moves have more than half of the probability together, at every step of every search on $N$ vertices.
- It can go to zero, unlike the training loss on [[Relabellings of one depth-first search on a star graph]], since it does not ask for one particular child.
