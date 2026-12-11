---
type: result
summary: On pretraining prompts, a graph built from a 10-million-feature cross-layer transcoder has a replacement score of 0.61 against 0.37 for per-layer transcoders, and a completeness score of 0.80 against 0.78.
rigor: empirical
provenance: published
source: "[[Ameisen et al. 2025]]"
locator: "Attribution Graph Evaluation, Evaluating and Comparing Graph Completeness"
assumes: ["[[Cross-layer transcoder]]", "[[Cross-layer transcoders are trained with a tanh sparsity penalty]]", "[[Cross-layer transcoder parameters are initialized uniformly]]", "[[Next-token prediction on text]]", "[[Pretraining-style prompts from the Pile minus books]]"]
architectures: ["[[Transformers]]"]
unreported: [algorithm]
about: ["[[Attribution graphs]]"]
review: draft
---

On the unpruned attribution graphs of a set of pretraining prompts, a graph built from a 10-million-feature [[Cross-layer transcoder]] has a replacement score of 0.61, against 0.37 for a graph built from [[Transcoder|per-layer transcoders]] of the same total number of features, and a completeness score of 0.80 against 0.78. The replacement score is the fraction of end-to-end paths from the embedding nodes to the logit nodes, weighted by their strength, that pass through feature nodes rather than error nodes; the completeness score is the fraction of input edges, weighted by the target node's [[Influence of a node in an attribution graph|influence]] on the logits, that come from feature or embedding nodes rather than error nodes. The source reports the cross-layer transcoder as the larger of the two improvements, with returns that diminish as the number of features grows.

```quote
Below, we report average unpruned graph replacement and completeness scores for dictionaries of various sizes and types on our pretraining prompt dataset. We find the biggest methodological improvement comes when moving from per-layer to cross-layer transcoders, with large but diminishing returns from scaling the number of features.
```

## Method

The graphs are built from the 10-million-feature cross-layer transcoder of the 18-layer model and from a set of per-layer transcoders with the same total number of features across the layers. The scores are averaged over the pretraining prompt dataset, before pruning, so that the error nodes carry the reconstruction error of the dictionaries. The two numbers for each score are entries of the source's table; the source does not give them in the text. The source does not report the optimizer that trained the dictionaries.

## Remarks

- The two scores measure different things. The completeness score gives partial credit for the input edges that are accounted for, and the replacement score counts only paths that run all the way from an embedding to a logit through features.
- The completeness scores are close, 0.80 against 0.78, while the replacement scores differ by a factor of more than 1.6, so the improvement is in the fraction of complete paths rather than in the fraction of accounted-for inputs.
- The source says the graphs are those of its 18-layer model and that the per-layer baseline is one transcoder trained on each layer.
