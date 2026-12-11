---
type: result
summary: The logits of an attention-only transformer are the direct path plus one path per head, and at two layers one path per value composition of two heads.
rigor: proved
kind: proposition
provenance: published
source: "[[elhage2021mathematical]]"
locator: "The Path Expansion Trick; Path Expansion of Logits"
assumes: ["[[Attention-only transformer]]"]
uses: ["[[Residual stream]]", "[[Query-key circuit]]", "[[Output-value circuit]]", "[[Virtual attention head]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: "[[Transformer circuits framework]]"
architectures: ["[[Transformers]]"]
review: draft
---

Let a one-layer attention-only transformer have token embedding matrix $\mathcal{E}$, unembedding matrix $\mathcal{U}$, and heads $h$ with attention patterns $P^h$ and output-value matrices $N^h$. For every token sequence, the logits at each position are

$$\mathcal{U}\mathcal{E} + \sum_{h} P^h \otimes (\mathcal{U} N^h \mathcal{E}),$$

where $\otimes$ applies the matrix on the right to each token vector and the attention pattern on the left across positions. The first term is the direct path: it moves no information between positions and can only carry bigram statistics. The term of head $h$ is the path that enters through the embedding, passes through that head and leaves through the unembedding.

```quote
Our key trick is to simply expand the product. This transforms the product (where every term corresponds to a layer), into a sum where every term corresponds to an end-to-end path. [...] The direct path term, \text{Id} \otimes W_U W_E, also occurred when we looked at the zero-layer transformer. Because it doesn’t move information between positions (that's what \text{Id} \otimes … denotes!), the only thing it can contribute to is the bigram statistics, and it will fill in missing gaps that other terms don’t handle there. [...] The more interesting terms are the attention head terms.
```

## Proof

In the source, by expanding the product of the embedding, the attention layer and the unembedding into a sum over paths (The Path Expansion Trick), and likewise for the logits of the two-layer model (Path Expansion of Logits). Each term of the expansion corresponds to one path through the residual stream: the direct path passes through no head, a single-head term passes through one, and a value-composition term passes through two. The attention pattern of a head multiplies across positions and its output-value matrix acts on each token vector, which is what the tensor product writes.

## Remarks

- The statement is an identity for any weights of a one-layer attention-only transformer, not a claim about what training finds. Its terms are the objects the rest of the framework analyses.
- The source extends the same expansion to two layers: the direct path and the single-head terms are unchanged, and there is one further term for each composition of two heads by value, a virtual attention head, with attention pattern $P^{h_2}P^{h_1}$ and output-value matrix $N^{h_2}N^{h_1}$ (Path Expansion of Logits).
- The source writes the direct path as `\text{Id} \otimes W_UW_E` and the head term as `A^h \otimes (W_UW_{OV}^hW_E)`; this note writes the embedding, unembedding and head matrices $\mathcal{E}$, $\mathcal{U}$ and $N^h$.
- The source proves the expansion for one and two layers and notes that the same expansion continues at greater depth, with terms for the composition of three or more heads, but does not analyse those terms.