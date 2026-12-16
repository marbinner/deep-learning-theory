---
type: paper
title: "Gradient Descent Happens in a Tiny Subspace"
authors: [Guy Gur-Ari, Daniel A. Roberts, Ethan Dyer]
year: 2018
venue: "arXiv preprint"
arxiv: "1812.04754"
summary: Reports that after a short period of training the gradient of a trained classifier lies mostly in the subspace spanned by the top Hessian eigenvectors, whose dimension is the number of classes, and that this subspace is nearly preserved.
review: draft
---

## What it shows

- Along SGD training of a fully connected network on MNIST, a convolutional network on CIFAR-10 and a ResNet-18 on CIFAR-10, the fraction of the squared norm of the gradient in the top subspace of the Hessian, spanned by the top $k$ eigenvectors for $k$ classes, rises quickly from a small value to near one (Section 2.1, Figure 1). The gradient and Hessian are evaluated on the full training set while training uses mini-batches.
- The subspace spanned by the top $k$ Hessian eigenvectors is approximately preserved over long periods of training: the overlap of the top subspace at an early step with that at a much later step remains significant after about 100 steps, while the subspace of the next $k$ eigenvectors decays quickly (Section 2.3, Figure 2). The size at which preservation peaks is about the number of classes (Appendix C).
- The overlap of the gradient with its Hessian product is close to one across fully connected and convolutional networks, a ResNet-18, different optimizers including Adam, different batch sizes and learning rates, dropout and batch normalization, random labels, regression, and zero hidden layers (Section 2.2, Table 1, Appendix D). It is also large when computed on a test set, except with randomized labels.
- A solvable toy model of softmax regression on two Gaussians with zero variance has a fixed rank-two Hessian subspace that contains the gradient (Section 3).

## Limits

- All measurements are empirical on trained networks and toy models; the paper says it cannot prove that learning happens in the top subspace and presents the toy model as illustrative rather than a definitive explanation (Sections 1, 3 and 4).
- The argument that gradient descent may happen mostly in the subspace is a local linear argument about the decrease of the loss, conditional on the linear approximation holding; the paper says it is not clear that the argument holds at late times when higher-order terms in the step size matter (Sections 1 and 3.1).
- The paper measures the gradient and overlaps with the top Hessian subspace; it does not measure the dimension of the affine span of the iterates or bound test error by that dimension.
