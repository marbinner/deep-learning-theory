---
type: result
summary: With the default threshold, pruning an attribution graph reduces its nodes by about a factor of ten while the completeness score falls by about 20 per cent.
rigor: empirical
provenance: published
source: "[[Ameisen et al. 2025]]"
locator: "Attribution Graph Evaluation, Graph Pruning; Appendix: Graph Pruning"
assumes: ["[[Cross-layer transcoder]]", "[[Cross-layer transcoders are trained with a tanh sparsity penalty]]", "[[Cross-layer transcoder parameters are initialized uniformly]]", "[[Next-token prediction on text]]", "[[Pretraining-style prompts from the Pile minus books]]"]
architectures: ["[[Transformers]]"]
unreported: [algorithm]
about: ["[[Attribution graphs]]"]
review: draft
---

With the default pruning threshold, which keeps the nodes that carry about 80 per cent of the [[Influence of a node in an attribution graph|influence]] on the output logits and then the input edges that carry about 98 per cent of the remaining influence, an [[Attribution graph]] loses about a factor of ten of its nodes and about a factor of 500 of its edges, while its completeness score falls by about 20 per cent. The pruned graph is the object that is read: the full graph of a short prompt has too many nodes and edges to interpret.

```quote
We find we can generally reduce the number of nodes by an order of magnitude while reducing completeness by only 20%.
```

## Method

The frontier is measured on the attribution graphs of the pretraining prompts, built from the 10-million-feature cross-layer transcoder of the 18-layer model. The pruning takes two steps. First, the adjacency matrix is made unsigned and each node's input edges are normalized to sum to one; the indirect influence matrix gives each node a score on the logits, and the nodes are sorted by that score and cut where the cumulative score reaches the threshold of 0.8. Second, with the remaining nodes, the same construction assigns each edge a score, and the edges are cut where their cumulative score reaches 0.98. The output nodes are pruned separately, to the tokens that reach 95 per cent of the probability mass and at most ten of them, and the embedding and error nodes are not pruned. The source says the thresholds are arbitrary and were chosen by hand to balance the preservation of important paths against a graph of manageable size, and that the exact factors depend on the length of the prompt.

## Remarks

- The completeness score is the fraction of input edges, weighted by the target node's logit influence, that come from feature or embedding nodes rather than error nodes. A pruned node counts towards the error term in the score, so the 20 per cent is the part of the explanation that the pruning gives up.
- The source also describes an adaptive construction for long prompts, which attributes back from the most influential nodes in turn rather than building the full graph and pruning it, and terminates when a target number of nodes has been explored.
- The factors are the source's default; a higher threshold keeps more of the graph, and the table it gives for one prompt runs from 27 nodes at a threshold of 0.7 to 236 nodes at 0.95, with completeness from 0.58 to 0.87.
