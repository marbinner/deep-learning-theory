---
type: paper
title: "Understanding Warmup-Stable-Decay Learning Rates: A River Valley Loss Landscape Perspective"
authors: [Kaiyue Wen, Zhiyuan Li, Jason Wang, David Hall, Percy Liang, Tengyu Ma]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2410.05192"
doi:
summary: A river valley loss landscape model under which a sustained high learning rate makes faster progress along the river and a final decay lowers the oscillation loss, explaining the warmup-stable-decay schedule.
review: draft
---

> [!notation]
> - $\gamma$ — the curvature of the loss across the hillsides, the eigengap constant of Assumption 2.3.
> - $\kappa$ — a small dimensionless constant measuring how slowly the river spins (Assumption 2.4).
> - $\Delta$ — the scale of the deviation from the river over which the theorems hold.
> - $T$ — the continuous-time variable of the flow dynamics; $T_{\mathrm{converge}}$ and $T_{\mathrm{max}}$ its convergence and horizon times.
> - $\varepsilon$ — the relative time-alignment error of the theorems, a multiple of $\kappa$.

## What it shows

- It defines a **river valley landscape** (Definition 3.1): a loss whose gradient at every point of a one-dimensional manifold (the river) is along the minimal-eigenvector direction of the Hessian, with a steep eigengap around it, plus a slow-spinning condition on the river; the quadratic loss $\gamma x_1^2/2 - x_2$ with the river the line $x_2 = 0$ is an example.
- **Theorem 3.2**: gradient flow on such a loss converges to a $2\kappa\Delta/\gamma$-neighbourhood of the river in time $T_{\mathrm{converge}}$ and then tracks a reference flow constrained to the river, at a pace $(1 \pm \varepsilon)$ in continuous time with $\varepsilon = 30\kappa$.
- **Theorem 3.3**: discrete gradient descent started on the river, with learning rate $\eta < \gamma / (2\gamma_{\max}^2)$, stays within $10\kappa\Delta/\gamma$ of the river and advances at pace $\eta k$ up to a time-alignment error $30\kappa + 4\eta\gamma_{\mathrm{flat}}$.
- **Theorem 3.4**: under stochastic gradient descent with constant rate $\eta$ on a river valley loss satisfying Assumptions 3 and 4, the expected loss of the iterate exceeds the loss along the reference flow by the hill term $(d-1)\eta\sigma^2/2$ — with $\sigma$ the scale of the Gaussian gradient noise of Equation 4, whose covariance `sigma^2 (I_d - v_d v_d^T)` has no component along the river — linear in the learning rate, plus an error $\varepsilon_L$ of higher order.
- **Theorem 3.5**: under the decaying schedule of Equation 5, which starts at the step `k_s` = $\lceil T/\eta \rceil$ and decays from there to $1.1$ times `k_s`, over a stretch a tenth as long as `k_s`, the hill term falls linearly with the decaying rate, and the iterates keep making river progress equal to the sum of the rates over the decay.
- On this picture the two properties that make warmup-stable-decay effective are a sustained high learning rate, which makes faster progress along the river at the cost of more oscillation, and a final decay, which removes the oscillation and reveals the progress (Section 2); the paper also verifies the picture on a bigram toy model and proposes WSD-S, which resumes training from a mid-decay checkpoint at a high constant rate.

## Limits

- All the theorems assume the loss is a river valley landscape; the paper presents the picture as a hypothesis verified on a bigram toy model and by empirical predictions, not as a property proved of real language-model losses (Sections 3.6, 4).
- The theory is one-dimensional in the river (Assumption 1); the extension to a $k$-dimensional river is left to future work, and the bound of Theorem 3.3 on the learning rate could likely be improved (Section 3.5).
- The theorems are for gradient flow and for [[Stochastic gradient descent (definition)|SGD]]; the experiments of the paper are language-model pretraining with the [[Adam]] and [[AdamW]] optimizers.
- The title above is the one the arXiv record and the paper text carry; the ICLR 2025 proceedings list the paper under the same title with `View` in place of `Perspective`, at <https://proceedings.iclr.cc/paper/2025/hash/6a1fe80a9e2dcda0b3e5fd0fd87eb097-Abstract-Conference.html>.