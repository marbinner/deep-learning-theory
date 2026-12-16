---
type: paper
title: "Exploring the Robustness of In-Context Learning with Noisy Labels"
authors: [Chen Cheng, Xinzhi Yu, Haodong Wen, Jingsong Sun, Guanzhang Yue, Yihao Zhang, Zeming Wei]
year: 2024
venue: "ICLR 2024 Workshop on Reliable and Responsible Foundation Models"
arxiv: "2404.18191"
summary: Evaluates transformers on noisy in-context linear regression, finding robustness to several symmetric noise distributions and that training with Gaussian label noise improves robustness at inference.
review: draft
---

## What it shows

- Trains GPT-2 transformers on linear regression prompts and evaluates them under Gaussian, uniform, exponential, Poisson, multiplicative and salt-and-pepper noise on demonstration labels, comparing with least squares, nearest-neighbour and averaged estimators (Section 3).
- Under the symmetric additive noises — Gaussian, uniform, exponential and Poisson — the transformer outperforms the baselines and the paper estimates noise thresholds of 0.45, 1.10, 0.39 and 0.43, with satisfactory accuracy defined by normalized squared error at most 0.5; under multiplicative and salt-and-pepper noise it performs worse than the baselines and the zero estimator (Section 3, Table 1).
- Training on prompts whose labels carry Gaussian noise of scale from 0.2 to 1 improves test-time robustness to Gaussian noise above 0.5 for the standard and small model sizes; for the tiny model the improvement shrinks and clean-input performance falls (Section 4, Figure 3).
- The curriculum starts in a low-dimensional space and gradually increases the input dimension to 20, and the noisy training runs nearly converge by 30,000 steps (Section 4).

## Limits

The main experiments study linear regression in 20 dimensions with 100 demonstrations and a GPT-2 architecture trained on synthetic prompts; appendices also study non-i.i.d. outlier noise, polynomial regression of degrees 2–5, and input dimensions 3, 5 and 10. The optimizer, learning rate, initialization and explicit training objective are not reported in the paper. The work treats one noise source at a time and does not study several label sources, their overlap, or the inference of relative reliability from demonstrations.
