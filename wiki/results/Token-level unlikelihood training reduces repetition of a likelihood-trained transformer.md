---
type: result
summary: On WikiText-103, token-level unlikelihood training reduces the 4-gram repetition of greedy continuations from 0.442 to 0.283 while keeping test perplexity close to the likelihood baseline.
rigor: empirical
provenance: published
source: "[[welleck2020neural]]"
locator: "Section 6.2 and Table 2"
assumes: ["[[WikiText-103]]", "[[Greedy decoding]]", "[[Unlikelihood loss]]"]
unreported: [initialization, regime]
about: ["[[Neural text degeneration]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[WikiText-103]], adding the token-level [[Unlikelihood loss|unlikelihood loss]] to maximum-likelihood training of a 16-layer Transformer reduces repetition: under [[Greedy decoding|greedy decoding]], the 4-gram repetition rate of continuations falls from 0.442 to 0.283, a 36% reduction, the number of unique continuation tokens rises from 10.8k to 13.2k, and test perplexity is 26.91 against 25.64 for the likelihood baseline with similar accuracy (Section 6.2, Table 2). It also lowers the rate of next-token predictions that repeat a token not equal to the ground-truth token from 0.352 to 0.311 and raises the number of unique next-token predictions from 11.8k to 12.7k (Table 2).

```quote
The proposed token-level unlikelihood objective ($\mathcal{L}_{\text{UL-token}}$) reduced next-token wrong repetition (wrep .311 vs. .352) while increasing the number of unique next-tokens (uniq 12.7k vs. 11.8k) compared to the baseline ($\mathcal{L}_{\text{MLE}}$). Perplexity and accuracy were similar.

Importantly, the token-level unlikelihood objective yielded substantial improvements in sequence-level generations. With greedy search, token-level unlikelihood training improved the 4-gram repetition in continuations by 36% (seq-rep-4 .283 vs. .442) while generating roughly 22% more unique tokens than the baseline (uniq-seq 13.2k vs. 10.8k), and a more favorable rate of infrequent tokens (Figure 1).
```

## Method

The model and data are those of [[welleck2020neural]]: a 16-layer Transformer with 8 attention heads, embedding dimension 1,024 and fully connected dimension 4,096, trained at the word level on WikiText-103 on fixed-length sequences of 1,536 tokens for at most 150k updates, selecting the best validation perplexity checkpoint (Section 6). Token-level unlikelihood training adds the penalty of [[Unlikelihood loss]] with the previous context tokens as negative candidates to the maximum-likelihood objective. Evaluation uses greedy continuations of 50-token prefixes of length 100 tokens on the test subset of WikiText-103 (Section 6, Section 6.1, Table 2).

## Remarks

- The source also proposes a sequence-level unlikelihood objective, defined in its Section 5.2, and reports further reductions in repetition; this note is the token-level objective (Section 5.1, Equation 4).
- The source reports the result as reducing repetition and dullness while maintaining perplexity, not as eliminating repetition; the human 4-gram repetition rate in its Table 2 is 0.006.
