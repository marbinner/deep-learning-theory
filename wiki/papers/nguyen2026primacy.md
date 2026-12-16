---
type: paper
title: "On the Primacy Bias in RLVR Training"
authors:
  - Phuc Minh Nguyen
  - Ngoc-Hieu Nguyen
  - Parshin Shojaee
  - Chinh Duc La
  - Duy Minh Ho Nguyen
  - Rui Zhang
  - Khoa D. Doan
  - Ting Hua
  - Nitesh V. Chawl
year: 2026
venue: "arXiv preprint"
arxiv: "2611.04061"
summary: "Studies primacy bias in RLVR through the lazy training regime, finding coverage shrinkage from pretrained initialization and an easy-versus-hard trade-off during mixed and hard-only training."
review: draft
---

## What it shows

- In a controlled MNIST image-classification experiment with pretraining class skew set by Zipf's law and fine-tuning by GRPO, RLVR from a pretrained model with skewness parameter 1.2 leads to coverage shrinkage on test inputs across easy, hard and uniform fine-tuning distributions, while RLVR from a randomly initialized model does not show that shrinkage (Section 4.1, Figures 1–2).
- Reports that fine-tuning from a pretrained model on easy problems sharpens performance on already learned classes and shrinks coverage; training on hard problems initially improves Pass@$k$ but eventually degrades with prolonged training as loss on easy classes rises and majority classes are forgotten; larger skew delays gains on hard problems, yields sparser parameter updates and lower CKA alignment on hard data (Section 4.1–4.2, Figures 2–3).
- Reports that RLVR-fine-tuned reasoning models are well approximated by linearization around their base model and show minimal feature and kernel drift, which the paper takes as evidence for a lazy regime (Section 5, Figures 5–6).
- In LLM experiments fine-tuning Qwen2.5-3B-Instruct on the MATH dataset and evaluating on OlympiadBench, Minerva and MATH-500, finds that RLVR on mixed data mainly improves easy subsets while hard subsets show little gain even when training is focused on them; training on hard examples improves Pass@$k$, and prolonged hard-only training expands Pass@$k$ on base-unsolvable problems but forgets easy problems (Section 6, Table 2 and Figures 7–10).

## Limits

- Difficulty in the large-scale LLM experiments is estimated by the model's accuracy on MATH rather than controlled directly, while in the toy experiments it is controlled by the pretraining skew (Section 6.1 remark).
- The evidence for the lazy regime is an approximation and kernel-drift measurement on the models and datasets studied, not a theorem that all RLVR runs remain in the lazy regime.
- The hard-only training finding is a trade-off: the paper reports gains on base-unsolvable problems accompanied by forgetting of easy problems, so it does not claim that hard-only training raises coverage on all evaluation sets.
- The arXiv metadata of 2611.04061 lists the last author as "Nitesh V. Chawl", while the paper's own author block prints "Nitesh V. Chawla"; the author list above follows the metadata record, which `cargo run -- verify` compares the note with.
