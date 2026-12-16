---
type: paper
title: "P-Tuning v2: Prompt Tuning Can Be Comparable to Fine-tuning Universally Across Scales and Tasks"
authors: [Xiao Liu, Kaixuan Ji, Yicheng Fu, Weng Lam Tam, Zhengxiao Du, Zhilin Yang, Jie Tang]
year: 2022
venue: "Proceedings of the 60th Annual Meeting of the Association for Computational Linguistics (Volume 2: Short Papers), ACL 2022"
arxiv: "2110.07602"
doi: 10.18653/v1/2022.acl-short.8
summary: "Deep prompt tuning: continuous prompts prepended at every layer, not only the input layer, let a frozen language model match fine-tuning across model scales from 330M to 10B and across NLU tasks including sequence labeling."
review: draft
---

## What it shows

- Reports that input-layer prompt tuning ([[lester2021power]], P-tuning of [[liu2021gpt]]) underperforms fine-tuning on models from 100M to 1B parameters and performs poorly on hard sequence labeling tasks such as extractive question answering and named entity recognition (Section 3.1).
- P-tuning v2 prepends continuous prompts as prefix tokens at every layer of the frozen model, giving 0.1% to 3% trainable task-specific parameters, up from 0.01% for input-layer prompts (Section 3.2).
- Reports that P-tuning v2 matches fine-tuning on SuperGLUE at every scale tested, from BERT-large (335M) to GLM-xxlarge (10B), and on the sequence labeling tasks, where input-layer prompt tuning falls far short (Sections 4.1 and 4.2, Tables 2 and 3).
- Ablates prompt depth: with the same number of layers prompted, adding prompts to the layers nearest the output always beats adding them to the earliest layers (Section 4.3, Figure 3).

## Limits

- Every claim is an experiment on frozen bidirectional encoders (BERT-large, RoBERTa-large, DeBERTa-xlarge, GLM-xlarge/xxlarge) on SuperGLUE and sequence labeling benchmarks; the paper proves nothing about expressiveness.
- The published title, per the ACL Anthology record of DOI 10.18653/v1/2022.acl-short.8, is "P-Tuning: Prompt Tuning Can Be Comparable to Fine-tuning Across Scales and Tasks"; it drops "v2" and "Universally", which the arXiv version carries.
