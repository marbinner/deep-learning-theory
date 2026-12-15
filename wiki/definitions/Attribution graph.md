---
type: definition
kind: object
summary: A directed graph of the direct linear effects between the active features, token embeddings, reconstruction errors and output logits of a local replacement model on one prompt.
uses: ["[[Cross-layer transcoder]]", "[[Local replacement model]]"]
source: "[[Ameisen et al. 2025]]"
locator: "Attribution Graphs, Constructing an Attribution Graph for a Prompt"
review: draft
---

An **attribution graph** of a prompt is a directed graph of the computation that a [[Local replacement model]] of that prompt performs, whose nodes are the quantities that take part in it and whose edges are the direct linear effects between them. It has four kinds of node: the output nodes, one for each candidate next token; the intermediate nodes, one for each active feature of the [[Cross-layer transcoder]] at each token position; the input nodes, one for the embedding of each token of the prompt; and the error nodes, one for the part of each MLP output of the underlying model that the transcoder does not reconstruct. An edge from a feature node $s$ to a later node $s'$ has the weight $A_{s \to s'} = a_s V_{s \to s'}$, the activation $a_s$ of the source feature times the virtual weight $V_{s \to s'}$; the virtual weight is the derivative of the preactivation of $s'$ with respect to the activation of $s$ with stop-gradients on every nonlinearity. An edge from an embedding or error node has the same derivative applied to that node's output vector rather than to a feature's decoder output. The edges therefore carry a linear decomposition of each feature's activity. The source constructs the full graph and prunes it to the nodes and edges that carry most of the influence on the output logits; for longer prompts it sometimes constructs the most influential part of the graph adaptively instead.

```quote
To interpret the computations performed by the local replacement model, we compute a causal graph that depicts the sequences of computational steps it performs on a particular prompt. [...] Our graphs contain four types of nodes: [...] The intermediate nodes correspond to active cross-layer transcoder features at each prompt token position. [...] Edges in the graph represent direct, linear attributions in the local replacement model. Edges originate from feature, embedding, and error nodes, and terminate at feature and output nodes. Given a source feature node s and a target feature node t, the edge weight between them is defined to be A_{s\rightarrow t} := a_sw_{s \rightarrow t}, where w_{s \rightarrow t} is the (virtual) weight in the local replacement model viewed as a fully connected neural network and a_s is the activation of the source feature.
```

> [!notation]
> - $s$ — a node of an attribution graph, the source of an edge; the target of the edge is written $s'$.
> - $A_{s \to s'}$ — the weight of the edge from node $s$ to node $s'$ in an attribution graph.
> - $a_s$ — the activation of the source feature of the node $s$.
> - $V_{s \to s'}$ — the virtual weight from node $s$ to node $s'$ in the local replacement model.

```figure
id: attribution-graph-edges
title: Direct linear edges of an attribution graph on one prompt
about: A schematic of the attribution graph defined by Ameisen et al. 2025 in the definition "Attribution graph": the token embedding node and the error node each send a direct linear edge into one active feature node, which sends an edge into an output logit node. The error node has no input edges. The preactivation of the feature is the sum of its two incoming edge weights, as the proposition "The preactivation of a feature in an attribution graph is the sum of its incoming edges" states.
frame: 0 .. 12 | 0 .. 5
dot: (1.8, 1.2) | token embedding | below
dot: (1.8, 4.0) | error node | above
dot: (6.0, 2.6) | active feature | above
dot: (10.0, 2.6) | output logit | above
arrow: (1.8, 1.2) (6.0, 2.6)
arrow: (1.8, 4.0) (6.0, 2.6)
arrow: (6.0, 2.6) (10.0, 2.6)
```

## Remarks

- The graph is of one prompt and one target position: its output nodes are the tokens that the model might emit next, and its edges are computed with the attention patterns and normalization denominators of that prompt held fixed.
- The source constructs output nodes for the tokens that reach 95 per cent of the probability mass, up to ten of them, and it reports that fewer than three logits were needed in the cases it studies.
- The error nodes have no input edges: they are the part of an MLP output that the transcoder leaves unexplained, and they are the graph's record that part of the computation is missing.
- The source says the construction is essentially that of [[dunefsky2024transcoders]], extended to handle cross-layer transcoders.
