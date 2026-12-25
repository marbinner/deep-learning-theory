---
type: paper
title: "Neural Mechanics: Symmetry and Broken Conservation Laws in Deep Learning Dynamics"
authors: ["Daniel Kunin", "Javier Sagastuy-Brena", "Surya Ganguli", "Daniel L. K. Yamins", "Hidenori Tanaka"]
year: 2021
venue: "International Conference on Learning Representations (ICLR 2021)"
arxiv: "2012.04728"
summary: "Shows that translation, scale and rescale symmetries of a network each give a quantity that gradient flow conserves, and derives how weight decay, momentum and a finite step size change these quantities in a model of SGD."
review: draft
---

## What it shows

- **Section 3**: if a differentiable transformation of the weights leaves the loss unchanged, the gradient is orthogonal to the direction of the transformation, whatever the data. The paper treats three families: translation (the weights before a softmax), scale (the weights before batch normalization) and rescale (the incoming and outgoing weights of a unit with a homogeneous activation such as the ReLU).
- **Theorem 1 (Section 4)**: each such symmetry that meets one further condition, which the three families do, has a quantity that gradient flow conserves. For translation it is the sum of the weights (Equation 11), for scale their squared norm (Equation 12), and for rescale the difference of the squared norms of the two groups (Equation 13).
- **Section 6, Equation 21**: in a continuous-time model of SGD with weight decay $\lambda$ and a first correction for the step size $\eta$, the squared norm of a group of weights $w$ with scale symmetry obeys $\mathrm{d} \lVert w_t \rVert^2 / \mathrm{d}t = -2 \lambda \lVert w_t \rVert^2 + \eta \lVert g_t \rVert^2$. Weight decay shrinks the norm and the finite step makes it grow. The difference of two squared norms under rescale symmetry obeys the same equation with the difference of the squared gradients, which can have either sign (Equation 20). The sum of weights with translation symmetry decays as $\exp(-\lambda t)$ whatever the step size is (Equation 18).
- **Figures 5 and 6**: the predicted curves agree with those of VGG-16 trained on Tiny ImageNet, without and with momentum.

## Limits

- The conservation laws are for gradient flow. The equations of Section 6 are for a differential equation that stands in for SGD, not for SGD itself. They leave out a term of the order $\eta \lambda^2$ (Appendix E), and the paper does not bound their error. Appendix I has the exact recursions for gradient descent with weight decay.
- Equation 21 has the full-batch gradient. Gradient noise adds a term for its variance (Appendix F).
- The equations contain the norms of the gradients along the run, which the theory does not predict.

> [!notation]
> - $g$ — the gradient of the loss, without the penalty, with respect to the group of weights.
