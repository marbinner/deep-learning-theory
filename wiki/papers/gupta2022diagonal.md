---
type: paper
title: "Diagonal State Spaces are as Effective as Structured State Spaces"
authors: ["Ankit Gupta", "Albert Gu", "Jonathan Berant"]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS) 2022"
arxiv: "2203.14343"
summary: "Every well-behaved state-space kernel is the kernel of a fully diagonal state space (Proposition 1), and the resulting DSS models match S4 on Long Range Arena and raw Speech Commands with eigenvalues initialized from the HiPPO matrix."
review: draft
---

## What it shows

- The kernel of a discretized state space is a convolution of the input with the kernel `K_j = C_bar A_bar^j B_bar` over the sequence length, and one output is computed by that convolution in `O(L log L)` time by FFT (Section 2, Eqs. (3) to (6)).
- Every state space whose state matrix is diagonalizable over the complex numbers with nonzero eigenvalues `lambda_i` satisfying `exp(L lambda_i Delta) != 1` has the same kernel as a diagonal state space: the kernel factors through the elementwise exponential of the matrix `P` with `P_{i,k} = lambda_i k Delta`, so two output vectors realize it, one with the entries `Lambda^{-1} (exp(Lambda Delta) - I)` and one with a row softmax (Proposition 1). The paper notes that the norms of the parameters of the resulting diagonal state space can be much larger than those of the original one, as for the HiPPO matrix.
- Two variants keep the kernel computation stable: DSSexp restricts the real parts of the eigenvalues to be negative, and DSSsoftmax normalizes each row of the elementwise exponential of `P` by its sum, which is well defined for every eigenvalue (Section 3.1). Each has a recurrent view, one scalar recurrence per coordinate (Section 3.4).
- The DSS layer keeps the skeleton of S4 — a convolution per feature, a residual connection, a GELU and a position-wise linear projection — and initializes the eigenvalues of `Lambda` from the eigenvalues with positive imaginary part of the normal part of the normal-plus-low-rank form of the HiPPO matrix, an initialization the paper calls Skew-Hippo (Section 3.3).
- Empirically, DSS matches S4 on the [[Long Range Arena]] tasks (`81.88` against `80.21` averaged over the six tasks for DSSsoftmax, and `81.18` for DSSexp), with DSSsoftmax keeping a `20` point lead over the best Transformer variant on LRA (`81.88` against `61.41`), and on raw Speech Commands of length `16000` (`98.2` for DSSexp against `98.1` for S4; DSSsoftmax is `97.7`) (Section 4, Tables 1 and 2).
- Ablations: initializing `Lambda` randomly instead of from Skew-Hippo degrades performance on most tasks and fails Path-X; truncating the kernel to length `128` degrades performance on most tasks, so part of the advantage of state-space models comes from long-range dependencies; the trained kernels of the Image and Speech Commands tasks are mostly local while those of Path-X are long-range (Section 4.1, Table 3); the real parts of the trained eigenvalues can become positive during training (Section 4.2, Figure 3).

## Limits

- The evaluation is on sequence-level classification tasks; token-level generation tasks such as language modelling and forecasting, and pretraining over large raw corpora, are left to future work (Section 5).
- The initialization and the learning rates of `Lambda_re`, `Lambda_im` and `Delta_log` play an important role in performance and convergence, and the paper leaves an in-depth analysis of this to future work (Section 5).
- DSSexp restricts the learned eigenvalues to the left half-plane, and whether that restriction hurts some tasks is not known (Section 3.1).
- The expressive-equivalence result is about kernels: it says a diagonal state space computes the same input-output map, not that it can be found by training with controlled parameter norms, and the paper notes the parameter norms can be much larger (Section 3.1, footnote after Proposition 1).