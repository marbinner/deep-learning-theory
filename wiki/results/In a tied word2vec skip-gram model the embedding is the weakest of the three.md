---
type: result
summary: In a word2vec skip-gram model trained on text8, the correlation of the tied embedding with human similarity judgments is below that of the input and the output embedding on all five benchmarks the source uses.
rigor: empirical
provenance: published
source: "[[press2017using]]"
locator: "Section 4.1 and Table 2"
assumes: []
unreported: [target, initialization, objective, algorithm, regime]
review: draft
---

In the word2vec skip-gram model the tying that helps a recurrent language model does not help: the embedding of the tied model is worse than both the input and the output embedding of the untied model on every one of the five benchmarks the source reports. On Simlex999 the three correlations are 0.30 for the input embedding, 0.29 for the output one and 0.17 for the tied one; on Verb-143 they are 0.41, 0.34 and 0.12; on MEN 0.66, 0.61 and 0.50; on Rare-Word 0.34, 0.34 and 0.23; on MTurk-771 0.59, 0.54 and 0.37.

```quote
As can be seen in Tab. 2, the output embedding is almost as good as the input embedding. As expected, the embedding of the tied model is not competitive.
```

## Method

The source trains the word2vec skip-gram model and its tied version on the text8 dataset, with a vocabulary of the words that appear at least five times, and computes for each of the three embeddings the Spearman correlation of the cosine distances between all pairs of words with human judgments of the strength of the relation, on the five benchmarks of Section 4.1.

## Remarks

- The reason the source gives for tying being inappropriate here is one it takes from Goldberg and Levy (2014): in the skip-gram model the state that is read out is the identity, so if the model gives the input word little probability then so is the norm of its embedding. The source does not say that the probability is close to zero; that is the step that would make the argument bite, and it is not in the paper. It adds that the argument does not hold for recurrent models, since the LSTM layers decouple the two ends.
- The result is about one dataset, one vocabulary rule and one model, and it is a negative result about the quality of the embedding as a representation of words, not about the perplexity of a language model built on it.
- The same source reports that the input embedding of a recurrent language model is far worse than its output embedding, and there the tied embedding is comparable to the output one (Table 3), so what the tying does to the embedding depends on the model.