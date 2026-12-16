---
type: paper
title: "When Does Scale-Invariant Optimization Become Unstable? An Exact Schedule Law with Weight Decay"
authors: [Hasan Amin, Wei-Kai Chang, Rajiv Khanna]
year: 2026
venue: "arXiv preprint arXiv:2609.09116"
arxiv: "2609.09116"
summary: Derives an exact per-step law for the effective step size of a scale-invariant block under weight decay and an arbitrary learning-rate schedule, and shows the constant-schedule balance point of a solved model is unstable.
review: draft
---

## What it shows

- For a positively scale-invariant parameter block trained by stochastic gradient descent with coupled weight decay, the effective directional step size obeys an exact per-step recurrence in which a schedule factor, carried by the learning-rate and decay schedules, competes with a geometric self-quenching term carried by the norm growth (Theorem 2.1). The identity is purely algebraic and holds under arbitrary schedules and stochasticity; it separates the dynamics into schedule forcing and self-quenching, and yields a sharp boundary: when the schedule factor is at most one the step size contracts unconditionally, and above one it contracts exactly when the step times the rescaled gradient norm is at least the square root of the schedule factor minus one (Theorem 2.1, Proposition 2.2).
- On a normalized linear regression model with a realizable target, the dynamics reduce to the sphere and carry a schedule-dependent finite-horizon certificate whose floor depends on the schedule through the products of the decay factors and the learning rates (Theorem 3.1, Theorem 3.2). With constant decay the radius stabilizes and the certificate saturates at a positive floor, where the instability arises (Remark 3.3).
- For isotropic data and a constant schedule the dynamics collapse to an exact two-dimensional map (Theorem 3.4) with a unique nontrivial fixed point that lies on the switching surface, and an exact period-two orbit (Proposition 3.5). The fixed point is an unstable spiral source for every decay factor in the open unit interval: its Jacobian has eigenvalues of modulus greater than one, so constant learning rate with weight decay cannot stably maintain an interior equilibrium and produces persistent recurrence (Proposition 3.6).
- Decaying schedules push the schedule factor below one, placing the system in a contraction-dominated regime where the effective step size decreases monotonically and the instability is suppressed in the model (Section 3.1, Interpretation). The law extends beyond SGD through a homogeneous-optimizer template, which the source reads as a structural dichotomy in self-quenching strength explaining weaker stabilization by adaptive methods (Section 4).
- The predicted law is reported to hold with high precision across dynamical systems and neural networks (an MLP on MNIST, a CNN on CIFAR-10, and GPT-2 on wikiText and OpenWebText), with performance peaking sharply at the predicted boundary (Abstract, Section 5).

## Limits

- The exact law is per-block and exact as algebra; the long-run behaviour conclusions come from the solved normalized-linear model, whose isotropic reduction is exact only for the identity covariance and a constant schedule (Section 3).
- The instability result is about the model's two-dimensional map, not about trained networks; the source's Interpretation claims the recurrent dynamics observed in trained networks arise from this discrete-time geometry, but its Limitations do not extend the proof to anisotropic covariance or general deep networks.
- The stochastic extension characterizes noise accumulation through the signed drift margin but leaves its size to the experiment (Theorem 2.3, Section 2.2).
- The paper is an arXiv preprint, first version September 2026; its experiments are small-scale by the standard of the largest training runs.