---
type: paper
title: "On the Optimization of Deep Networks: Implicit Acceleration by Overparameterization"
authors: [Sanjeev Arora, Nadav Cohen, Elad Hazan]
year: 2018
venue: "Proceedings of the 35th International Conference on Machine Learning (ICML 2018), PMLR 80:244-253"
arxiv: "1802.06509"
summary: "Shows that from a balanced start the product of the layers of a linear network follows an equation of its own, which depends on the depth and not on the widths, and argues that depth can speed up training."
review: draft
---

## What it shows

A linear network $f(x)=W^{(L)}\cdots W^{(1)}x$ is trained on a general loss, with or without weight decay. Let $P=W^{(L)}\cdots W^{(1)}$ be the product of its layers, and let $\nabla_P\mathcal{L}$ be the gradient of the loss without the weight decay, as a function of this product alone.

- Let the layers be balanced at the start, which means $W^{(l+1)\top}W^{(l+1)}=W^{(l)}W^{(l)\top}$ for all $l<L$. Under gradient flow with the learning rate $\eta$ and the weight decay $\lambda$ the product then obeys

$$\dot P=-\eta\lambda L\,P-\eta\sum_{l=1}^{L}\bigl(PP^\top\bigr)^{\frac{l-1}L}\,\nabla_P\mathcal{L}\,\bigl(P^\top P\bigr)^{\frac{L-l}L}$$

  (Theorem 1). The layers stay balanced. The equation contains the depth, but neither the single layers nor the hidden widths.
- So depth acts on the gradient as a linear map that makes the steps longer along the directions that are already strong in $P$ (Claim 1). With one output it scales the gradient with a power of the length of $P$, and multiplies the part of the gradient along $P$ by a further factor $L$ (Claim 2).
- With one output and more than two layers, no function of $P$ has this changed gradient as its gradient, if the gradient of the original loss is continuous near zero and does not vanish at zero. So a penalty added to the loss cannot have the same effect (Theorem 2).
- In a regression experiment with 2565 examples, depths two and three are slightly slower than a single layer for the squared loss and much faster for the fourth-power loss, with the best learning rate for each. The equation for $P$ reproduces the curves of the deep networks well, and hidden layers with one unit and with 100 units train alike (Section 8, Figures 2 and 3).

> [!notation]
> - $P$ — the product of all weight matrices, the matrix of the linear map that the network computes.

## Limits

Theorem 1 needs a start that is exactly balanced, and continuous time. The authors argue that starts close to zero and small learning rates come near to this, and test it in experiments. The paper has no general theorem that depth speeds up training. The evidence is experiments, a qualitative argument, and an approximate calculation for two examples, two layers and the fourth-power loss (Section 7 and Appendix B). For the squared loss depth did not help. Adam on a single layer was considerably faster than plain gradient descent on the deep networks. In the one test on a nonlinear network, a convolutional network on MNIST, each dense layer was replaced by a product of two matrices, and training became faster (Section 8). Networks with four and eight layers that start close to zero make no visible progress for tens of thousands of steps, which a start near the identity avoids (Section 8, Figure 5).
