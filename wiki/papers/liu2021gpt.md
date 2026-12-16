---
type: paper
title: "GPT Understands, Too"
authors: [Xiao Liu, Yanan Zheng, Zhengxiao Du, Ming Ding, Yujie Qian, Zhilin Yang, Jie Tang]
year: 2021
venue: "arXiv preprint"
arxiv: "2103.10385"
summary: "Manual discrete prompts give unstable performance on NLU tasks; P-Tuning replaces them with trainable continuous prompt embeddings and reports stable, stronger results on LAMA and SuperGLUE for both frozen and tuned language models."
review: draft
---

## What it shows

- Reports that manual discrete prompts often lead to unstable performance, e.g. changing a single word in the prompt can result in a substantial performance drop (Section 1).
- Proposes P-Tuning: trainable continuous prompt embeddings in concatenation with discrete prompts, which stabilizes training by minimizing the gap between various discrete prompts and improves performance on LAMA and SuperGLUE (Sections 1 and 3).
- Reports that P-Tuning is generally effective for both frozen and tuned language models, under both the fully-supervised and few-shot settings (Section 1).

## Limits

- The paper is an engineering report on BERT-family models over the SuperGLUE and LAMA benchmarks; it proves nothing.
- The published title of the arXiv paper carries no venue; the version cited here is the arXiv preprint.