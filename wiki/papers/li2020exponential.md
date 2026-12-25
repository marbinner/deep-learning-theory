---
type: paper
title: "An Exponential Learning Rate Schedule for Deep Learning"
authors: ["Zhiyuan Li", "Sanjeev Arora"]
year: 2020
venue: "International Conference on Learning Representations (ICLR 2020)"
arxiv: "1910.07454"
summary: "Proves that on a scale-invariant loss, SGD with momentum and weight decay at a fixed learning rate passes through the same functions as SGD with momentum and no weight decay at a learning rate that grows exponentially."
review: draft
---

## What it shows

- **Lemma 1.3**: let a loss have the same value at $\theta$ and at $c \theta$ for every $c > 0$. Then its gradient at $\theta$ is orthogonal to $\theta$, and its gradient at $c \theta$ is the gradient at $\theta$ divided by $c$.
- **Theorem 2.9**: on such a loss, SGD with momentum, weight decay $\lambda$ and a fixed learning rate $\eta$ gives at every step the same function as SGD with the same momentum, no weight decay and a learning rate that grows by a constant factor in each step. Without momentum the factor is $(1 - \lambda \eta)^{-2}$. Theorem 2.12 extends this to a learning rate that falls in steps, with one correction of the momentum at the start of each phase.
- **Section 3**: a toy problem, the last layer of a network with Gaussian inputs and the logistic loss. The paper argues that with weight decay alone or batch normalization alone SGD comes near the global minimum. With both and a constant learning rate, the training error keeps returning above a fixed level (Theorem 3.1).
- **Appendix C**: a test for the scale invariance of a whole network in all its trainable weights at once. It follows through the graph of modules how the output of each scales when all weights are multiplied by $c$ (Theorem C.3). An addition passes the test only if its two inputs scale with the same power of $c$. Fully connected and convolutional networks, ResNets and pre-activation ResNets with normalization layers pass, with the gains and biases of the normalization layers fixed or trained (Figures 8 to 14).

## Limits

- Appendix C assumes ReLU activations, and that the linear layers and the bias after the last normalization layer stay at their random start. The ResNets have an additional normalization layer in the shortcuts with downsampling. With layer or group normalization, trained biases of the linear layers can break the invariance (Figure 15).
- The equivalence needs $\lambda \eta$ to be small enough for the given momentum (Remark 2.10).
- The experiments are on CIFAR-10 with a pre-activation ResNet of 32 layers, with the last layer and the gains and biases of batch normalization fixed (Section 5).

> [!notation]
> - $c$ — a positive factor that multiplies all weights.
