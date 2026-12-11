---
type: paper
title: "A Convolutional Encoder Model for Neural Machine Translation"
authors: [Jonas Gehring, Michael Auli, David Grangier, Yann N. Dauphin]
year: 2017
venue: "Proceedings of the 55th Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), pages 123–135"
arxiv: "1611.02344"
doi: "10.18653/v1/P17-1012"
summary: A convolutional encoder for machine translation that adds an embedding of the absolute position to each word embedding, and reports that position information is crucial for its shallow convolutional encoders.
review: draft
---

## What it shows

- Proposes a non-recurrent encoder built from a succession of convolutional layers, and compares it with a recurrent and a pooling encoder on IWSLT'14 German–English translation (Sections 3 and 5.1).
- Adds position embeddings to encode the absolute position of each source word within a sentence: each source embedding contains a position embedding as well as the word embedding, because averaging word embeddings conveys no positional information (Section 3.1).
- Reports that the results without position embeddings show that position information is crucial for convolutional encoders, in particular for the shallow ones, while recurrent encoders do not benefit from explicit position information (Section 5.1, Table 1).
- Restricts training sentences to at most 175 words, a threshold that it says ensures proper training of the position embeddings for the non-recurrent encoders (Section 4.1).

## Limits

The comparison of encoders with and without position embeddings is on one translation task, IWSLT'14 German–English, with the paper's own encoder configurations, and it measures accuracy, not how the position embeddings are used. The paper gives no formula for the position embedding beyond saying that each source embedding contains one, and no argument for why position information helps the convolutional encoder.
