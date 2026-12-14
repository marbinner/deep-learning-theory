---
type: paper
title: "Tying Word Vectors and Word Classifiers: A Loss Framework for Language Modeling"
authors: ["Hakan Inan", "Khashayar Khosravi", "Richard Socher"]
year: 2017
venue: "International Conference on Learning Representations (ICLR) 2017, as listed on the OpenReview record, https://openreview.net/forum?id=r1aPbsFle"
arxiv: "1611.01462"
summary: "Augments the cross-entropy loss of a recurrent language model with a term that scores predictions against the embedding space, and reuses the embedding matrix as the output classifier."
review: draft
---

## What it shows

- Adds to the cross-entropy loss of a recurrent language model a term that measures the Kullback–Leibler divergence between the model's prediction and a target distribution built from the embedding space, so that the model is trained against words that are similar to the observed one as well (Section 3).
- Shows, for the case where the input embedding and the hidden state have the same dimension, zero output bias, zero training loss, the augmented loss as the whole loss and a temperature that tends to infinity, that the gradient of the augmented loss with respect to the logits is proportional to the difference of the model's logits and those of the embedding-space target, so that when both matrices are of full rank and there are more linearly independent hidden states than the embedding dimension the training loss forces the output matrix into the column space spanned by the input embedding (Section 4).
- Argues from that analysis that constraining the output matrix to the transposed input embedding is not only a regularizer but the choice the augmented loss would drive the model to, and proposes it as a second improvement (Section 4, Section 6.2).
- Measures the subspace distance between the two matrices after training an LSTM with the augmented loss alone, and reports that it falls from almost 1 with no augmentation to about 0.06 with only the augmented term, already at temperatures as low as 2 (Section 6.2, Figure 1).
- Reports on the Penn Treebank and Wikitext-2 that reusing the embedding alone improves on the baseline at every one of its three network sizes — 200, 650 and 1500 units — that the gain is larger than that of the augmented loss for the large networks, and that the two together are best; the recurrent highway network with reused embeddings improves perplexity by 2.5 (Section 6.3, Tables 1 and 3).

## Limits

- The analysis holds in the limit of an infinite temperature, with zero output bias, zero training loss, and input embedding and hidden state of the same dimension; the paper itself says the scenario is difficult to replicate exactly.
- The subspace experiment trains with the augmented loss only, without regularization, and constrains every row of the input embedding to have norm one, which is not the setup of the perplexity results.
- The perplexity results are for two-layer LSTMs of variational-dropout type on two corpora; no transformer is among them.
- The paper reports that the augmented loss gives the smaller networks the better performance gain and that reusing the embedding outperforms the augmented loss for the larger networks (Section 6.3).
- The report was first made public as a technical report of the same authors, and the paper says the work of Press and Wolf was concurrent and empirical; the theory is the paper's own addition.
- The venue is the ICLR 2017 record on OpenReview, https://openreview.net/forum?id=r1aPbsFle; the page itself sits behind a browser verification that could not be opened from this machine. The arXiv record carries no venue, and the bibliography of [[gao2019representation]] (which was opened) cites the paper as "Proceedings of the International Conference on Learning Representations, 2017".