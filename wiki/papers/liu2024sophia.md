---
type: paper
title: "Sophia: A Scalable Stochastic Second-order Optimizer for Language Model Pre-training"
authors: [Hong Liu, Zhiyuan Li, David Hall, Percy Liang, Tengyu Ma]
year: 2024
venue: "International Conference on Learning Representations (ICLR 2024)"
arxiv: "2305.14342"
summary: "Introduces Sophia, a second-order optimizer that divides the moving average of the gradient by a moving average of a diagonal Hessian estimate and clips each coordinate, and reports a 2x speed-up over AdamW in pre-training GPT models."
review: draft
---

## What it shows

- Introduces [[Sophia]], which pre-conditions the moving average of the gradient by the moving average of a diagonal Hessian estimate and clips each coordinate of the update to control the worst-case step size (Algorithm 3, Section 2.2).
- Gives two estimators of the diagonal Hessian, both costing about one gradient computation: Hutchinson's unbiased estimator, which uses a Hessian-vector product, and the Gauss-Newton-Bartlett estimator, which resamples the labels and is biased for the Hessian but estimates the Gauss-Newton matrix (Section 2.3).
- Reports that on pre-training GPT-2 models of 125M, 355M and 770M parameters on OpenWebText, and GPT NeoX models of 1.5B and 6.6B parameters on the Pile, Sophia reaches the same validation loss as AdamW with about half the number of steps, total compute and wall-clock time (Section 3.3, Figures 1, 4 and 5).
- Proves a runtime bound for a deterministic version of Sophia that uses the full Hessian as the pre-conditioner, for a twice continuously differentiable, strictly convex loss whose Hessian changes by a bounded factor within a ball of some radius, and the bound does not depend on the condition number (Section 4, Theorem 4.3, under Assumptions 4.1 and 4.2).

## Limits

- The convergence analysis is for the deterministic version with the full Hessian and for convex losses; the diagonal Hessian pre-conditioner of the algorithm that is trained is not covered (Section 4).
- The experiments are pre-training runs of GPT-2 and GPT NeoX on OpenWebText and the Pile, compared with AdamW, Lion and AdaHessian (Section 3.1).
- The authors did not compare with AdamW and Lion on models larger than 6.6B parameters, for lack of resources; they evaluated only on the pre-training validation losses and four SuperGLUE subtasks, which they say is partly due to the limited model size; and they left other domains such as computer vision, reinforcement learning and multimodal tasks for lack of computation (Appendix C).
