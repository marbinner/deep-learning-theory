---
type: paper
title: "Transformer Language Models without Positional Encodings Still Learn Positional Information"
authors: [Adi Haviv, Ori Ram, Ofir Press, Peter Izsak, Omer Levy]
year: 2022
venue: "Findings of the Association for Computational Linguistics: EMNLP 2022"
arxiv: "2203.16634"
summary: Trains causal language models with no explicit positional encoding (NoPos) and finds them close to models with learned, sinusoidal or ALiBi encodings, with absolute positions recoverable from their hidden states.
review: draft
---

## What it shows

- Defines the NoPos language model as a causal transformer trained with no explicit positional information, and compares it with three baselines: learned absolute position embeddings, sinusoidal embeddings and ALiBi (Section 3).
- Reports validation perplexity on WikiText-103 with the 247M-parameter adaptive embedding transformer of Baevski and Auli (2019) on 512-token sequences and on an excerpt of the Pile with a 1.3B-parameter GPT-3 XL architecture on 1024-token sequences: NoPos reaches 20.97 and 13.10, against 20.42 and 13.05 for learned embeddings, 20.16 and 12.93 for sinusoids and 19.71 and 12.51 for ALiBi, gaps of 0.55 and 0.05 from learned embeddings (Table 1).
- Reports that the gap to the position-aware models narrows as the model grows from 125M to 1.3B parameters on the Pile, and that the gaps between NoPos, learned embeddings and sinusoids remain almost constant as the sequence length grows from 256 to 2048 tokens, while ALiBi's advantage grows (Tables 2 and 3).
- Probes each layer of the trained 1.3B-parameter models with a two-layer ReLU classifier that predicts the absolute position of a token, and finds that the NoPos model has no positional information in the first layer, becomes position-aware within four layers, and by the middle layer predicts absolute positions about as well as the model with learned position embeddings (Section 5, Figure 2).
- Reports that shuffling the tokens of the prefix raises the token-level loss of a NoPos model from about 4 to about 11, so its predictions are not order-invariant (Section 5, Appendix B).
- Reports that a masked language model based on RoBERTa large fails without positional encoding, with a validation perplexity of 147.18 against about 4.0 for the position-aware baselines, and conjectures that causal attention is what lets a decoder-only model infer positions (Section 6, Table 4).
- Conjectures that causal attention lets the model predict the number of attendable tokens at each position, and so approximate absolute position (Section 6).

## Limits

The models are between 125M and 1.3B parameters, and the paper says the trend leads it to believe the finding holds for larger models but that the largest models are more than a hundred times bigger, so the result there can be unexpected. It notes that NoPos is always slightly worse than the position-aware models, although the margins are small, and that training at 1.3B parameters is resource-intensive; the trained models are released at https://github.com/adihaviv/NoPos.
