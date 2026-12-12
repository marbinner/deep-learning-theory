---
type: paper
title: "ALBERT: A Lite BERT for Self-supervised Learning of Language Representations"
authors: [Zhenzhong Lan, Mingda Chen, Sebastian Goodman, Kevin Gimpel, Piyush Sharma, Radu Soricut]
year: 2020
venue: "International Conference on Learning Representations (ICLR 2020)"
arxiv: "1909.11942"
summary: "Introduces ALBERT, a BERT-style transformer encoder that factorizes the vocabulary embedding and shares all parameters across layers, and replaces next-sentence prediction with sentence-order prediction."
review: draft
---

## What it shows

- Introduces ALBERT with two parameter-reduction techniques: a factorized embedding parameterization, which decomposes the vocabulary embedding matrix of size $V \times m$ into matrices of size $V \times E$ and $E \times m$, where $m$ is the hidden size, and cross-layer parameter sharing, in which all parameters are shared across layers (Section 3.1). An ALBERT configuration similar to BERT-large has 18 times fewer parameters, 18M against 334M, and trains about 1.7 times faster (Section 1 and Table 1).
- Replaces BERT's next-sentence prediction loss with a sentence-order prediction loss, whose negative examples are two consecutive segments with their order swapped; next-sentence prediction cannot solve the sentence-order task (52.0% accuracy, near the random baseline), while sentence-order prediction solves the next-sentence task to 78.9% and the sentence-order task to 86.5%, and improves multi-sentence downstream tasks by about one point on average (Section 3.1 and Section 4.6, Table 5).
- Reports that ALBERT-xxlarge, with about 70% of BERT-large's parameters, improves development scores over BERT-large by 1.9% on SQuAD v1.1, 3.1% on SQuAD v2.0, 1.4% on MNLI, 2.2% on SST-2 and 8.4% on RACE (Section 4.3 and Table 2).
- Reports state-of-the-art results of 89.4 on GLUE, 92.2 F1 on the SQuAD 2.0 test set and 89.4 accuracy on RACE for ensembles, and 86.5 on RACE for a single model (Section 4.9 and Tables 9 and 10).
- Finds that removing dropout improves masked-language-modelling accuracy and downstream scores for ALBERT-xxlarge, and that additional training data improves most downstream tasks but not SQuAD, which is drawn from Wikipedia (Section 4.8, Tables 7 and 8).
- Pre-trains on BookCorpus and English Wikipedia, about 16 GB of uncompressed text, with a batch size of 4096, the Lamb optimizer at learning rate 0.00176, 125,000 steps, a 30,000-token SentencePiece vocabulary and a maximum input length of 512 (Section 4.1).
- Reports in the appendix that with all parameters shared, a 12-layer network performs close to a 24-layer one and a 48-layer one declines, and that increasing the hidden size has diminishing returns and declines at a hidden size of 6144 (Appendix A.1 and A.2, Tables 11 to 13).

> [!notation]
> - $V$ — the vocabulary size.
> - $E$ — the size of the factorized vocabulary embedding.

## Limits

- The paper gives the parameter count of ALBERT-xxlarge as 235M in Table 1 and as 233M in the text of Section 3.2; the model card of the released `albert/albert-xxlarge-v2` checkpoint gives 223M, and the checkpoint's safetensors metadata counts 223,180,256 parameters.
- The state-of-the-art results of Section 4.9 use additional training data and, for the best scores, ensembles of models fine-tuned from different training steps; the single-model and ensemble numbers are reported separately.
- The paper measures the parameter efficiency and downstream scores of the configurations it trains; it does not report the inference cost of the released checkpoints, and it notes in the discussion that ALBERT-xxlarge is computationally more expensive than BERT-large despite having fewer parameters.
- The model card of the released checkpoint states that version 2 differs from version 1 in dropout rates, additional training data and longer training, and gives no release date; the paper's first version is of 26 September 2019 and its last revision of 9 February 2020.
