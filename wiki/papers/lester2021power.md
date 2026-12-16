---
type: paper
title: "The Power of Scale for Parameter-Efficient Prompt Tuning"
authors: [Brian Lester, Rami Al-Rfou, Noah Constant]
year: 2021
venue: "Proceedings of the 2021 Conference on Empirical Methods in Natural Language Processing (EMNLP 2021)"
arxiv: "2104.08691"
doi: 10.18653/v1/2021.emnlp-main.243
summary: "Prompt tuning: a frozen language model is conditioned on a small set of learned soft-prompt embeddings, and matches full model tuning as the model grows past billions of parameters."
review: draft
---

## What it shows

- Defines prompt tuning: the model weights stay frozen and only $p$ prompt embeddings prepended to the embedded input are trained by backpropagation on labeled task data (Section 2).
- Reports that prompt tuning becomes more competitive with model tuning as the frozen T5 model grows: at the XXL size (11 billion parameters) prompt tuning matches even the stronger multi-task model-tuning baseline on SuperGLUE, with over 20,000 times fewer task-specific parameters (Section 3.1, Figure 1).
- Ablates prompt length, initialization, pre-training objective and LM adaptation, and reports that the largest model is the most robust to every choice, giving strong results even with a single-token prompt (Section 3.2, Figure 3).
- Reports that prompt tuning beats manual GPT-3 prompt design by a large margin, and that learned prompts are word-like in the frozen model's embedding space but not interpretable as sequences (Sections 3.1 and 7).
- Reports better zero-shot robustness to domain shift than full model tuning on MRQA 2019 question answering (on the majority of out-of-domain datasets) and on QQP-to-MRPC paraphrase detection; the reverse paraphrase direction is mixed, with a small accuracy gain and a small F1 drop (Section 5, Tables 1 and 2).

## Limits

- Every claim is an experiment on frozen T5 checkpoints (encoder-decoder, span-corruption pre-training with LM adaptation) on SuperGLUE, MRQA and GLUE tasks; the paper proves nothing about what prompt tuning can express.
- The comparison to GPT-3 few-shot is to numbers reported in the GPT-3 paper, not re-measured.
