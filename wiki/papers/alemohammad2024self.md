---
type: paper
title: "Self-Consuming Generative Models Go MAD"
authors: ["Sina Alemohammad", "Josue Casco-Rodriguez", "Lorenzo Luzi", "Ahmed Imtiaz Humayun", "Hossein Babaei", "Daniel LeJeune", "Ali Siahkoohi", "Richard G. Baraniuk"]
year: 2023
venue: "LatinX in AI at Neural Information Processing Systems Conference 2023"
arxiv: "2307.01850"
doi: "10.52591/lxai202312101"
summary: Studies three loops in which generative models are trained on their own outputs, with a sampling-bias parameter, and shows that a fully synthetic loop degrades quality and diversity over generations.
review: draft
---

## What it shows

- Names the phenomenon Model Autophagy Disorder (MAD): the progressive loss of quality (precision) and diversity (recall) of generative models trained on synthetic data from earlier generations, and introduces a sampling-bias parameter that controls how much of the true distribution the synthetic samples cover (Section 2).
- Fully synthetic loop: training exclusively on synthetic data degrades the model over generations; with sampling bias the precision can rise while the recall falls faster (Section 3). The theory is exact for a Gaussian moment estimator: the fitted mean is a Gaussian random walk that drifts from the truth, and the fitted covariance is a bounded supermartingale that converges to zero almost surely (Section 3.1).
- Synthetic augmentation loop: keeping a fixed real dataset alongside the synthetic data only slows the degradation, it does not prevent it (Section 4).
- Fresh data loop: adding fresh real data at every generation prevents the degradation; the limit of the process depends only on the amounts of real and synthetic data and not on the initial model, and there is a phase transition in the amount of synthetic data beyond which the effective sample size drops below the real one (Section 5).
- Verifies the three loops with MNIST diffusion models and StyleGAN2 on FFHQ, measuring FID, precision and recall over generations (Sections 3.2, 4 and 5).

## Limits

- The exact analysis is for a Gaussian moment estimator; the image-model results are empirical, with FID, precision and recall as measures.
- The sampling-bias parameter is a modelling choice; its relation to the error of a real generative model is not measured.