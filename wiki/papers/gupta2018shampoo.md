---
type: paper
title: "Shampoo: Preconditioned Stochastic Tensor Optimization"
authors: [Vineet Gupta, Tomer Koren, Yoram Singer]
year: 2018
venue: "Proceedings of the 35th International Conference on Machine Learning, PMLR 80:1842-1850"
arxiv: "1802.09568"
summary: Introduces Shampoo, a structure-aware preconditioner that keeps one matrix per dimension of each parameter tensor and multiplies each mode of the gradient by the power -1/(2k) of its matrix, -1/4 on each side for a matrix.
review: draft
---

## What it shows

- Defines [[Shampoo]] for the matrix case: it keeps the two matrices of accumulated second moments of the gradient from the left and from the right and updates the parameters by a step scaled by the quarter power of each on either side of the gradient (Algorithm 1, Section 1.1).
- Extends it to tensors of arbitrary order, keeping one preconditioning matrix per dimension of a parameter tensor and multiplying each mode of the gradient by the $(-1/2k)$-th power of its matrix (Algorithm 2, Section 4.2).
- Interprets the update as a step of full-matrix preconditioning in which the preconditioner is the Kronecker product of the two quarter powers, so that the flattened gradient is never formed (Section 1.1, Section 3).
- Proves a regret bound against any comparator, $\sqrt{2r}D$ times the product of the traces of the powers of the preconditioners — quarter powers in the matrix case, $1/(2k)$-th powers in the tensor case — for gradients whose matricizations all have rank at most $r$ (Theorem 7, matrix case; Theorem 10, tensor case).
- Reports that in its experiments on CIFAR-10/100 and the LM1B language-modeling benchmark, against SGD, Adam and AdaGrad with the learning rate tuned for each algorithm, Shampoo is capable of converging considerably faster than commonly used optimizers, while its runtime per step is comparable to that of simple gradient methods (Abstract, Section 6, Table 1).

> [!notation]
> - $T$ — the number of steps of the run.
> - $r$ — the bound on the rank of the matricizations of the gradients.
> - $D$ — the bound on the distance of the iterates from the comparator.

## Limits

- The convergence guarantees are for convex losses, stated in the online convex optimization framework; the experiments are on deep networks, where no guarantee is proved.
- The preconditioner is block-diagonal over the tensors of the model: correlations between parameters in different tensors are ignored entirely (Section 5).
- The diagonal variant of Appendix A, which the implementation activates for any dimension too large to store its preconditioner or compute its SVD (in the experiments, for dimensions above about 1200), has its own regret bound with the entrywise sup-norm of the comparator gap (Theorem 13).
- The regret bounds need the gradients to have bounded rank; the bound grows with the product of the traces of the powers of the accumulated second moments — quarter powers in the matrix case, each $O(T^{1/4})$ in the paper's example of 1-Lipschitz losses, and $1/(2k)$-th powers in the tensor case, each $O(T^{1/(2k)})$ under standard assumptions (Theorems 7 and 10).