---
type: result
summary: Two-layer attention-only transformers implement induction heads by composing attention heads, and the source's construction uses key composition with a previous-token head.
rigor: proved
kind: proposition
provenance: published
source: "[[elhage2021mathematical]]"
locator: "How Induction Heads Work"
assumes: ["[[Attention-only transformer]]"]
uses: ["[[Attention-head composition]]", "[[Previous token head]]", "[[Query-key circuit]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: "[[Transformer circuits framework]]"
architectures: ["[[Transformers]]"]
review: draft
---

Two-layer attention-only transformers can implement algorithms that no one-layer model can, by composing attention heads. A head of the second layer reads, through one of its projections, information that a head of the first layer wrote, so its attention or its value depends on what the earlier head moved. The composition that the source identifies is the induction head, in the sense of [[Induction head]]: a head that attends to the position after an earlier occurrence of the present token and copies the token that followed it.

```quote
Two layer attention-only transformers can implement much more complex algorithms using compositions of attention heads. These compositional algorithms can also be detected directly from the weights. Notably, two layer models use attention head composition to create “induction heads”, a very general in-context learning algorithm.
```

## Proof

In the source, by the path expansion of the logits and of the second layer's query-key circuit. The source's construction is explicit: a first-layer head attends to the previous token, and the key of a second-layer head is built from the subspace that head writes, so the key at a source position comes from the token before it. A query that matches the shifted key raises the attention score exactly when the token before the source position equals the present token, so the head attends to the position that followed an earlier occurrence and copies what followed it (How Induction Heads Work; Path Expansion of Attention Scores QK Circuit). The source calls this the minimal construction and notes that other two-layer models develop a head that attends a bit further than the previous token, presumably giving an ``A^{h_{-1}} \otimes A^{h_{-2}} \otimes W`` term, so that some heads can match further back.

## Remarks

- The statement is a construction of weights and a reading of one trained model; it is not a claim that every two-layer model learns an induction head. The source checks the account against the weights of one two-layer model, which is the subject of [[Induction heads have copying OV and matching QK circuits in a two-layer model]].
- The source argues that key composition with a previous-token head is the minimal construction rather than proving that no simpler one exists. What the derivation shows is that it suffices.
- The source writes the construction with the terms ``\text{Id} \otimes A^{h_{-1}} \otimes W`` and ``A^{h_{-1}} \otimes A^{h_{-2}} \otimes W`` in the query-key circuit, where `W` is the matching matrix; this note avoids the symbol because $W$ is the weight matrix of a layer in the wiki's notation.
