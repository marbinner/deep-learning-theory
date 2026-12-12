---
type: paper
title: "ELECTRA: Pre-training Text Encoders as Discriminators Rather Than Generators"
authors: [Kevin Clark, Minh-Thang Luong, Quoc V. Le, Christopher D. Manning]
year: 2020
venue: "International Conference on Learning Representations (ICLR) 2020"
arxiv: "2003.10555"
summary: Pre-trains a text encoder as a discriminator that tells the tokens of an input from replacements sampled by a small masked language model, and matches RoBERTa and XLNet on GLUE and SQuAD with less compute.
review: draft
---

## What it shows

- Introduces replaced token detection: a small generator trained by masked language modelling replaces some of the tokens of an input, and a discriminator is trained to predict, for every position of the corrupted sequence, whether the token there is an original or a replacement, with a sigmoid output on the encoder's representation at that position (Section 2).
- The generator is trained with maximum likelihood rather than adversarially, and the two networks are trained jointly with the discriminator's loss weighted by 50; after pre-training the generator is thrown out and the discriminator is fine-tuned on downstream tasks (Section 2 and Appendix A).
- The model architecture and most hyperparameters are BERT's; tying the token and positional embeddings of the generator and the discriminator scores 84.3 on GLUE against 83.6 with no tying and 84.4 with all weights tied, and a generator one quarter to one half the size of the discriminator works best (Section 3.2).
- ELECTRA-Small is trained on one GPU in four days and scores 79.9 on GLUE dev, five points above a BERT-Small model trained with the same hyperparameters and above the much larger GPT, while ELECTRA-Base scores 85.1 against BERT-Base's 82.2 (Table 1).
- ELECTRA-Large is the size of BERT-Large: it scores 89.0 on GLUE dev after 400k steps, comparable to RoBERTa and XLNet with less than a quarter of their pre-training compute, and 89.5 after 1.75M steps (Table 2), and the longer-trained model outperforms ALBERT on GLUE and sets a new state of the art on SQuAD 2.0 (Sections 1, 3.4 and 5, and Table 4).
- An ablation over pre-training objectives attributes most of the gain to defining the loss over all input tokens: ELECTRA scores 85.0 on GLUE, All-Tokens MLM 84.3, Replace MLM 82.4, ELECTRA over the masked 15% of tokens only 82.4, and BERT 82.2 (Table 5).
- Evaluated as a masked language model through the discriminator's scores, ELECTRA-Base reaches 75.5% accuracy against BERT-Base's 77.9% on Wikipedia and BooksCorpus, which the paper reads as the model trained for generation doing better at generation (Appendix G).

## Limits

The paper is an empirical and systems paper: its comparisons are between pre-training objectives run under its own implementation, data and fine-tuning procedure, and the GLUE test-set numbers of Table 3 use ensembling and other task-specific tricks that the paper says make the comparisons less direct (Appendix B). The gains it reports are measured on GLUE and SQuAD, and the explanation it offers for them — that learning from all tokens is more efficient, and that a discriminative model need not model the whole distribution over tokens — is offered as a hypothesis, with the paper saying that more analysis is needed to explain the parameter efficiency (Section 3.5). It gives the parameter counts of its three sizes as 14M, 110M and 335M (Table 1 and Table 2), the large one as 330M in Table 8, and it names no release date for the weights, which it announces at a GitHub address. The model card and the configuration file of the released weights, [[google2022electracard]], give the licence and the numbers of the architecture.
