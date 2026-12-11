---
type: paper
title: "Weight Normalization: A Simple Reparameterization to Accelerate Training of Deep Neural Networks"
authors: ["Tim Salimans", "Diederik P. Kingma"]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NIPS 2016)"
arxiv: "1602.07868"
summary: Introduces weight normalization, which reparameterizes each weight vector by a direction vector and a scalar scale, and reports faster training on image classification, generative models and deep reinforcement learning.
review: draft
---

## What it shows

- **The reparameterization** (Section 2, Eq. (2)): each weight vector is written as its scale times the unit vector in the direction of a direction parameter, so that the Euclidean norm of the weight is the scale and its direction is that of the direction parameter, and stochastic gradient descent is run in those two parameters.
- **The gradient it produces** (Section 2.1, Eq. (3) and Eq. (4)): the gradient with respect to the direction parameter is the gradient with respect to the weight, scaled by the scale over the norm of the direction parameter and projected onto the complement of the weight vector, so the update has no component along the current weight vector.
- **Self-stabilization of the effective learning rate** (Section 2.1): under gradient descent without momentum the norm of the direction parameter grows monotonically, because each update is orthogonal to it, so the factor that scales the update falls when the gradients are noisy; the paper states that this does not hold strictly for Adam or for momentum, and that qualitatively the effect remains.
- **The relation to batch normalization** (Section 2.2): for a single layer with whitened inputs, normalizing the weights and normalizing the pre-activations of a mini-batch coincide; for deeper networks the paper says the equivalence does not hold in general, and presents weight normalization as a cheaper and less noisy approximation.
- **Data-dependent initialization** (Section 3): the elements of the direction parameter are drawn from a normal distribution with standard deviation 0.05, and the biases and scales are then set from the statistics of one mini-batch so that every pre-activation starts with zero mean and unit variance.
- **Mean-only batch normalization** (Section 4): a variant that subtracts the mini-batch mean of the pre-activations without dividing by their standard deviation, and so centres the backpropagated gradients.
- **Experiments** (Section 5): on CIFAR-10 with a ConvPool-CNN-C variant trained with Adam for 200 epochs, weight normalization reached 8.46% test error against 8.43% for the standard parameterization and 8.05% for batch normalization, and weight normalization combined with mean-only batch normalization reached 7.31%, which the paper reports as the best among the methods it lists without data augmentation; on a convolutional variational auto-encoder on MNIST and CIFAR-10 and on DRAW on MNIST the parameterization converged to a better or faster optimum; on four Atari games with DQN the average score was higher with weight normalization.

## Limits

- The paper proves no convergence result: the account of why the method helps is an argument about the conditioning of the gradient and the growth of the norm of the direction parameter, supported by the experiments.
- The equivalence with batch normalization is stated for one layer with whitened inputs only, and the paper says it does not usually hold for deeper architectures.
- The comparison on CIFAR-10 changes the learning rate per parameterization, picking the best of four values for each, so the reported differences are between tuned recipes rather than between the parameterizations alone.
- The experiments are on CIFAR-10, MNIST, and four Atari games; the paper reports no language model.
