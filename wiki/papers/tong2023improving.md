---
type: paper
title: "Improving and generalizing flow-based generative models with minibatch optimal transport"
authors: [Alexander Tong, Kilian Fatras, Nikolay Malkin, Guillaume Huguet, Yanlei Zhang, Jarrid Rector-Brooks, Guy Wolf, Yoshua Bengio]
year: 2023
venue: "Transactions on Machine Learning Research (TMLR), 2024"
arxiv: "2302.00482"
summary: "Generalizes conditional flow matching to an arbitrary conditioning variable: the coupling of source and target points determines the path, and an optimal-transport coupling solves dynamic optimal transport as the noise vanishes."
review: draft
---

## What it shows

- The conditional flow matching objective with any conditioning variable $z$ whose conditional paths have known vector fields: the marginal vector field of the conditional vector fields generates the marginal path (Theorem 3.1), and the CFM loss has the same gradients as the intractable flow matching loss when the marginal density is positive (Theorem 3.2).
- With an independent coupling of source and target points, the marginal boundary distributions are the source and target convolved with a Gaussian of standard deviation $\sigma$ (Proposition 3.3), and no requirement on the source to be Gaussian remains.
- With the optimal-transport plan as the coupling, as $\sigma^2 \to 0$ the marginal path and vector field minimize the dynamic optimal transport problem between the two marginals (Proposition 3.4); with the entropy-regularized plan, the same holds for the Schrödinger bridge with a Brownian reference (Proposition 3.5).
- Table 1 places flow matching, rectified flow, stochastic interpolants, variance-exploding and variance-preserving diffusion paths inside the framework by their choice of $q(z)$ and conditional path.
- Experiments on single-cell dynamics, 2D and image generation, unsupervised image translation and energy-based models report that OT-CFM trains faster and infers faster than the baselines and finds better approximate solutions to the dynamic OT and Schrödinger bridge problems (Section 5), and that a minibatch OT plan with a batch size much smaller than the dataset gives good performance (Appendix D).

> [!notation]
> - $z$ — the conditioning variable: what the conditional path is conditioned on, a data sample, a pair of points, or an optimal-transport plan.
> - $q(z)$ — the distribution of the conditioning variable, whose choice fixes the method.

## Limits

- Proposition 3.4 assumes regularity of the two marginals and of the optimal-transport plan, and is a limit statement as $\sigma^2 \to 0$; at positive $\sigma$ the path is not an OT path.
- The minibatch approximation incurs an error relative to the exact OT solution; the paper recovers exact OT, and by Proposition 3.4 the exact dynamic optimal transport, only when the OT batch size equals the support size of the two endpoints (Section 3.2.3).
- The experiments use small networks on 2D and single-cell data; the image experiments are on low-resolution images.