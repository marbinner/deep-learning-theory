---
type: paper
title: "Robust Learning with Jacobian Regularization"
authors: [Judy Hoffman, Daniel A. Roberts, Sho Yaida]
year: 2019
venue: "arXiv preprint"
arxiv: "1908.02729"
summary: Introduces Jacobian regularization, a penalty on the squared Frobenius norm of the input-output Jacobian, with a random-projection algorithm for its gradient, and reports improved robustness to random and adversarial input perturbations.
review: draft
---

## What it shows

- Defines Jacobian regularization as the penalty on the squared Frobenius norm of the input-output Jacobian of the network at each training input, added to any supervised loss with a hyperparameter that sets its strength (Section 2.2, Eqs. (3) and (5)), and notes that for linear models the penalty reduces exactly to $L^2$ regularization that increases classification margins, while for nonlinear models it does not equate to $L^2$ regularization (Section 2.2).
- Gives an efficient algorithm for the gradient of the penalty: the squared Frobenius norm is written as the squared norm of the Jacobian times a random projection vector, averaged over projections, which converges to the true value at the rate $O(n_{\mathrm{proj}}^{-1/2})$ (Section 2.3, Eq. (7)), and reports that the difference between the exact penalty and the random-projection estimate is negligible in test accuracy and in the Jacobian norm on LeNet' models on MNIST (Figure 2).
- Reports on MNIST with a modernized LeNet-5 that the regularizer reduces the Frobenius norm of the input-output Jacobian while retaining test accuracy, on a subsample of the training data and on full training (Table 1), and that it improves accuracy on the unseen USPS domain (Table 2) (Section 3.1).
- Reports the core robustness result on MNIST with LeNet' (Section 3.2, Figure 3): under white-noise corruption of the test inputs the regularizer is the most effective of the regularizers compared, and under the projected gradient descent and Carlini-Wagner attacks the regularizer alone outperforms an adversarial-training defense, which the source implements by corrupting the training images through the fast gradient sign method; the regularizer can be combined with that defense to improve robustness further. The comparison of the four attacks — white noise, fast gradient sign, projected gradient descent and Carlini-Wagner — and the corresponding experiments on CIFAR-10 and ImageNet are in Appendices F, E and H.
- States that, to its knowledge, double backpropagation of Drucker and LeCun (1991, 1992) is the earliest attempt to penalize large derivatives with respect to the input, that Jacobian regularization as formulated in the paper was proposed by Gu and Rigazio (2014) but not implemented there because of a computational concern — the paper's random-projection algorithm resolves it — and that Sokolić et al. (2017) implemented the full penalty inefficiently, with a cost that scales linearly with the number of output classes (Section 4).

## Limits

- The robustness results are experiments on MNIST, CIFAR-10 and ImageNet with the architectures the source trains — LeNet' on MNIST, DDNet and ResNet-18 on CIFAR-10, ResNet-18 on ImageNet — measured against specific attacks at specific amplitudes; the source states no theorem that the penalty bounds the robustness of a trained network.
- The source says the penalty is combined with $L^2$ and dropout regularization in its baselines, and the comparison with adversarial training is against one implementation of it with the fast gradient sign method at amplitudes drawn from $[0, 0.01]$ (Section 3.2).
- The random-projection estimate of the squared Frobenius norm is approximate; the source reports the difference to the exact penalty as negligible in its experiments and gives the convergence rate $O(n_{\mathrm{proj}}^{-1/2})$ (Section 2.3), and an appendix derives a closed-form gradient that bypasses random projections altogether (Appendix C).
- The paper note carries no venue: the arXiv record of the identifier names no journal or proceedings, and the page carries only the comment "21 pages, 10 figures" and the submission date.