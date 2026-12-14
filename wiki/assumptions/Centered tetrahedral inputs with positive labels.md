---
type: assumption
axis: [data, target]
summary: Four equally weighted inputs span three dimensions and sum to zero. The four labels are strictly positive.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

The training data consist of four equally weighted vectors $x_i\in\mathbb R^3$ with strictly positive labels $y_i$. The vectors span $\mathbb R^3$ and

$$x_1+x_2+x_3+x_4=0.$$

The vectors need not have equal lengths or pairwise angles. The labels can differ. In particular an invertible linear map of the [[Tetrahedral inputs with unit labels|regular tetrahedral inputs]] preserves the input condition.

For any input weight vector $w$, the projections $w^\top x_i$ sum to zero. Conversely every zero-sum list of four numbers is the projection list of exactly one $w$, since the linear map is injective and both spaces have dimension three.
