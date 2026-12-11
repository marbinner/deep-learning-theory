---
type: result
summary: In an attribution graph, a cross-layer transcoder collapses a chain of features that activate each other across layers into a single feature, so that the path from the embeddings to the output is shorter than with per-layer transcoders.
rigor: empirical
provenance: published
source: "[[Ameisen et al. 2025]]"
locator: "Attribution Graph Evaluation"
assumes: ["[[Cross-layer transcoder]]", "[[Cross-layer transcoders are trained with a tanh sparsity penalty]]", "[[Cross-layer transcoder parameters are initialized uniformly]]", "[[Next-token prediction on text]]", "[[Pretraining-style prompts from the Pile minus books]]"]
architectures: ["[[Transformers]]"]
unreported: [algorithm]
about: ["[[Transcoders and crosscoders]]"]
review: draft
---

In an attribution graph built from a 10-million-feature [[Cross-layer transcoder]], a chain of features that activate each other in sequence across layers is collapsed into one feature, and the path from the token embeddings to the output logits is shorter than in a graph built from per-layer transcoders. On the prompt `Zagreb:Croatia::Copenhagen:`, the per-layer transcoders' graph shows a path of length 7 made entirely of Copenhagen features, while the cross-layer transcoder's graph shows them as features of layer 1.

```quote
One of the most important advantages of cross-layer transcoders is the extent to which they reduce the path lengths in the graph. [...] We find that one important way in which cross-layer transcoders collapse paths is the case of amplification, where many similar features activate each other in sequence. For example, on the prompt Zagreb:Croatia::Copenhagen: the per-layer transcoder shows a path of length 7 composed entirely of Copenhagen features while the cross-layer transcoder collapses them all down to layer 1 features.
```

## Method

An attribution graph is built from the local replacement model of one prompt: its nodes are the active features, the token embeddings, the reconstruction errors and the output logits, and its edges are the linear effects between them, pruned to the nodes and edges that contribute most to the output token (Sections "Attribution Graphs" and "Appendix: Graph Pruning"). The path length is measured from the embedding nodes to the logit nodes, and the average is taken over a set of pretraining prompts without pruning. The source reports an average path length of 2.3 for the 10-million-feature cross-layer transcoder against 3.7 for per-layer transcoders of the same total size, in a table. The two graphs are of the same model and the same prompt; the prompts are short sequences from the Pile, with the books removed, 260 of them, and the transcoders are trained as the condition above says.

## Remarks

- The source gives the other side of the same example: the cross-layer transcoder's graph does not show the set of Copenhagen features that activate a Denmark feature and start a mutually reinforcing chain of Copenhagen and Denmark features; the source says this dynamic is invisible in cross-layer-transcoder graphs and that, to the extent it is also present in the underlying model, it is an example of a cross-layer transcoder being mechanistically unfaithful.
- The source says the same consolidation removes the risk of chain-breaking, in which one missing feature in a chain of amplification stops the trace before it reaches the earlier layers.
- The average path length is a table entry rather than a passage of the text, which is why the quote above is the example and the claim that the paths are shorter, not the number.
