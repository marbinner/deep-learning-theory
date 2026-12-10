---
type: paper
title: "On Memorization in Diffusion Models"
authors: [Xiangming Gu, Chao Du, Tianyu Pang, Chongxuan Li, Min Lin, Ye Wang]
year: 2025
venue: "Transactions on Machine Learning Research (TMLR), 2025"
arxiv: "2310.02664"
summary: "Derives the closed-form optimum of denoising score matching, which reproduces the training set, and measures how data, model and training factors change the largest training-set size at which a diffusion model still memorizes."
review: draft
---

## What it shows

- With a score model of sufficient capacity, the minimizer of the denoising score matching objective is the score of the noised empirical distribution, a mixture of Gaussians centred at the scaled training points, and the reverse process of that score reproduces training samples (Section 1, Eq. (2), Appendix A.1).
- On CIFAR-10, an EDM model has a memorization ratio of zero at $|\mathcal{D}| = 50{,}000$ throughout training, while it exceeds $90\%$ at $|\mathcal{D}| = 1{,}000$ after 40,000 epochs (Section 2, Figure 1).
- The memorization ratio falls as the training set grows and rises with the number of training epochs; at $|\mathcal{D}| = 5{,}000$ the model still does not replicate a large part of the set after 40,000 epochs (Section 2).
- Model width, time embedding, skip connections and conditioning all change memorization: conditioning on a unique class label for each training image raises the memorization ratio of a model trained on the full 50,000 CIFAR-10 images above $65\%$, against zero without conditioning (Sections 4 and 6).

## Limits

- The closed-form optimum is a statement about the minimizer, not about a trained network: the objective is non-convex in the parameters, and the paper says reaching the optimum needs sufficient capacity and is not guaranteed (Appendix A.1).
- The measurements are on CIFAR-10, FFHQ and Imagenette, with EDM, DDPM++/NCSN++ and fine-tuned Stable Diffusion; the paper reports no theorem that predicts the memorization ratio of a trained model.
- The memorization ratio depends on a nearest-neighbour criterion with a threshold of $1/3$, taken from Yoon et al. (2023); the paper reports an alternative criterion in Appendix F and says the trends agree.
- The paper measures the ratio at the point of highest memorization during training, not at a fixed training time.
