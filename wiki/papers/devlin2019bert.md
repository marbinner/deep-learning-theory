---
type: paper
title: "BERT: Pre-training of Deep Bidirectional Transformers for Language Understanding"
authors: [Jacob Devlin, Ming-Wei Chang, Kenton Lee, Kristina Toutanova]
year: 2019
venue: "Proceedings of the 2019 Conference of the North American Chapter of the Association for Computational Linguistics: Human Language Technologies, 4171–4186"
arxiv: "1810.04805"
doi: 10.18653/v1/N19-1423
summary: Pre-trains a deep bidirectional transformer by masked language modelling and next-sentence prediction, reporting state of the art on eleven tasks; its pre-training runs Adam with a 10,000-step warmup and linear decay.
review: draft
---

## What it shows

- Introduces BERT, a transformer encoder pre-trained on a large text corpus by masked language modelling, in which 15% of the token positions of each sequence are chosen at random and predicted from the whole context, and next-sentence prediction, and fine-tuned with one additional output layer for a range of tasks; it reports new state of the art on eleven tasks, pushing the GLUE score to 80.5% and the SQuAD v1.1 Test F1 to 93.2 (Sections 1, 3 and 4).
- Pre-training uses Adam with learning rate 1e-4, $\beta_1 = 0.9$, $\beta_2 = 0.999$, L2 weight decay 0.01, learning rate warmup over the first 10,000 steps and linear decay of the learning rate, with a batch of 256 sequences (128,000 tokens) for 1,000,000 steps (Appendix A.2).
- The deep bidirectional model beats the left-to-right and deep concatenation alternatives: in the ablation of Table 5, the left-to-right model without next-sentence prediction performs worse than the masked language model on all tasks, with large drops on MRPC and SQuAD (Section 4.1).

> [!notation]
> - $\beta_1$, $\beta_2$ — the exponential decay rates of the first and second moment estimates of [[Adam]]; the source writes them `${\beta}_{1}$` and `${\beta}_{2}$`.

## Limits

The paper is a system and empirical paper: the claims about what pre-training buys are measured on the tasks it lists, and the comparisons between pre-training objectives are under the settings of the paper. Its training recipe — the warmup and linear decay above — is reported as a choice that worked, not as a result with a comparison of alternatives; the schedule is what later papers measure against, as [[xiong2020layer]] do on the same model class. The paper does not state why the warmup is there.
