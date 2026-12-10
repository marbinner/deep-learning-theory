---
type: paper
title: "An Interpretability Illusion for BERT"
authors: [Tolga Bolukbasi, Adam Pearce, Ann Yuan, Andy Coenen, Emily Reif, Fernanda Viégas, Martin Wattenberg]
year: 2021
venue: arXiv preprint
arxiv: "2104.07143"
summary: Finds that the sentences most strongly activating a direction in BERT's sentence-embedding space appear to share a concept that changes with the corpus, and traces this to idiosyncratic corpora, local geometry and annotator bias.
review: draft
---

## What it shows

- Gives BERT-base uncased a corpus of sentences, takes the final-layer `[CLS]` embedding as each sentence's vector, and reads a direction — a single neuron (a basis vector) or a random direction — by the sentences whose embeddings have the largest projection on it.
- Reports an **interpretability illusion**: for many neurons the ten most strongly activating sentences share a clear pattern, but the pattern is different on each of four corpora (QQP, QNLI, Wikipedia, BookCorpus), and a neuron has on average 2.5 distinct patterns across them.
- Finds that random directions are as interpretable by this test as neurons: annotators found at least one pattern in 82% of the sets of ten sentences chosen by a random direction, against 80% for neurons and 14% for randomly drawn sentences.
- Traces the illusion to three sources: the four corpora occupy distinct regions of the embedding space and a linear classifier separates them; BERT's space has local semantic coherence, so nearby sentences share a topic without any direction along which it becomes more prevalent; and annotators differ in how readily they see a pattern.
- Proposes a **locality score**, the histogram intersection between the distances among the top activating sentences and the distances from each of them to its nearest neighbours in the full embedding space, and finds it higher for directions the annotators called meaningful.
- Reports evidence that some directions are global as well: the frequency of certain tokens, such as pronouns and common verbs, rises or falls monotonically along some neuron axes, and for a minority of neuron-token pairs this holds on all four corpora.

## Limits

The analysis is of one pretrained checkpoint of BERT-base, at the sentence level with the `[CLS]` embedding, and the authors say they checked layers 2 and 7 only informally. Whether the patterns are real is decided by two annotators who knew the corpus but not the condition, and the paper measures their disagreement rather than removing it. The locality score separates directions the annotators called meaningful from those they called meaningless with p-values between 0.0004 and 0.09 across corpora, so the evidence is strongest in aggregate.
