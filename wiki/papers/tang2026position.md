---
type: paper
title: "Position Bias Correction is Insufficient for One-Pass Attention Sorting"
authors:
  - Qiong Tang
  - Xiangkun Hu
  - Xiangyang Liu
  - Yiran Chen
  - Yunfan Shao
year: 2026
venue: arXiv preprint
arxiv: "2606.27793"
summary: Tests whether correcting an estimated position-bias curve lets single-pass attention sorting match iterative sorting on SynthWiki@28K, and finds that it does not.
review: draft
---

## What it shows

- The paper tests the hypothesis that position bias is the primary bottleneck of iterative Attention Sorting by estimating a per-prompt position-bias curve from the low-attention majority of documents and using it to debias raw attention scores for single-pass sorting (Sections 3.3 and 4).
- On SynthWiki@28K with LLaMA-2-7B-32K-Instruct, debiased one-pass sorting gives 94.83% containment accuracy, identical to uncalibrated one-pass sorting across all 600 examples; iterative five-pass sorting gives 95.50%, a gap of 0.67 points within one seed standard deviation (Section 4.2, Table 1).
- On YaRN-Llama-2-7b-64k, which has severe recency bias, debiased one-pass sorting gives 55.83% accuracy, 8.67 percentage points above uncalibrated one-pass sorting at 47.17%, but remains 14.84 points below iterative five-pass sorting at 70.67%, closing 37% of the gap (Section 4.2, Table 2).
- The authors conclude that in this setting position-bias correction alone is insufficient to match iterative sorting, and that the experiments refute the hypothesis that position bias is the primary bottleneck (Abstract and Section 5).
- The paper reports that the effect is strongly model-dependent: on LLaMA-2-7B-32K-Instruct, raw one-pass sorting already places the gold document near the end (mean position 164.86 of about 166), while the YaRN model benefits from debiasing but not enough to match iterative sorting (Section 4.2).

## Limits

The evaluation covers two models and one benchmark, SynthWiki@28K at about 28,000 tokens, with 200 examples per seed and three seeds. The debiasing hyperparameters were tuned on the same evaluation set reported in the results, which the authors note may overestimate the method's effectiveness. The authors do not measure which mechanisms account for the extra benefit of iterative sorting. The paper discloses that it was produced by an automated research system, with human authors reviewing and making minor editorial revisions.
