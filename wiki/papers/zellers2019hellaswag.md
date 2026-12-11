---
type: paper
title: "HellaSwag: Can a Machine Really Finish Your Sentence?"
authors: [Rowan Zellers, Ari Holtzman, Yonatan Bisk, Ali Farhadi, Yejin Choi]
year: 2019
venue: "Proceedings of the 57th Annual Meeting of the Association for Computational Linguistics"
arxiv: "1905.07830"
doi: 10.18653/v1/P19-1472
summary: "Introduces HellaSwag, a 70,000-example benchmark of commonsense natural language inference built by adversarial filtering, on which humans score 95.6% and the best model of the paper scores 47.3%."
review: draft
---

## What it shows

- Introduces HellaSwag, a benchmark for commonsense natural language inference built by Adversarial Filtering, in which a model is given a context and four endings and must choose the true next event (Abstract, Section 4).
- The benchmark has 70,000 examples drawn from ActivityNet Captions and WikiHow: 25,000 of the best ActivityNet contexts and 45,000 of the best WikiHow contexts after human validation (Sections 4.1–4.4, Appendix E).
- It has a validation and a test split of 10,000 examples each, and within each split 5,000 in-domain examples from categories seen in training and 5,000 zero-shot examples from held-out categories (Section 4.4, Table 1).
- Humans reach 95.6% accuracy on the test split, while every model scores below 50% overall, the best being BERT-Large at 47.3% (Table 1).
- Argues from experiments on SWAG that BERT's high accuracy there came largely from dataset-specific distributional biases picked up during finetuning, rather than from commonsense reasoning (Sections 3 and 5.1).

## Limits

The benchmark is a snapshot of a moving target: the paper argues that benchmarks of this kind must co-evolve with the state of the art (Abstract; Section 1; Section 7), and asks what will happen when HellaSwag is solved (Section 6.3). Human accuracy is measured with five crowd workers and a majority vote on 200 examples from each of the two source datasets for each number of previous validators (Appendix F). The models evaluated are the baselines of Section 5, and the largest of them is BERT-Large.
