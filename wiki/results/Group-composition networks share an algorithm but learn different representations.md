---
type: result
summary: "Small MLPs and transformers trained on composition in seven finite groups share one algorithm, but the irreducible representations they learn differ across seeds."
rigor: empirical
provenance: published
source: "[[chughtai2023toy]]"
locator: "Section 6, Table 3 and Figures 7 and 8"
assumes: ["[[Group composition task]]", "[[Independent random initializations]]", "[[AdamW]]"]
shows: ["[[Weak universality of a mechanism]]"]
excludes: ["[[Strong universality of a mechanism]]"]
uses: []
models: []
architectures: ["[[Multilayer perceptron]]", "[[Transformers]]"]
unreported: [objective, regime]
about: ["[[Universality in interpretability]]", "[[Randomness of learned features at finite width]]"]
review: draft
---

One-hidden-layer ReLU MLPs and one-layer transformers are trained on the [[group composition task]] for seven finite groups — the cyclic groups of orders 113 and 118, the dihedral groups of orders 59 and 61, and the symmetric groups on five and six letters and the alternating group on five letters — four seeds each, with the same architecture and data within a group. Every model implements the same algorithm, group composition via representations (GCR): it maps the two group elements to matrices of a representation, multiplies them, and scores each candidate answer by the character of the product with the inverse of the candidate.

- **The algorithm is shared.** The embeddings and unembeddings of every model are explained by a sparse set of key irreducible representations, with $93\%$ to $100\%$ of the variance explained across the groups; the MLP activations contain the matrix of the product, with $86\%$ to $96\%$ of the variance of the MLP activations explained for the MLPs and $84\%$ to $95\%$ for the transformers; and restricting the model to those terms leaves performance unchanged, while excluding them damages it (Table 3).
- **The representations are not shared.** Which irreducible representations a model learns, how many it learns and the order in which it learns them differ across seeds and across architectures. For $S_5$ trained as an MLP over 50 seeds, the one-dimensional sign representation and the four-dimensional standard representation are the most common, the 6-dimensional representation is never learned, and the four-dimensional standard-sign representation is learned less often than the standard one although it gives better performance at a fixed weight norm (Figures 7 and 8).
- **The number of representations varies.** Transformers consistently learn fewer representations than MLPs, although they have more parameters.

The paper reads its findings as evidence for [[weak universality of a mechanism]] and against [[strong universality of a mechanism]]: the models all implement the GCR algorithm, but the representations they learn, the number of them and the order in which they are learned differ across seeds and architectures.

```quote
We find evidence for weak universality: our models are all characterized by a family of circuits corresponding to our GCR algorithm across all group representations. We however find evidence against strong universality: our models learn different representations, implying that specific features and circuits will differ across models.
```

## Method

The mainline model is a one-hidden-layer ReLU MLP that embeds each group element in dimension 256, concatenates the two embeddings to 512 and has 128 hidden units, trained in full batches with the AdamW optimizer at learning rate $0.001$, $\beta_1=0.9$ and $\beta_2=0.98$, with weight decay $\lambda=1$, for 250,000 epochs on $40\%$ of the multiplication table of the group and tested on the remaining pairs (Appendix C). The transformer is one layer with four attention heads of dimension 32 and 512 MLP units, with the pair written as the tokens "a b =". The evidence for the algorithm is the fraction of variance of the embeddings, unembeddings and MLP activations explained by the key representations, together with the restricted and excluded losses of Table 3: the restricted loss is computed with only the key-representation terms kept, and the excluded loss with those terms removed. The evidence against strong universality is the number of times each representation is learned across 50 seeds for $S_5$ in the MLP architecture, and the logit similarity of each representation over training, averaged over the seeds.

## Remarks

- The paper does not name the loss function of its training runs, and the note records the objective as unreported; the weight decay, the optimizer and the learning rate are given. The sizes of the networks are in its Appendix C and the finding is not about a regime.
- The group-composition task is synthetic and the networks are small; the paper says it does not test whether the conclusions carry to larger models that perform practical tasks ([[chughtai2023toy]], Section 7).
- The paper defines the features of the task as the irreducible representations of the group and the circuits as the weights that manipulate them; that choice is its own, and it says that defining a feature in a satisfying way is surprisingly hard ([[chughtai2023toy]], footnote 4).