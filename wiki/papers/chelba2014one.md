---
type: paper
title: "One Billion Word Benchmark for Measuring Progress in Statistical Language Modeling"
authors: [Ciprian Chelba, Tomas Mikolov, Mike Schuster, Qi Ge, Thorsten Brants, Phillipp Koehn, Tony Robinson]
year: 2014
venue: "Interspeech 2014"
arxiv: "1312.3005"
doi: 10.21437/Interspeech.2014-564
summary: Introduces the One Billion Word Benchmark, about 829 million words of English news text from WMT11, and reports perplexities of n-gram, maximum-entropy and recurrent-neural-network language models on it.
review: draft
---

## What it shows

- The benchmark holds 829,250,940 words, counting the sentence-boundary markers, after duplicate sentences were removed from the English monolingual corpora of WMT11, which had about 2.9 billion words before that removal (Section 2).
- Its vocabulary has 793,471 words, markers included, made by keeping the words that occur at least three times and mapping the rest to `<UNK>`; the out-of-vocabulary rate on the test set is 0.28% (Section 2).
- The data were split into 100 disjoint partitions in randomized sentence order, one partition (1%) held out, and the held-out set split again into 50 partitions, one of which, 159,658 words, is the test set used in the paper (Section 2).
- Because the sentence order was randomized before the split, the benchmark is not useful for models that capture long-context dependencies across sentence boundaries (Section 2).
- On the test set, the unpruned interpolated Kneser-Ney 5-gram baseline reaches perplexity 67.6, the recurrent-neural-network models from 58.3 down to 51.3, and the linear combination of all the models 43.8, a 35% reduction in perplexity, or about 10% in cross-entropy in bits, over the baseline (Table 1, Table 2, Section 5.2).

## Limits

- The paper compares modelling techniques on one corpus; it reports no result on any task beyond word-level language-model perplexity.
- The models it trains are n-gram, maximum-entropy and recurrent-neural-network language models; no transformer architecture is among them, and the paper gives no architecture beyond the neuron counts of its recurrent models (Table 1, Section 4.4).
- Ngo et al. 2021 later argue that the benchmark, drawn from the WMT11 news crawl, is poorly matched to models trained on later Common Crawl scrapes, which perform worse on it over time for distributional reasons, and that it should be used only to assess a model's ability to learn one specific fixed distribution ([[ngo2021no]], Sections 3 and 5).
