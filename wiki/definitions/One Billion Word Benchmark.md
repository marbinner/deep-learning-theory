---
type: definition
kind: object
family: dataset
aliases: [1B Word Benchmark, Google Billion Word benchmark, One Billion Word Language Model Benchmark]
summary: "A corpus of 829,250,940 words of English news text from the WMT11 crawl, with a fixed vocabulary and held-out test set, on which language models were scored by perplexity."
axis: data
source: "[[chelba2014one]]"
locator: "Section 2; Abstract"
modality: text
task: "Word-level language modeling: predict the next word of a sentence; the source scores models by the perplexity on its held-out test set (Abstract, Section 5.1)."
examples: 829250940
synthetic: no
review: draft
---

The **One Billion Word Benchmark** is a corpus of English news text gathered for measuring progress in statistical language modeling ([[chelba2014one]], Abstract). Its text comes from the monolingual English corpora of the WMT11 website; after duplicate sentences were removed it holds 829,250,940 words, counting the sentence-boundary markers, and its vocabulary of 793,471 words, markers included, keeps the words that occur at least three times and maps the rest to a single unknown-word token, which leaves the test set an out-of-vocabulary rate of 0.28% (Section 2). The sentences were split in randomized order into 100 partitions, one partition held out, and the held-out set split again into 50 partitions, one of which, 159,658 words, is the test set of the paper; a model trained on the rest is scored on it by the perplexity of its next-word predictions, the baseline unpruned Kneser-Ney 5-gram reaching 67.6 and the best combination of models 43.8 (Section 2, Table 1, Table 2). Because the sentence order was randomized before the split, the source says the benchmark is not useful for models that capture long-context dependencies across sentence boundaries (Section 2).

```quote
We propose a new benchmark corpus to be used for measuring progress in statistical language modeling. With almost one billion words of training data, we hope this benchmark will be useful to quickly evaluate novel language modeling techniques, and to compare their contribution when combined with other advanced techniques. [...] Vocabulary (793471 words including sentence boundary markers <S>, <\S>) was constructed by discarding all words with count below 3
```

## Remarks

- The hub lists the benchmark among the datasets, and the family's properties have no place for the perplexity scores, the 100-way partitioning, the 793,471-word vocabulary or the 0.28% out-of-vocabulary rate of the test set, which the body gives instead; `task` names the next-word prediction, the loss of [[autoregressive next-token prediction]].
- The number of words counts the sentence-boundary markers `<S>` and `<\S>` (Section 2); the paper's test partition holds 159,658 words without the sentence-beginning marker, which the language model never predicts (Section 2).
- `classes` is empty: the source states no classification task on the corpus, only word-level language modeling. `input-size` is empty: the sentences have no fixed size.
