---
type: result
summary: "In the two-layer transformer of the source, fewer trigger tokens, triggers that are rare in the training text, or triggers drawn at random may each slow the learning of the in-context mechanism."
rigor: empirical
provenance: published
source: "[[bietti2023birth]]"
locator: "Section 5, Figure 4 (left)"
assumes: ["[[Bigram data with sequence-specific triggers]]", "[[Simplified two-layer transformer with frozen embeddings]]", "[[Cross-entropy of the next token]]", "[[Stochastic gradient descent with momentum]]"]
about: ["[[Induction heads]]"]
models: ["[[Markov chain sequence data]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On the [[bigram data with sequence-specific triggers]] of the source, the source observes that three changes to the training distribution may each slow the learning of the in-context mechanism: a smaller number of trigger tokens, triggers fixed to tokens that are rare in the training text, and triggers drawn at random from the vocabulary instead of fixed. It attributes the first two to the slow learning of the output matrix of the second layer and the third to the slow learning of the key-query matrices, reasoning that the first two reduce the number of output tokens in the data while the last increases the number of trigger tokens that have to be stored in the key matrix of the second layer, and so the data needed to learn the full associative memory.

```quote
We can see in Figure 4(left) that changes to the data distribution can have a significant effect on the speed of learning the in-context mechanism. We observe that the following may slow down in-context learning: (i) a smaller number of triggers $K$, (ii) using only rare fixed triggers, and (iii) using random triggers instead of fixed triggers. By inspecting the individual memory probes (see Figure 5 in Appendix E), we hypothesize that (i) and (ii) are due to slow learning of $W_{O}^{2}$, while (iii) is more related to slow learning of key-query matrices. [...] This is reasonable since (i-ii) reduce the number of overall output tokens in the data, while (iii) increases the number of possible trigger tokens that should be stored in $W_{K}^{2}$, thus increasing the data requirements in order to learn the full associative memory.
```

## Method

Empirical. The source trains the [[simplified two-layer transformer with frozen embeddings]] on [[bigram data with sequence-specific triggers]], with the unigram and bigram character distributions of the tiny Shakespeare dataset (vocabulary size $65$); for Figure 4 (left) all layers are trained jointly on the full task, and the reported in-context numbers count predictions of output tokens on triggers starting at the second occurrence, the first being non-deterministic (Section 5). The comparison is across the variants of Figure 4 (left): a single fixed trigger that is the most frequent token, five fixed rare triggers that are the 6th to 10th most probable tokens, and random triggers drawn from $\pi_q = \pi_u$ (Appendix E). The speed of learning is read from the loss on global and on in-context tokens over training.

## Remarks

- The result is an observation on the simplified two-layer model, not a theorem: the source's theory (its Section 6) shows that a few gradient steps can learn the mechanism, and it does not relate the trigger frequency or the spacing between occurrences to a step at which the head forms.
- The source does not vary the spacing between repeated occurrences of a trigger; the number of triggers and the token frequency are what it varies.
- The attribution of each slowdown to the output matrix or to the key-query matrices is a hypothesis the source forms from its memory probes, not a measured causal claim.