---
type: paper
title: "Tensor Programs II: Neural Tangent Kernel for Any Architecture"
authors: ["Greg Yang"]
year: 2020
venue: "arXiv preprint"
arxiv: "2006.14548"
summary: Extends the tensor programs language with matrix transposes, so that backpropagation can be expressed, and proves that the neural tangent kernel of a network of any standard architecture converges to a deterministic limit.
review: draft
---

## What it shows

- Introduces Netsor$^{\top}$, which adds the multiplication of a vector by a transposed matrix to the rules of Netsor, so that a program can express both the forward and the backward pass of a network (Definition 7.1, Appendix A).
- States the Simple GIA Check: the output layer is sampled independently and with zero mean from all other parameters and is not used in the interior of the network. The paper says that this condition implies the gradient independence assumption, that the weight matrix in backpropagation may be treated as independent of the one in the forward pass (Condition 1, Section 5).
- Proves a Master Theorem for programs that are BP-like, meaning that the gradient independence holds for them: if the weight matrices have independent Gaussian entries of variance $\sigma_W^2/n$, the input vectors are independent Gaussian draws, and every nonlinearity is polynomially bounded, then every empirical average over the width converges almost surely to its expectation under a Gaussian vector computed by the program's recursion (Theorem 7.2).
- Concludes that the neural tangent kernel of a feedforward or recurrent network of any standard architecture, whose nonlinearities have polynomially bounded weak derivatives and which satisfies the Simple GIA Check, converges almost surely over any finite set of inputs to a deterministic kernel as the widths go to infinity (Corollary 7.3).
- Gives the computation of the limit as a sum over the network's matrix multiplications of products of limiting inner products of forward and backward vectors, and works out the neural tangent kernels of a recurrent network, a convolutional network, a transformer and a batch-normalized network (Eq. (12), Section 6.2, Appendix E).

## Limits

- The paper proves the convergence of the neural tangent kernel at initialization. It does not prove that the kernel stays constant during training, and says that the generalization of the training result to any architecture is left to a later paper (Section 1, Section 8).
- The BP-like condition is necessary for the theorem as stated: the paper gives a program in which the gradient independence fails and the limit computed under it is wrong (Section 6.3, Remark 7.4).
- Architectures with layer normalization or attention need the larger language Netsor$^{\top+}$, whose master theorem is in Appendix B and is not the main theorem of the paper (Section 7, "Generalizations").
- The main theorem is stated for a program in which all dimensions are equal; the extension to layers of different widths is in Appendix C.
