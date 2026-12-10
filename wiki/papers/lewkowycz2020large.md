---
type: paper
title: "The large learning rate phase of deep learning: the catapult mechanism"
authors: [Aitor Lewkowycz, Yasaman Bahri, Ethan Dyer, Jascha Sohl-Dickstein, Guy Gur-Ari]
year: 2020
venue: "arXiv preprint"
arxiv: "2003.02218"
summary: Analyses the gradient descent dynamics of a one-hidden-layer linear network of large but finite width, showing three learning-rate phases, and reports the catapult effect in deep networks trained on MNIST and CIFAR.
review: draft
---

## What it shows

- For a one-hidden-layer linear network of large but finite width $n$ trained with the mean squared error loss, full-batch gradient descent has three phases separated by two critical learning rates: a lazy phase for $\eta < 2/\lambda_0$, a catapult phase for $2/\lambda_0 < \eta < 4/\lambda_0$, and a divergent phase for $\eta > 4/\lambda_0$, where $\lambda_0$ is the top eigenvalue of the neural tangent kernel at initialization.
- In the catapult phase the error grows exponentially along the top kernel eigenvector for about $\log(n)$ steps while the top kernel eigenvalue falls, until it drops below $2/\eta$; training then converges to a global minimum with a lower curvature than at initialization.
- The analysis needs a modified large-width limit in which the number of training steps grows like $\log(n)$; the transition at $2/\lambda_0$ is non-perturbative and the finite-width corrections of the perturbative expansions do not describe it at any order.
- Across fully connected, convolutional and residual networks with ReLU nonlinearities trained with SGD on MNIST and CIFAR-10 and CIFAR-100, the paper reports the same early-time loss increase and curvature decrease, with the maximum trainable learning rate approximately $12/\lambda_0$ rather than the model's $4/\lambda_0$.
- The paper conjectures that optimal test performance is achieved for learning rates above $2/\lambda_0$ and below the maximum, and reports that under a fixed compute budget this holds in all its experiments; at fixed physical time the convolutional network on CIFAR-10 is flat up to the maximum learning rate, with no correlation between its curvature measure and generalization.

## Limits

- The solvable model has one hidden layer with linear activations, MSE loss, Gaussian initialization of unit variance and full-batch gradient descent; the extension to nonlinear deep networks is empirical.
- The constant $12$ for ReLU networks is empirical and conjectured to be typical; the paper does not derive it.
- The effect is reported for full-batch gradient descent; for SGD the paper expects the phases to be shifted towards smaller learning rates when the evolution is noise dominated.
- Softmax classification, momentum and other optimizers are left to future work.
