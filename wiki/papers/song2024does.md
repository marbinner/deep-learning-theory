---
type: paper
title: "Does SGD really happen in tiny subspaces?"
authors: [Minhak Song, Kwangjun Ahn, Chulhee Yun]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2405.16002"
summary: Shows empirically that projecting SGD updates onto the dominant Hessian subspace stops training while projecting them onto the complementary bulk subspace is as effective as SGD, and traces the alignment to stochastic noise.
review: draft
---

## What it shows

- On an MLP trained on MNIST-5k, a CNN on CIFAR10-5k and a Transformer on SST2-1k, gradients align with the top-$k$ dominant Hessian subspace, yet projecting the SGD update onto that subspace (Dom-SGD) fails to further decrease the training loss and can slowly increase it, while projecting onto the orthogonal bulk subspace (Bulk-SGD) is as effective as SGD despite discarding the majority of the update (Section 3, Figure 1). The switching happens well before the end of training, at training accuracies around 53% for the CNN and 69% for the Transformer (Remark 1).
- In the gradient-flow regime the alignment with the dominant subspace is caused by the stochastic noise of SGD and an ill-conditioned valley: switching from SGD to full-batch GD makes the alignment disappear, switching back makes it return, and smaller batch sizes or injected Gaussian noise increase it (Section 4, Figures 4, 5, 7, 24 and 25). Full-batch GD in that regime does not align with the dominant subspace (Appendix D.1).
- The same pattern of update alignment with the dominant subspace whose projection does not decrease the loss appears for GD at the edge of stability, for sharpness-aware minimization, and for momentum and Adam updates, which partially align and whose projection onto the dominant subspace also stops training (Sections 5 and 6, Figures 9-11, 35 and 36). Momentum and adaptive optimizers amplify the effective learning rate in the bulk subspace (Section 6, Table 1, and Section F.2, Tables 2-3).
- In a two-dimensional ill-conditioned quadratic, SGD iterates remain near the flat axis, and a small stochastic departure off that axis makes the gradient point nearly along the steep eigenvector; the paper uses this to say that the dominant Hessian subspace differs from the subspace spanned by the principal components of the SGD iterates (Sections 4.2 and Appendix A, Figure 6).
- Preliminary experiments on the full MNIST dataset with an MLP and SGD at learning rate 0.01 report that test accuracy follows the training loss: Bulk-SGD generalizes as well as SGD while Dom-SGD fails to generalize well (Appendix H, Figure 45).

## Limits

- The findings on training loss are empirical observations on the three main architectures and datasets and additional standard architectures; the paper does not prove the explanation based on an ill-conditioned valley beyond the toy quadratic (Sections 4.3 and 7).
- The test-accuracy comparison is reported as preliminary on one dataset and architecture, and the paper says more systematic experiments are needed and leaves the generalization implications as future work (Appendix H).
- The paper's switches use runs that start in SGD and then project updates; it does not report a method that starts from scratch in the dominant subspace.
