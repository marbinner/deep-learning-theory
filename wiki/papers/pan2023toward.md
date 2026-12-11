---
type: paper
title: "Toward Understanding Why Adam Converges Faster Than SGD for Transformers"
authors: [Yan Pan, Yuanzhi Li]
year: 2023
venue: arXiv preprint
arxiv: "2306.00204"
summary: Defines the directional sharpness of an update step, measures it much larger for SGD than for adaptive methods on transformer training, and attributes this to a few coordinates with large gradient and large curvature.
review: draft
---

## What it shows

- The change of the training loss over a step is the sum of a first-order term, the gradient correlation, and half the directional sharpness, the curvature of the loss along the update direction times the squared length of the step; a large directional sharpness forces a small step size (Section 3.1, Equation 1).
- In training a T5 model on machine translation and a GPT-Neo model on Python code, the directional sharpness of the SGD momentum update is much larger than that of Adam, Adafactor, [[Lion]] and signSGD, measured under the same local geometry with pseudo-updates for the momentum; the paper reports ratios to SGD of 0.029 for Adam and $6.9 \times 10^{-6}$ for Adafactor, and a reduction by a factor of about 16 for SGD with the top 10% of coordinates clipped (Sections 3.2 and 4, Table 1, Figures 2 to 4).
- The gradient coordinates of SGD on these transformers are very unevenly distributed, with half of the coordinates between $10^{-12}$ and $10^{-6}$ and a small fraction between $10^{-4}$ and $10^{-2}$; the paper attributes the high directional sharpness of SGD to this small fraction and to a positive correlation between the coordinates of the gradient and of the Hessian (Section 3.2, Section 4.2).
- Clipping the largest gradient coordinates at every step lowers the directional sharpness — not by reducing the norm of the update, whose norm the measurement already divides out, but by improving the flatness of the direction — and speeds up the convergence of the algorithms the source trains with clipping: SGD, Adam, Adafactor and normalized SGD on machine translation, and Adam and Adafactor on the autoregressive task (Section 4, Figures 5 and 6, Table 3).
- An informal theorem for an $L$-smooth non-convex objective states that if removing a small fraction of the coordinates leaves a Hessian of spectral norm at most some $\ell$ far below $L$, clipped SGD with the optimal step size reduces the loss more than SGD with a step size of at most $2/L$ (Theorem 1); the formal version in Appendix A (Theorem 2) also assumes that the gradient is not too imbalanced and is large relative to the clipping threshold.

## Limits

- The measurement is of the loss landscape in the update direction at points of a training run, and the paper argues from it to the speed of convergence; it does not prove that a lower directional sharpness implies a faster global rate for these models.
- The tasks are one machine-translation model and one code model, both small, and the paper reports that on ResNet image classification the directional sharpness of adaptive methods can be worse than that of SGD, so the finding is tied to the transformer setting it measures.
- The positive correlation between the coordinates of the gradient and of the Hessian is stated as a conjecture, supported by the measured landscapes and by a Gauss-Newton approximation of the Hessian (Section 4.2, Appendix D).
- The theorem is a local statement about one step and about the worst case over functions that satisfy the coordinate-wise smoothness condition; its formal version also assumes that the gradient is not too imbalanced and is large relative to the clipping threshold. It does not give a convergence rate for Adam.
- [[sreckovic2025batch]] reports that carefully tuned SGD at a small batch size matches Adam. This paper measures the directional sharpness at the batch sizes it uses and does not measure at small batch sizes, so — the wiki's reading, not a statement of either paper — the sharpness gap it measures is not by itself a statement about every batch size.