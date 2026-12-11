---
type: paper
title: "Tensor Programs I: Wide Feedforward or Recurrent Neural Networks of Any Architecture are Gaussian Processes"
authors: ["Greg Yang"]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1910.12478"
summary: Introduces the Netsor language of tensor programs and proves a master theorem that computes the Gaussian limit of any wide network whose computation the language can express.
review: draft
---

## What it shows

- Defines a Gaussian process whose output has a dimension that depends on the input, so that the outputs of a recurrent network on sequences of different lengths can be jointly Gaussian (Definition 2.1).
- Introduces Netsor, a straight-line language whose variables are asymptotically Gaussian vectors, images of them under coordinatewise nonlinearities, and random matrices, and whose rules are matrix-vector multiplication, linear combination and coordinatewise nonlinearity (Definition 4.1); a larger language, Netsor$^{+}$, lets a nonlinearity depend on parameters that are themselves functions of the program's variables (Definition 4.2).
- Proves the Netsor Master Theorem: for a program whose weight matrices have independent Gaussian entries of variance $\sigma_W^2/n$ and whose input vectors are independent Gaussian draws, every empirical average over the width of a controlled function of the program's Gaussian vectors converges almost surely to its expectation under a single Gaussian vector whose mean and covariance are computed by a recursion over the program (Theorem 5.4; Theorem F.4 for layers of different dimensions).
- Derives the limiting covariance of a program's output, and hence the kernel of the Gaussian process it converges to (Corollary 5.5), and concludes that a feedforward or recurrent network of any standard architecture converges to a Gaussian process in its finite-dimensional distributions (Corollary 5.6).
- Shows how to write multilayer perceptrons, simple and gated recurrent networks, convolutions, pooling, skip connections, batch normalization, layer normalization and attention in the language (Appendix A), and computes the kernels of a simple RNN, a GRU, a transformer and a batch-normalized ReLU network (Appendices B and D, Figure 3).
- Compares the predicted covariance with simulations: for a simple RNN of width 1000 on two sentences of GloVe embeddings, the empirical covariance concentrates around the limit with an entrywise standard deviation an order of magnitude smaller, and the relative Frobenius distance of the empirical kernel from the limit falls like $1/\sqrt{\text{width}}$ for widths from $2^5$ to $2^{13}$ (Figures 2 and 3).

## Limits

- The language has no matrix transpose, so it expresses the forward pass of a network and not its backpropagation; the paper says the neural tangent kernel of any architecture is left to the next paper in the series (Section 4, Section 7).
- Convergence is in finite-dimensional distributions only. The paper says that convergence in distribution in a topology on functions would need tightness, which it does not show (Corollary 5.6, footnote 9).
- The main text assumes that every dimension of the program is the same and tends to infinity; layers of different dimensions are treated in Appendix F (Assumption 5.1, Theorem F.4).
- The nonlinearities must be controlled, in the sense that they grow at most like an exponential of the square of the norm of their argument; for parameter-dependent nonlinearities a rank-stability assumption is added (Definitions 5.3 and C.1, Assumption C.3).
- The experiments are simulations of randomly initialized networks at finite width; the paper proves the limit and does not train the networks.
