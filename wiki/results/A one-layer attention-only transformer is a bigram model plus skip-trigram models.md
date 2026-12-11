---
type: result
summary: A one-layer attention-only transformer is a bigram model plus one skip-trigram table per head, each read from that head's query-key and output-value circuits.
rigor: proved
kind: proposition
provenance: published
source: "[[elhage2021mathematical]]"
locator: "One-Layer Attention-Only Transformers; Interpretation as Skip-Trigrams"
assumes: ["[[Attention-only transformer]]"]
uses: ["[[Skip-trigram]]", "[[Query-key circuit]]", "[[Output-value circuit]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: "[[Transformer circuits framework]]"
architectures: ["[[Transformers]]"]
review: draft
---

Let the model have one attention layer. Its logits at a position are the direct path term, which can only carry bigram statistics, plus one term for each head. The term of head $h$ adjusts the logit of the token that follows the present position from the token that $h$ attends to. The query-key circuit of $h$ decides which source token the present token attends to, and the output-value circuit decides how attending to it changes each output logit. The term is therefore a table of [[Skip-trigram|skip-trigrams]] of the form `[source]... [destination][out]`, one entry for each triple of source, destination and output tokens. The model is an ensemble of a bigram model and one skip-trigram model per head.

```quote
We claim that one-layer attention-only transformers can be understood as an ensemble of a bigram model and several "skip-trigram" models (affecting the probabilities of sequences "A… BC"). [...] The goal of this section is to rigorously show this correspondence, and demonstrate how to convert the raw weights of a transformer into interpretable tables of skip-trigram probability adjustments. [...] The direct path term, \text{Id} \otimes W_U W_E, also occurred when we looked at the zero-layer transformer. Because it doesn’t move information between positions (that's what \text{Id} \otimes … denotes!), the only thing it can contribute to is the bigram statistics [...]
```

## Proof

In the source, by the path expansion of the one-layer logits (The Path Expansion Trick) and the split of each head term into its query-key and output-value circuits (Splitting Attention Head terms into Query-Key and Output-Value Circuits). The direct term is the embedding followed by the unembedding; the head term is the attention pattern of the head applied to its output-value circuit. The query-key circuit gives the attention pattern and the output-value circuit gives the change in logits, which is the skip-trigram table. Reading the tables off the weights requires no forward pass.

## Remarks

- The correspondence is between weights and tables, not a claim that the tables are small. The source notes that a single expanded output-value matrix has about 2.5 billion entries for a vocabulary of 50,000 tokens, and that a head's entries are not independent: a head that raises two skip-trigrams must also raise the crossed ones, which the source calls a skip-trigram bug.
- The source writes the direct path as `\text{Id} \otimes W_UW_E` and a head term as `A^h \otimes (W_UW_{OV}^hW_E)`; the embedding, unembedding and head matrices are $\mathcal{E}$, $\mathcal{U}$ and $N^h$ in this note.
- The statement is about the logits of a one-layer model, not about models with MLP layers or more attention layers.