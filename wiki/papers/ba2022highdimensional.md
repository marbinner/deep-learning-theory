---
type: paper
title: "High-dimensional Asymptotics of Feature Learning: How One Gradient Step Improves the Representation"
authors: [Jimmy Ba, Murat A. Erdogdu, Taiji Suzuki, Zhichao Wang, Denny Wu, Greg Yang]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2205.01445"
summary: Proves that after one first-layer gradient step, a Gaussian equivalent model describes the prediction risk for small step sizes, while for large step sizes the trained features can beat the kernel lower bound.
review: draft
---

## What it shows

- In the proportional regime with isotropic Gaussian inputs, a two-layer network with Gaussian initialization and a smooth centered activation, studies one or more full-batch gradient steps on the first layer of a two-layer network followed by ridge regression on the second layer over an independent sample (Section 2, Assumptions 1 and 2).
- Proves that when the first layer takes one gradient step at a learning rate of order one, with a single-index teacher and an odd activation, the first-layer gradient is almost rank one and its leading singular vector aligns with the linear component of the teacher (Proposition 2, Theorem 3).
- Proves the Gaussian equivalence property after any fixed number of first-layer gradient steps at a learning rate of order one: the prediction risk of ridge regression on the trained features agrees asymptotically with that of a Gaussian equivalent model whose features match the trained features in mean and covariance, for single-index teachers and odd activations (Theorem 5).
- Proves that the Gaussian equivalent model cannot learn the non-linear component of the target: its prediction risk is at least the squared norm of the part of the teacher orthogonal to constants and linear functions (Fact 6), so the small-step trained kernel remains in the linear regime (Section 4.1).
- Proves that after one large first-layer gradient step of order $\sqrt m$, for bounded activations and matching activation and teacher link such as erf or tanh, ridge regression on the trained features can beat that kernel lower bound and learn non-linear components of the target (Lemma 10, Theorem 11, Corollary 12).
- For small step sizes, derives the exact reduction in prediction risk from one gradient step over random features and its dependence on sample size and width (Theorem 7, Propositions 8 and 9), and validates the predictions numerically (Section 4.2 and Figure 5).

## Limits

- The results concern a two-layer network with only the first layer trained by one or a fixed finite number of gradient steps, and the second layer fitted by ridge regression on an independent sample; the source says the Gaussian equivalence property may fail when the number of first-layer steps grows with the sample size (Section 4.1 and Appendix A.1).
- The Gaussian equivalence theorem requires an odd activation and a fixed number of steps, and assumes Gaussian inputs; the source states that it expects Gaussian inputs to be replaceable by weaker orthogonality conditions but does not prove it (Section 2.2, Remark after Assumption 1).
- For the large step size, the upper bound applies to bounded activations for any activation and teacher link via the Gaussian risk `\tau^*`; the separation below the kernel lower bound is only established for specific pairs of activation and teacher link where `\tau^*` is small, and the source says in general learning a good representation likely needs more than one step (Section 4.3).
- The source writes the width as `N`; this note writes $m$, the wiki's symbol for the width.
