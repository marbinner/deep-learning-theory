---
type: paper
title: "Task Arithmetic in the Tangent Space: Improved Editing of Pre-Trained Models"
authors: [Guillermo Ortiz-Jimenez, Alessandro Favero, Pascal Frossard]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2305.12827"
review: draft
summary: Shows that task arithmetic works through weight disentanglement, not through a linear fine-tuning regime, and that fine-tuning in the tangent space of the pre-trained weights strengthens it.
---

## What it shows

- Formalizes task arithmetic as a property: a model satisfies it when adding a task vector changes the model's output only inside the support of that task, outside which the output is the pre-trained one (Property 1, Equation (1)).
- Shows on CLIP vision transformers that fine-tuning does not happen in a linear regime: the post-hoc linearization of a fine-tuned model loses much of its single-task accuracy (Figure 2), and applying non-linearly fine-tuned task vectors to the linearized model loses much of the multi-task accuracy of task addition (Table 1), so the NTK linear regime cannot explain task arithmetic.
- Introduces **weight disentanglement** as the property that does: the model's output decomposes into components, each governed by one task vector and vanishing outside that task's support (Property 3, Equation (4)). It measures a disentanglement error and reports that it is small near the pre-trained weights and grows as the scaling grows (Figure 3); the paper explains the success of task arithmetic in a small neighborhood of the pre-trained weights by this, and cites that task arithmetic is more effective with small learning rates and few training steps.
- Reports that fine-tuning the linearized model itself, in the tangent space, amplifies weight disentanglement and improves task arithmetic over non-linear fine-tuning: up to 5.8 points more accuracy on task addition and up to 13.1 points less on task negation at a matched control accuracy, with the advantage larger for the smaller ViT (Section 5, Tables 1 and 2).
- Gives a sufficient condition on a kernel for the task arithmetic property, in terms of eigenfunctions localized on each task's support (Proposition 1), and reports that the eigenfunctions the CLIP predictor uses for a task carry most of their local energy on that task's data (Figure 6).
- Reports that task arithmetic fails on randomly initialized ViTs — adding task vectors from fine-tuning a random initialization leaves multi-task accuracy near chance (Table 3) — and concludes that weight disentanglement is acquired during pre-training.

## Limits

The study is on contrastively pre-trained CLIP vision transformers, with the eight classification tasks of Ilharco et al.; text transformers and convolutional networks are mentioned but the quantitative study is vision-language (Sections 1 and 6.2). The claims that weight disentanglement is the necessary condition and that it emerges from pre-training rest on measurements of the disentanglement error and on the random-initialization experiment, not on proofs; Proposition 1 is a sufficient condition for kernels. The bound on the advantage of linearized fine-tuning is empirical, and the paper reports the advantage shrinking as the model grows.
