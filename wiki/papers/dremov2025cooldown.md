---
type: paper
title: "Training Dynamics of the Cooldown Stage in Warmup-Stable-Decay Learning Rate Scheduler"
authors: [Aleksandr Dremov, Alexander Hägele, Atli Kosson, Martin Jaggi]
year: 2025
venue: "Transactions on Machine Learning Research (TMLR) 2025"
arxiv: "2508.01483"
doi:
summary: A controlled study of the cooldown stage of the warmup-stable-decay schedule, showing that cooldown shapes differ by a bias-variance trade-off and that the visualised landscapes support the river valley perspective.
review: draft
---

## What it shows

- Cooldown shapes matter: validation perplexity closely follows the shape of the learning-rate decay, and the shapes reach different final values (Section 4, Figure 4).
- Across data permutations the validation loss of a cooldown run decomposes into a bias and a variance term (Equation 1), and the two trade off against each other: high-variance shapes explore the loss surface, low-variance shapes exploit the current basin. The lowered-linear shape with parameter $0.7$ and the sqrt shape occupy the optimal position, minimising bias plus variance; there is nothing special about the sqrt shape, which is one of the shapes achieving the trade-off (Section 4.1, Figures 6 and 7). The same picture reproduces for a smaller model on a different dataset (Appendix D).
- The performance spread over cooldown shapes is comparable to the spread from tuning [[AdamW]] hyperparameters during cooldown; higher values of AdamW's second-moment decay rate (written `$\beta_2$` in the paper) during cooldown consistently improve perplexity, and raising the batch size during cooldown without adjusting the AdamW token half-life improves it substantially (Section 6, Figures 10a and 10b).
- Visualisations of the loss landscape during cooldown show a river valley along the global optimization direction at the beginning of the cooldown stage, less pronounced in the middle and only the final basin at the end, which the authors read as empirical support for the river valley perspective of [[wen2024river]] (Section 7, Figures 12 and 30).

## Limits

- The study is empirical, on a single 210M-parameter decoder-only [[Transformers|transformer]] trained on a subset of [[SlimPajama]] with [[AdamW]] (Section 3); the pre-cooldown model is fixed at 26,400 iterations (2.7B tokens) and cooldown runs are 33,000 steps (3.4B tokens), so the findings are for that setup, with one smaller model and another dataset as a check (Appendix D).
- During the cooldown the rate is always reduced to zero and the cooldown length is 20% of training, the fraction Hägele et al. (2024) found effective; the paper does not test other cooldown lengths or endings.
- The bias-variance decomposition is an interpretation of the measured permutations, not a theorem, and the river valley visualisations are qualitative support for the picture of [[wen2024river]], not a proof for these models.