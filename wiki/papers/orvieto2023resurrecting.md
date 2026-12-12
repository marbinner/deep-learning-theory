---
type: paper
title: "Resurrecting Recurrent Neural Networks for Long Sequences"
authors: ["Antonio Orvieto", "Samuel L Smith", "Albert Gu", "Anushan Fernando", "Caglar Gulcehre", "Razvan Pascanu", "Soham De"]
year: 2023
venue: "International Conference on Machine Learning (ICML) 2023, PMLR 202:26670-26698"
arxiv: "2303.06349"
summary: A deep RNN with a linear complex diagonal recurrence, a stable exponential parameterization, ring-initialized eigenvalues and a learned input scale — the Linear Recurrent Unit — reaches accuracy close to deep state-space models on LRA.
review: draft
---

## What it shows

- A deep architecture of recurrent blocks interleaved with nonlinear position-wise (MLP/GLU) blocks and normalization, where the recurrence is the [[Recurrent network (definition)|linear RNN]] `x_k = A x_{k-1} + B u_k`, `y_k = C x_k + D u_k` (Section 2.1, Eq. (1)).
- Replacing the nonlinearity of a vanilla RNN layer by the identity improves test accuracy on most of the tasks it reports (Section 3.1, Table 1: sCIFAR 72.2 vs 69.9, ListOps 50.4 vs 43.9, Text 89.1 vs 87.2, Retrieval 89.1 vs 88.9, tanh against ReLU and tanh).
- A dense linear RNN can be rewritten as a complex diagonal recurrence without changing the features at initialization: the empirical spectral measure of a Glorot-initialized real Gaussian matrix converges to the uniform measure on the unit disk (Theorem 1, the strong circular law), and each diagonal entry initialized uniformly on the ring between the radii `r_min` and `r_max` is drawn by a closed-form change of variables (Lemma 2); the diagonal form also allows a parallel-scan unrolling that makes training as fast as deep SSMs (Section 3.2, Table 2, Table 4).
- Parameterizing the diagonal entries as `zeta_j = exp(-exp(nu_j^log) + i theta_j)` enforces `|zeta_j| <= 1` during training and takes Pathfinder above 93%; with the initialization on a ring closer to the unit circle, performance without stability degrades past `r_max` = 0.9 and improves up to `r_max` = 0.99 with it (Section 3.3, Table 2, Table 5).
- With the eigenvalues near the unit circle the squared norm of the state converges to `(1/(r_max^2 - r_min^2)) log((1 - r_min^2)/(1 - r_max^2))` times the squared norm of the input projection, which blows up as the ring approaches the unit circle; a learned per-coordinate scale on the input, initialized at `sqrt(1 - |zeta_i|^2)`, removes the blow-up (Section 3.4, Proposition 3, Eq. (7) in the arXiv version, Eq. (6) in the published one).
- The full model, the Linear Recurrent Unit (LRU), reaches 94.2% on Path-X with the eigenvalue phase restricted to a thin slice around 0, and reaches accuracy close to S4, S4D and S5 on all six tasks of the [[Long Range Arena]] benchmark; the source reports that, to its knowledge, uniform initialization on a slice of the unit disk with the proper normalization is the first shown to solve Path-X (Section 3.4, Table 3).
- Of the features of diagonal state-space models, the paper attributes their performance to the linear recurrence, the complex diagonal exponential parameterization, and the normalization and initialization that discretization induces; parameter sharing through the step size `Delta` and the continuous-time interpretation do not necessarily contribute to performance, and the source adds that HiPPO theory "should not be thought of as the main source of S4 success" (Section 4).
- In an appendix argument, a stack of linear RNN layers interleaved with nonlinear position-wise blocks can approximate nonlinear transition maps: a ReLU convolves the Fourier transform of the signal with a kernel that moves information to higher frequencies (Proposition 4), and Koopman operator theory linearizes a regular nonlinear system under a high-dimensional nonlinear lift of the state (Section E.1); on a toy task of learning one convolution kernel, a single-layer linear RNN trains faster with Adam than the tanh variant (Section E.2).

## Limits

- The claims about expressivity of deep linear stacks (Section E.1) are arguments and a numerical check of the gain formula (Figure 9), not theorems about trained networks; the paper's own results on the tasks are empirical.
- The models are trained on the six tasks of the [[Long Range Arena]]; language modelling, forecasting and pretraining over large raw corpora are left to future work (Gupta et al., Section 5, whose own evaluation also includes Speech Commands).
- Learning the diagonal model in real plus imaginary parts was observed to be less stable than learning the dense model in some experiments (Section 3.3); the stability of training depends on the exponential parameterization and the normalization, which the paper's own ablations vary.
- The initialization of the phase to a thin slice around 0 was found necessary only for Path-X, and the optimal values of the phase range were not explored for the other tasks (Section 3.4).