---
type: paper
title: "Efficiently Modeling Long Sequences with Structured State Spaces"
authors: [Albert Gu, Karan Goel, Christopher Ré]
year: 2022
venue: "International Conference on Learning Representations (ICLR) 2022, Outstanding Paper Honorable Mention"
arxiv: "2111.00396"
summary: Introduces S4, a sequence model built on a linear state space model whose state matrix is a normal matrix plus a low-rank correction, initialized from a HiPPO matrix, with a convolution computed through a Cauchy kernel in near-linear time.
review: draft
---

## What it shows

- The HiPPO matrix of Gu et al. (2020), which lets a linear state space model memorize long histories, is not normal but has a Normal Plus Low-Rank (NPLR) representation: a unitary conjugation into a diagonal matrix minus a low-rank term of rank $1$ or $2$ for the HiPPO-LegS, LegT and LagT matrices (Theorem 1, Eq. (6)).
- With the state matrix in this diagonal-plus-low-rank form, one step of the discretized recurrence costs $O(N)$ operations (Theorem 2), and the convolution filter for a sequence of length $T$ and a state of size $N$ reduces to four Cauchy kernel multiplies at $\tilde O(N+T)$ operations and $O(N+T)$ space (Theorem 3), against the $O(N^2 T)$ operations and $O(NT)$ space of the naive computation of the layer of Gu et al. (2021) (Section 3.1).

> [!notation]
> - $N$ — the state size of the state space model: the number of entries of its state.
> - $T$ — the length of the sequence the model acts on; the source writes it `L` in bold.

- An S4 layer is parameterized by the diagonal and low-rank factors of its state matrix plus the input and output vectors — $5N$ trainable parameters for state size $N$ — and a deep model takes a number of independent copies of it, one per feature of the sequence, mixed by a position-wise linear layer, with nonlinearities between the layers (Section 3.4).

- Empirically: state-of-the-art on every task of the [[Long Range Arena]] benchmark, the first model to solve Path-X (length 16384), at 96.35% accuracy in the updated Table 2 (88% in Section 1, 88.10 in the original Table 4); 91% accuracy on pixel-sequential CIFAR-10 without augmentation, competitive with a larger ResNet18 (Section 4.3); 98.3% accuracy on raw Speech Commands of length 16000, and 96.3% at 0.5× the sampling frequency without retraining (Section 4.2, Figure 5); competitive with the best autoregressive models on CIFAR-10 density estimation at 2.85 bits per dimension and within 0.8 perplexity of a Transformer on WikiText-103 at 249M parameters, with about 60× faster autoregressive generation (Figures 7 and 8, Section 4.3); and out of 50 settings of five time-series forecasting tasks it beats the Informer model on 40, cutting the MSE by 37% on the longest weather setting (Table 3, Section 4.3).
- Ablations on pixel-sequential CIFAR-10: the gain of S4 comes primarily from the HiPPO initialization rather than the NPLR parameterization, random NPLR matrices perform poorly, and with 0.1 dropout the full method reaches 84.27% test accuracy with 100K parameters (Section 4.4).

## Limits

- Theorems 2 and 3 are about computing the recurrence or the convolution filter of one SSM, not about training the deep model end to end; the paper's own implementation uses the naive $O(NT)$ algorithm for the Cauchy kernel rather than the faster algorithms it describes (Appendix A, "Implementation").
- The core S4 module is a linear transformation of the sequence; nonlinearity enters only between its layers, and the paper compares the whole deep model to a depthwise-separable CNN with global kernels (Section 3.4).
- The paper reports that a follow-up work found that this version of S4 can sometimes suffer from numerical instabilities when the state matrix has eigenvalues in the right half-plane, corrected there by a variant of the parameterization in which the low-rank term is a product of one factor with its own conjugate transpose (Section 3.4).
- On WikiText-103 language modeling a gap to Transformers remains, within 0.8 perplexity (Section 4.3, Appendix A "Limitations").
- The paper notes that the results of its Tables 2 and the Speech Commands figure were updated after the first version, citing follow-up papers, and that the Speech Commands results use a 10-class subset SC10; it asks readers to read Appendix D.5 before citing them.