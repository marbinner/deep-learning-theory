---
type: paper
title: "Using the Output Embedding to Improve Language Models"
authors: ["Ofir Press", "Lior Wolf"]
year: 2017
venue: "Proceedings of the 15th Conference of the European Chapter of the Association for Computational Linguistics: Volume 2, Short Papers, 157–163"
arxiv: "1608.05859"
doi: 10.18653/v1/E17-2025
summary: "Recommends tying the input embedding of a neural network language model to its output embedding, derives the update rules that follow, and reports lower perplexity and fewer parameters at equal quality."
review: draft
---

## What it shows

- Shows that in the word2vec skip-gram model the output embedding is only slightly worse than the input embedding on five similarity benchmarks, while in the small and large LSTM language models of Zaremba et al. (2014) the input embedding is far worse than the output one (Section 4.1, Tables 2 and 3).
- Writes the gradient of the negative log-likelihood with respect to each row of the input embedding and of the output embedding of an untied LSTM language model, and observes that in the untied model only the row of the current input word is updated in the input embedding, while the output embedding updates every row at every step (Section 3).
- Shows that with the input and output embeddings tied to one matrix the update of every row except one is the update of the output embedding of the untied model, and that the tied matrix therefore has a higher Spearman correlation with the output embedding than with the input embedding of the untied model, in the small and the large LSTM language model of Zaremba et al. (2014) (Section 3, Section 4.1, Table 4).
- Reports that tying lowers test perplexity on the Penn Treebank for the large LSTM model, from 78.4 to 74.3, and for the large model with Bayesian dropout and weight decay, from 75.2 to 73.2, for the recurrent highway network from 68.5 to 66.0, and for the small LSTM model from 114.5 to 112.4, while the small model combined with their projection regularization reaches 100.9 with 2.69M parameters against 4.65M (Section 4.2, Tables 5, 6 and 7).
- Reports that in attention-based neural machine translation, tying the decoder's input and output embeddings lowers the parameter count by about 28 percent and three-way tying, which also ties the encoder's input embedding over a union vocabulary, by about 52 percent, at BLEU scores close to the untied baselines (Section 4.3, Table 8).

## Limits

- Tying is measured in three model families only: LSTM and recurrent highway language models, the word2vec skip-gram model and attention-based encoder-decoder translation models. The transformer is not among them.
- The paper's own result for word2vec is negative: the tied skip-gram embedding is below both the input and the output embedding on all five benchmarks (Table 2). The authors say that tying is not appropriate there, on an argument they take from Goldberg and Levy (2014): if the model gives the input word little probability then so is the norm of its embedding; the paper does not say that the probability is close to zero.
- On the large language model the tied model has worse training perplexity than the untied one, 48.5 against 37.8, and the gain is on validation and test only; the authors read it as less overfitting.
- The update-rule analysis is about one step of stochastic gradient descent on the softmax layer of a language model, with the simplifying assumption that the current input word and the target output word differ; nothing in it is proved about the whole training run.
- The projection regularization is proposed for models without dropout and does not help the large models, which regularize with dropout instead.
- The machine translation results are one configuration on two language pairs with byte-pair encoding of 89,500 merges, trained for 300K updates; the reported BLEU differences between tied, three-way tied and untied go in both directions.