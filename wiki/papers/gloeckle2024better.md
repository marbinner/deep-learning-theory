---
type: paper
title: "Better & Faster Large Language Models via Multi-token Prediction"
authors: ["Fabian Gloeckle", "Badr Youbi Idrissi", "Baptiste Rozière", "David Lopez-Paz", "Gabriel Synnaeve"]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning (ICML 2024), PMLR 235:15706–15734"
arxiv: "2404.19737"
summary: "Proposes multi-token prediction, which trains a language model to predict several future tokens at each position with independent heads on a shared trunk, and reports gains on code and small algorithmic tasks."
review: draft
---

## What it shows

- Defines the multi-token prediction objective: at each position of the training corpus the model predicts the `n` future tokens with `n` independent output heads on top of a shared trunk, and the loss is the cross-entropy of those tokens (Section 2, Equations 1 and 2).
- Reports that a 7B model trained on 200B tokens of code with 4-token prediction beats the next-token model on MBPP and HumanEval at pass@1, 10 and 100, and that on APPS/Intro the 6-token model takes the lead (Table 1, Section 3.4).
- Reports that multi-token prediction is worse than the next-token baseline for small model sizes trained on code and outperforms it at scale, over 300M to 13B parameters (Figure 3, Section 3.1).
- Reports an order of the forward and backward passes over the heads that lowers peak GPU memory from `O(nV+d)` to `O(V+d)`, where `n` is the number of heads, `V` the vocabulary size and `d` the width of the latent representation, at no expense in runtime (Section 2, Table S5).
- Reports self-speculative decoding with the additional heads at $3.0\times$ the speed of next-token decoding on code for a 7B 4-token model and $6.4\times$ for an 8-byte model (Section 3.2).
- Reports ablations on the number of predicted tokens (`n = 1, 2, 4, 6, 8`), on training for multiple epochs, on finetuning on [[CodeContests]], and on natural-language benchmarks, where 4-token prediction does not improve multiple-choice accuracy and improves summarization (Sections 3.4–3.7, Table 1).
- Reports on synthetic tasks that 2-token prediction forms induction capability at model sizes of 30M nonembedding parameters and below, and that multi-token prediction raises accuracy on a polynomial-arithmetic task (Sections 4.1 and 4.2, Figures 7 and 8).
- Gives an information-theoretic decomposition of the 2-token loss into a local cross-entropy term, twice a relative mutual information term and a shifted next-token term (Section 5.2, Appendix L.2).

## Limits

- The explanation of why multi-token prediction helps is offered as speculation, in a section titled "Why does it work? Some speculation" (Section 5).
- The advantage depends on model size: at 300M and 600M parameters the 4-token model is worse than the next-token baseline on MBPP, at 1.0, 6.3 and 20.1 against 1.8, 10.4 and 29.9 for pass@1, 10 and 100 at 300M (Appendix E, Table S7).
- The experiments are the authors' own pretraining runs of models from 300M to 13B parameters (Section 3.1); the only formal result of the paper is an identity about relative mutual information (Lemma L.3), and it proves nothing about the effect of the objective on what a model can do.
- Finetuning Llama 2 directly with the 4-token prediction loss does not significantly improve performance over the next-token baseline, which the authors suppose is because the new loss changes the initialization too abruptly (Appendix D, Table S6).
- The objective is studied in transformer language models trained on code, natural language and small synthetic tasks; the paper draws no conclusion about other architectures.
