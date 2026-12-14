---
type: paper
title: "Beyond Weight Tying: Learning Joint Input-Output Embeddings for Neural Machine Translation"
authors: ["Nikolaos Pappas", "Lesly Miculicich Werlen", "James Henderson"]
year: 2018
venue: "Proceedings of the Third Conference on Machine Translation: Research Papers (WMT 2018), 73–83"
arxiv: "1808.10681"
doi: 10.18653/v1/W18-6308
summary: "Writes weight tying as the hard equality of the output classifier matrix with the transposed input embedding, lists what that equality forces, and replaces it by an output layer whose capacity can be set between tying and no tying."
review: draft
---

## What it shows

- Writes the untied output layer of an attention-based encoder-decoder as a softmax linear unit whose classifier rows are independent of one another, and the tied one as the same unit with the classifier matrix set to the transposed input embedding, which is only possible when the context dimension equals the embedding dimension (Section 2.1).
- Shows that, assuming the input embedding is approximately a product of a low-rank factor and a linear map, the tied distribution has the bilinear form of a joint input-output embedding model, so tying makes the model reuse the linear structure of the input embedding in the output layer instead of learning an explicit structure (Section 2.1.2, Eq. 5).
- Counts the effective parameters of the output layer in the three parametrizations and orders them, so that the tied output layer has the fewest and the untied the most, and the joint layer can be set anywhere between them by the dimension of the joint space (Section 2.2.2, Eq. 8 to Eq. 11, Eq. 17).
- Lists three limitations of tying: it gives every word with a similar input embedding a similar chance of being generated, it captures the relation between outputs only implicitly because no parameters are shared across output classifiers, and it forces the context dimension to equal the embedding dimension, which makes the capacity of the output layer hard to control (Section 1).
- Shows that the structure-aware output layer reduces to weight tying when its two projections are the identity, so that tying is the degenerate case of it (Section 3.3, Eq. 18).
- Reports on the two WMT 2017 language pairs English-German and English-Finnish, in both directions, that the tied model beats the untied baseline in many cases but scores significantly lower in two of the four sets, Fi→En and De→En at a vocabulary of about 64K, and that its difference to the untied baseline is not consistent (Section 4.3, Table 2; the depth variation is on German-English only, Table 5).

## Limits

- The three limitations are argued, not measured: the paper says the first two follow from the parametrization and shows examples of the first in Table 1, but gives no experiment that separates them.
- The equivalence of tying to a bilinear joint model rests on the assumption that the input embedding factorizes as a low-rank matrix times a linear map, which is not tested.
- The comparison is between output-layer parametrizations of the same encoder-decoder with 512-dimensional embeddings and hidden states; the joint layer needs negative sampling, and training slows when the joint space is wider than 512 (Table 4).
- The results are for byte-pair encoded subword vocabularies of 32K, 64K and 128K operations on the four translation sets of two language pairs; no language modelling result and no transformer is reported.