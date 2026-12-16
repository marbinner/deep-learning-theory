---
type: result
summary: On WikiText-103, a 16-layer Transformer trained by maximum likelihood repeats n-grams far more than human text under greedy decoding, and its next-token predictions overproduce frequent and recently used tokens.
rigor: empirical
provenance: published
source: "[[welleck2020neural]]"
locator: "Section 4; Section 6.2 and Table 2"
assumes: ["[[WikiText-103]]", "[[Greedy decoding]]", "[[Next-token prediction (definition)]]"]
unreported: [initialization, regime]
shows: ["[[Neural text degeneration]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

On [[WikiText-103]], a 16-layer Transformer language model trained with maximum likelihood repeats n-grams far more than human text under [[Greedy decoding|greedy decoding]]: the average percentage of repeated n-grams in continuations is 43% against 0.5% for humans over validation prefixes (Section 4), and the test-set 4-gram repetition rate is 0.442 against 0.006 for human text (Table 2). The source also reports that next-token predictions appear in the preceding 128 words 62% of the time against 49% in ground-truth text, and that greedy predictions contain about 40% fewer unique tokens (11.6k against 18.9k) while overproducing frequent tokens (Section 4).

```quote
The problem is seen by observing samples in Appendix Table 4, which shows completions from the state-of-the-art GPT-2 language model (Radford et al., 2019). Greedy decoding as well as top-k and nucleus sampling exhibit degenerate repetition (with a certain hyper-parameter setting), although greedy decoding shows the worst degradation. Using a Transformer language model trained with maximum likelihood (§6), we find that the average percentage of repeated n-grams in model continuations with greedy decoding (43%) far exceeds that of humans (0.5%), computed over prefixes drawn from a validation corpus.
[...]
For instance, the Transformer language model (§6) predicted next-tokens that appeared in the preceding 128 words 62% of the time, versus 49% in ground-truth text. This is especially concerning since the maximum-likelihood objective focuses on optimizing next-token conditional distributions.
[...]
With the Transformer language model (§6), the set of next-token greedy predictions on a held-out validation set
had roughly 40% fewer unique tokens than the ground-truth tokens (11.6k vs. 18.9k), and overproduced frequent tokens (Appendix Figure 1). Such behavior has been linked to generations being judged as dull by humans because rare words can add engaging specificity (Weston et al., 2018; See et al., 2019).
```

## Method

The source trains a 16-layer Transformer with 8 attention heads, embedding dimension 1,024 and fully connected dimension 4,096 on WikiText-103 at the word level, using fixed-length contiguous sequences of 1,536 tokens for up to 150k updates and selecting the checkpoint with the best validation perplexity (Section 6). It evaluates continuations of 50-token prefixes of length 100 tokens; greedy search chooses the highest-probability token at each step, beam search uses beam size 10, and Table 2 reports results on the test subset of WikiText-103 (Section 6, Section 6.1). The repetition percentages of Section 4 are computed over prefixes drawn from a validation corpus.

## Remarks

- The source frames repetition and token-distribution mismatch as two degenerate properties of conventional neural language models trained with the maximum-likelihood objective (Section 4).
- The numbers are from one architecture, one dataset and one training run per objective; the source does not report confidence intervals for them.
