---
type: paper
title: "Gradient Starvation: A Learning Proclivity in Neural Networks"
authors: [Mohammad Pezeshki, Sékou-Oumar Kaba, Yoshua Bengio, Aaron Courville, Doina Precup, Guillaume Lajoie]
year: 2021
venue: "NeurIPS 2021"
arxiv: "2011.09468"
summary: "Names gradient starvation, proves in a linearized two-feature cross-entropy model that strengthening one feature reduces the learned response to a weaker coupled feature, and studies spectral decoupling."
review: draft
---

## What it shows

- Defines gradient starvation: feature $i$ starves the gradient for feature $j$ when the response to feature $j$ at the training optimum decreases as the squared strength of feature $i$ increases, $\mathrm{d}z_j^\star/\mathrm{d}(s_i^2)<0$ (Definitions 1 and 2, Section 3.1).
- Proves that in a neural network in the linear (NTK) regime trained with ridge-regularized cross-entropy on a binary task with two coupled features of strengths $s_1^2>s_2^2$, the response to the weaker feature satisfies $\mathrm{d}z_2^\star/\mathrm{d}s_1^2<0$, so the stronger feature starves the weaker one (Theorem 2, Section 3.3). See [[A stronger feature starves the response to a weaker feature under cross-entropy]].
- Gives a two-dimensional example in which making the data linearly separable lets a two-layer ReLU network fit confidently along the horizontal axis and ignore the vertical axis, and reports that longer training, weight decay, dropout, batch normalization, Adam and changes of architecture or coordinates do not recover the curved boundary without spectral decoupling (Section 2 and Appendix B).
- Proposes spectral decoupling, an $\ell_2$ penalty on the logits, and proves that it cancels the feature-coupling matrix in the dual dynamics so that the dual coordinates evolve independently (Section 3.4, Eq. 18).

## Limits

- The theoretical results linearize the network in the neural tangent kernel regime, treat binary classification and reduce the interaction to two features; the authors say the same rationale extends pairwise to higher dimensions but do not prove the general case.
- The theorem characterizes the response at the training optimum of the regularized loss, not the finite-time trajectory, and the paper's real-world experiments illustrate consequences and mitigations rather than prove them for arbitrary networks.

> [!notation]
> - $z_j^\star$ — the model's response to feature $j$ at the training optimum.
> - $s_i$ — the strength of feature $i$.
