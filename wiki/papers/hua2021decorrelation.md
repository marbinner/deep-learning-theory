---
type: paper
title: "On Feature Decorrelation in Self-Supervised Learning"
authors: ["Tianyu Hua", "Wenxiao Wang", "Zihui Xue", "Sucheng Ren", "Yue Wang", "Hang Zhao"]
year: 2021
venue: "International Conference on Computer Vision (ICCV) 2021"
arxiv: "2105.00470"
summary: Names and characterizes dimensional collapse in self-supervised learning, and introduces a decorrelated batch normalization that removes the collapse and improves downstream accuracy.
review: draft
---

## What it shows

- Introduces the term "dimensional collapse" for embeddings that occupy only a lower-dimensional subspace of the available space, and connects it with strong correlations between axes.
- Shows that in a concise self-supervised framework with batch normalization the embedding can avoid complete collapse while still collapsing in certain dimensions, and that decorrelated batch normalization alleviates it (Section 3).
- Adapts DBN (decorrelated batch normalization) to the setting and proposes a shuffled variant that enforces further feature decorrelation, and reports that further decorrelation improves linear-evaluation accuracy on five benchmarks: CIFAR-10, CIFAR-100, STL-10, Tiny ImageNet and ImageNet (Sections 3.3 and 4).

## Limits

- The observations are empirical, in the concrete framework the paper sets up (a specific loss, batch normalization and architecture); the paper contains no proof that dimensional collapse occurs in every self-supervised method.