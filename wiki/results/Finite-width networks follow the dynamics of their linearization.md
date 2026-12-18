---
type: result
summary: For fully connected, convolutional and wide residual networks, the observed training trajectories of outputs and weights agree with the closed-form dynamics of the network's first-order Taylor expansion at initialization.
rigor: empirical
provenance: published
source: "[[lee2019wide]]"
locator: "Section 3, Figures 3, 4, S3 and S5, and Appendix A, Figure S2"
frameworks: ["[[Neural tangent kernel]]"]
about: ["[[Predicting the learned function from early training]]"]
review: draft
---

The first-order Taylor expansion of a network around its initialization has closed-form dynamics under gradient flow on the squared loss. In the runs below the training outputs of the network and of its linearization are compared:

- A fully connected ReLU network with 5 hidden layers of width 2048, trained by full-batch gradient descent with learning rate 0.01 on a binary CIFAR-10 task with 256 examples, follows the analytic dynamics of its linearization closely, in its outputs and in individual weights (Figure 3).
- A tanh convolutional network with 3 hidden layers of channel width 512, trained by full-batch gradient descent with a momentum optimizer on a binary CIFAR task with 128 examples and an MSE loss (Figure S2), and a wide residual network with constant channel width 1024 trained by SGD with momentum on batches of 8 over all 50,000 CIFAR-10 examples with an MSE loss (Figure 4), each agree with their linearization. The paper says of Figures S2 and S3 that the linearized model is trained directly by the same optimizer as the network rather than by the closed-form dynamics, and of Figure 4 that both models are trained directly; the analytic-dynamics comparison of Equation (8) and (9) with the trained network is reported for Figures 3 and 4 (see also S2, S3), and the paper does not say which of the two Figure 4 shows.
- The discrepancy between the two models falls as the width grows and grows with the size of the dataset (Figure S5).

```quote
In this section, we provide empirical support showing that the training dynamics of wide neural networks are well captured by linearized models. We consider fully-connected, convolutional, and wide ResNet architectures trained with full- and mini- batch gradient descent using learning rates sufficiently small so that the continuous time approximation holds well. [...] In all cases we see remarkably good agreement. [...] Overall, we observe that as the width grows the error decreases (Figure S5). [...] Additionally, we see that the error grows in the size of the dataset.
```

## Method

The source trains each network on the same data as its linearization and compares the trajectories of outputs, weights and loss. In the run of Figure 3 it compares the trained network with the analytic closed-form dynamics of the linearization; in the runs of Figures S2 and S3 it trains the linearized model directly by the same optimizer as the network, rather than by the closed-form dynamics of the tangent kernel at initialization; for Figure 4 the paper reports both the comparison of the analytic dynamics (Equations 8 and 9) with the trained network and direct training of both networks, and does not say which the figure shows (Section 3). The width and the size of the dataset are varied, with the dataset size ranging from 32 to 4096 (Section 3 and Figure S5).

## Remarks

- The agreement is an empirical observation at finite width, not a theorem; the theorems of the source are asymptotic in the width.
- For finite networks the empirical kernel at initialization predicts the dynamics more accurately than the limiting kernel, because the former differs from the limiting kernel by $O(1/\sqrt{n})$ while it changes during training by $O(1/n)$ (Section 3).
- On [[Predicting the learned function from early training]]: In the finite-width runs with the squared loss — a fully connected network on binary CIFAR-10 (Figure 3), a convolutional network on binary CIFAR (Figure S2) and a wide residual network on CIFAR-10 (Figure 4) — the outputs of the trained network track, over the runs shown, those of a model determined by the kernel and the outputs at initialization, and for finite networks the dynamics predicted with the empirical kernel at initialization match the data better than those with the limiting kernel; the trained network's trajectory is therefore, in these settings, closely followed by a function of the initialization data. This reading of the runs as evidence on the open problem — which quantities at initialization fix the learned function — is this wiki's own; the source reports no such question and no bound on how many initial quantities suffice.
