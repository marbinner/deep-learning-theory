---
type: paper
title: "Understanding the difficulty of training deep feedforward neural networks"
authors: [Xavier Glorot, Yoshua Bengio]
year: 2010
venue: "Proceedings of the Thirteenth International Conference on Artificial Intelligence and Statistics (AISTATS 2010), PMLR 9:249-256"
url: "https://proceedings.mlr.press/v9/glorot10a.html"
aliases: ["Glorot and Bengio 2010"]
summary: Derives the normalized initialization, with weight variance two over the sum of the fan-in and the fan-out, and reports that it keeps activations and gradients at their scale across layers.
review: draft
---

## What it shows

- With a linear regime at initialization, independent weights and the same variance for every input feature, the forward pass keeps the activation variance constant across layers when the fan-in times the weight variance is one, and the backward pass keeps the back-propagated gradient variance constant when the fan-out times the weight variance is one (Section 4.2.1, Eqs. (10) and (11)); the source writes `n_i` for the size of layer $i$.
- As a compromise between the two conditions the paper takes the weight variance $2/(m_{l-1}+m_l)$ (Eq. (12)), which both conditions satisfy when all layers have the same width, and draws the weights uniformly on $[-\sqrt{6/(m_{l-1}+m_l)}, \sqrt{6/(m_{l-1}+m_l)}]$, the uniform distribution of that variance; it calls this the normalized initialization (Eq. (16)).
- The standard initialization, uniform on $[-1/\sqrt{m_{l-1}}, 1/\sqrt{m_{l-1}}]$, gives a per-layer factor of $1/3$ in place of one when all layers have the same width, so the back-propagated gradient variance decreases with the distance from the output (Eq. (15) and Section 4.2.1).
- On Shapeset-3x2, in networks with one to five hidden layers of a thousand units and the hyperbolic tangent activation, a softmax output, the negative log-likelihood and stochastic back-propagation on mini-batches of ten, the normalized initialization keeps the average singular value of the layer Jacobian at about $0.8$, where the standard initialization drops to about $0.5$ (Section 4.2.2); the paper reports qualitatively similar results with the other datasets.
- The paper reports that the normalized initialization lowers the test error of the hyperbolic tangent network at depth five on all four datasets, from $27.15$ to $15.60$ on Shapeset-3x2, from $1.76$ to $1.64$ on MNIST, from $55.9$ to $52.92$ on CIFAR-10 and from $70.58$ to $68.57$ on Small-ImageNet (Table 1).
- It observes that the standard initialization makes the sigmoid networks saturate, the last hidden layer first, and the hyperbolic tangent networks saturate layer by layer from the input, and that saturated units can leave saturation slowly during training (Sections 3.1 and 3.2).

## Limits

The derivation is a variance calculation, not a theorem: it assumes a linear regime at initialization, weights that are initialized independently, the same variance for every input feature, and a symmetric activation whose derivative is one at zero, and the paper says that the linearity hypothesis is violated during training and that many of its observations remain unexplained (Sections 4.2.1 and 4.3). The comparison of initializations is a set of training runs on feedforward networks of one architecture family, up to five hidden layers of equal width, on four datasets, with the learning rate chosen on a validation set for each model; the paper does not report the variance of the resulting error over runs.
