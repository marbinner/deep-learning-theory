---
type: paper
title: "Train Short, Test Long: Attention with Linear Biases Enables Input Length Extrapolation"
authors: [Ofir Press, Noah A. Smith, Mike Lewis]
year: 2022
venue: "International Conference on Learning Representations (ICLR 2022)"
arxiv: "2108.12409"
summary: Shows that a transformer language model trained on short sequences extrapolates to longer ones when a fixed linear penalty on the distance between query and key replaces the position embeddings.
review: draft
---

## What it shows

- Measures how far transformer language models trained on WikiText-103 extrapolate: with sinusoidal position embeddings, a model trained on sequences of 512 tokens improves perplexity for 20 more tokens and then degrades, and one trained on 1024 tokens for 50 more; learned position embeddings cannot encode a position beyond the training length at all (Section 2.2, Figure 1, Appendix Tables 2 and 3).
- Reports that rotary position embeddings extrapolate further than sinusoidal ones (to about 200 more tokens after training on 512 and 100 after training on 1024), and that the learned relative bias of T5 extrapolates further still (about 600 and 800 more tokens), at the cost of training at least twice as slow (Section 2.2).
- Introduces attention with linear biases (ALiBi): no position embeddings, and a static, non-learned negative penalty added to each attention score, proportional to the distance between the query and the key, with a slope that differs by head and is fixed before training (Section 3).
- Reports that ALiBi models extrapolate: the model trained on 512 tokens reaches 18.40 perplexity at a validation length of 3072 tokens, against 19.73 at 512, and improves perplexity until at least around three times the training length, with the $L=512$ model improving perplexity even when the validation length exceeds 12k tokens; a 1.3-billion-parameter model trained on 1024 tokens reaches 8.9 perplexity at 2024 tokens against 9.16 at 1024 and outperforms by 0.09 perplexity a sinusoidal model trained on 2048 tokens, while training 11% faster and using 11% less memory (Sections 4.1 and 4.2, Figures 4, 5 and 6).
- Finds that the advantage over sinusoidal embeddings is largely explained by the model's avoidance of the early token curse, in which predictions near the start of a long subsequence have little context (Appendix B).

> [!notation]
> - $T$ — the number of tokens in a training sequence, and the length of a sequence at validation when the text says so.

## Limits

The measurements are language-model perplexity on WikiText-103, Toronto BookCorpus and CC100+RoBERTa, not accuracy on downstream tasks, and the paper says that extrapolation has not been explored before in transformer language modeling. One architecture family is used, the model of Baevski and Auli for the small runs, with all hyperparameters except the position method and the training length held fixed. The slopes are chosen by hand and the paper reports that trainable slopes did not extrapolate. ALiBi keeps improving perplexity up to about twice the training length in the 1.3B runs and only maintains, rather than improves, perplexity far beyond that. The paper's explanation of the effect through the early token curse is its own analysis, and it reports that the T5 bias, which also extrapolates, is too slow to be an efficiency gain.
