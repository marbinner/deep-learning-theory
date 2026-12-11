---
type: paper
title: "Is Model Collapse Inevitable? Breaking the Curse of Recursion by Accumulating Real and Synthetic Data"
authors: ["Matthias Gerstgrasser", "Rylan Schaeffer", "Apratim Dey", "Rafael Rafailov", "Henry Sleight", "John Hughes", "Tomasz Korbak", "Rajashree Agrawal", "Dhruv Pai", "Andrey Gromov", "Daniel A. Roberts", "Diyi Yang", "David L. Donoho", "Sanmi Koyejo"]
year: 2024
arxiv: "2404.01413"
summary: Shows that accumulating real and synthetic data across generations keeps the test error of the ridgeless linear predictor bounded independently of the number of generations, whereas replacing the data makes it grow linearly.
review: draft
---

## What it shows

- Distinguishes accumulating data (later generations train on the real data plus all the synthetic data of earlier generations) from replacing it (later generations train only on the synthetic data), and studies the test error of each.
- Theorem 1: in the data accumulation setting, the fitted linear parameters of the ridgeless predictor are the truth plus a weighted sum of the noise vectors added at the iterations, the $i$-th with weight $1/i$ (Section 3.2).
- Theorem 2: for an $n$-fold synthetic data generation process with $T \ge d + 2$ samples per iteration and isotropic features, the test error of the ridgeless predictor fitted on the accumulated data is bounded by $\frac{\sigma^2 d}{T-d-1} \sum_{i=1}^n 1/i^2 \le \frac{\sigma^2 d}{T-d-1} \cdot \frac{\pi^2}{6}$, a constant times the clean-data error level; with data replaced, the test error quoted from Dohmatob et al. (2024) grows linearly in the number of iterations (Section 3.2).
- Finds empirically that replacing data makes the test error of sequences of causal transformers pretrained on TinyStories, of GeoDiff on molecular conformations and of variational autoencoders on CelebA grow over generations, while accumulating data keeps it flat (Sections 2 and 5).

## Limits

- The theory is a linear-regression analysis: the ridgeless predictor with isotropic features and $T \ge d + 2$ samples per iteration, extended by the source to ridge regression and the kernel setting; the experiments are on transformers, diffusion models and variational autoencoders, but no theorem is proved for them.

> [!notation]
> - $T$ — the number of samples added per iteration in the recursive process, as the source writes it.