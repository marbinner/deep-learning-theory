---
type: result
summary: In trained layers of eight averaged attention heads on a token extraction task with four hidden directions, about as many heads can be removed without much loss as there are heads beyond the number of directions.
rigor: empirical
provenance: published
source: "[[sagitova2026specialization]]"
locator: "Appendix E.4, Figure 16"
assumes: ["[[Token extraction with hidden sequence-dependent directions]]", "[[Attention heads averaged with equal weight]]", "[[Squared loss]]", "[[Token dimension tends to infinity at a fixed number of tokens and heads]]", "[[Gradient flow (definition)]]"]
unreported: [initialization]
uses: ["[[SGD on averaged attention heads follows a closed gradient flow of their overlaps]]"]
models: ["[[Teacher-student setup]]"]
architectures: ["[[Transformers]]"]
about: ["[[Specialization of attention heads]]"]
review: draft
---

Train $J$ [[Attention heads averaged with equal weight|averaged attention heads]] on the [[Token extraction with hidden sequence-dependent directions|token extraction task]] with $F<J$ hidden directions of equal strength. Then remove heads one by one, in a greedy order, and rescale the output so that the attention keeps its total weight. Close to $J-F$ heads can be removed before the loss rises much, so about one head for each hidden direction is needed. If more are removed, heads with the softmax-1 or the Bayes-softmax lose more performance than plain softmax heads.

```quote
we observe that a substantial number of heads can be removed without seriously affecting performance. [...] we can keep one head per each hidden feature approximately. If one prunes more heads [...] and removes the heads that are actually necessary for the inference, the softmax-1 and the B-softmax behave differently from the standard softmax. Their performances degrade more severely than softmax
```

> [!notation]
> - $J$ — the number of heads.
> - $F$ — the number of hidden directions.

## Method

Appendix E.4. Training is followed by numerical integration of the [[SGD on averaged attention heads follows a closed gradient flow of their overlaps|limiting equations]]. The figure has two panels, both for eight heads, five tokens, four directions of signal strength 10 and five runs with different starts. In one, each sequence carries one of the directions, chosen at random. In the other, the weights of the directions are isotropic Gaussian. The start is given only as small random noise added to the overlaps (Appendix D).

## Remarks

- The source reads the larger loss of the softmax-1 and the Bayes-softmax as a sign that their heads are more specialized.
- The count is approximate and read from a figure. It is clearest when each sequence carries one direction: there the loss of the Bayes-softmax stays flat up to four removed heads. For the Gaussian signal the loss rises slowly from the first removed head.
- Both panels are for equal strengths, where all directions are learned at the same time.
