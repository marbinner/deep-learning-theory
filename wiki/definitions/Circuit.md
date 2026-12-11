---
type: definition
kind: object
summary: A circuit is a subgraph of a model's computational graph, whose nodes are components such as attention heads, that is responsible for one behaviour.
source: "[[wang2023interpretability]]"
locator: "Section 2.1, Circuits and Knockouts"
review: draft
---

A **circuit** is a subgraph of a model's computational graph that is responsible for some behaviour. The graph has as its nodes the terms of the forward pass — an embedding, an attention head, an MLP, a token position — and as its edges the interactions between those terms: a residual connection, an attention pattern, a projection. A circuit selects a part of that graph, and the claim that a model computes through circuits is the claim that the selected part is a meaningful algorithm.

A circuit is given a function by **knocking out** everything outside it. A knockout removes a set of nodes from the graph while keeping all other computations, so that the circuit's function is what the modified model computes when every node outside the circuit is off. The paper's knockout replaces a node by its mean activation over a reference distribution rather than by zero, because zero is an arbitrary value, and later components may rely on the average activation as an implicit bias term.

```quote
If we think of a model as a computational graph $M$ where nodes are terms in its forward pass (neurons, attention heads, embeddings, etc.) and edges are the interactions between those terms (residual connections, attention, projections, etc.), a circuit $C$ is a subgraph of $M$ responsible for some behavior (such as completing the IOI task). [...] Just as the entire model $M$ defines a function $M(x)$ from inputs to logits, we also associate each circuit $C$ with a function $C(x)$ via knockouts.
```

## Remarks

The nodes are not fixed by the definition, and the two granularities in use differ: [[wang2023interpretability]] say that their definition, whose nodes are model components, is coarser than one whose nodes are features, directions in the space of activations. The definition here is the coarse one, because the accounts on this page are of transformers whose nodes are attention heads. A circuit is an object of study, not a part of the network fixed in advance: which subgraph is the circuit of a behaviour is what the interventions are for.
