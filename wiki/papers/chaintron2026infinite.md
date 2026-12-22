---
type: paper
title: "Infinite ResNets are Gaussian Mean ODEs"
authors: [Louis-Pierre Chaintron, Lénaïc Chizat, Javier Maass]
year: 2026
venue: arXiv preprint
arxiv: "2610.41514"
summary: Proves that a deep and wide residual network trained for a fixed number of gradient steps stays close, with an explicit error, to gradient descent on one infinite model, an ordinary differential equation driven by a Gaussian average.
review: draft
---

> [!notation]
> - $D$ — the dimension of the hidden state, which the paper calls the embedding dimension.
> - $T$ — the number of gradient descent steps, which the paper writes `K`.

## What it shows

- Studies residual networks whose blocks are two-layer networks of width $m$ acting on a hidden state of dimension $D$, with every block divided by $Lm$ ([[Two-layer residual blocks divided by the depth times the block width]]), all weights trained by gradient descent for a fixed number of steps, on a population risk or on a finite sample.
- Identifies the limit in which $L$, $D$ and the total number of neurons grow: gradient descent on a [[Gaussian mean ODE]], an ordinary differential equation in the depth whose velocity is an average over neurons with Gaussian initial weights. With finitely many inputs and outputs it lives in a space whose dimension is their sum. Integration by parts recovers from it the equations of dynamical mean-field theory (Section 2.3).
- Proves an explicit bound on the distance between the trained network and this limit, with constants that do not depend on the depth, the widths, the input and output dimensions or the sample size ([[A deep and wide residual network trained for a fixed number of steps follows gradient descent on a Gaussian mean ODE]], Theorem 1). The bound depends on the eigenvalues of the second moment of the inputs.
- Proves the first stage without a lower bound on the block width, so that blocks of one neuron are allowed ([[Averaging over depth brings a trained residual network close to its mean ODE at any block width]], Proposition 2).
- Conjectures a smaller error for the output than for the hidden states ([[The output of a trained residual network is closer to its mean ODE than its hidden states are]], Conjecture 1).
- Shows that the gradient of the limit objective is almost Lipschitz, up to a logarithm, with constants that do not depend on the dimension, as long as the learned changes of the weights keep sub-Gaussian moments (Section 2.4, Proposition 1).
- Compares 219 network shapes on CIFAR-10 with a much larger network in place of the limit, after ten full-batch steps with $\tanh$ units. The error of the hidden states follows the proved rate, and that of the output falls faster, somewhat faster than conjectured but within the fluctuations (Section 3.4).

## Limits

- The number of steps $T$ is fixed before the sizes grow, and the constants may grow exponentially or faster with it (remark after Theorem 1). Nothing is shown about training until convergence.
- Training is full-batch gradient descent. Minibatch noise, momentum and adaptive optimizers are not treated.
- The activation has two bounded derivatives, which excludes the ReLU, and four for initial weights that are not Gaussian. Inputs and labels are bounded.
- The network has no attention and no layer normalization. A limit for mixtures of experts is only stated informally (Section 4).
- The blocks are divided by the depth. The paper does not treat the scaling by the square root of the depth, whose limit is random. At the boundary where $D$ is proportional to $Lm$ the two scalings coincide, and it expects no equally simple limit (Section 5).
- The paper says that two of its improvements over the authors' earlier work, including the proof without a lower bound on the block width, were found with the help of an AI system (Section 1.6).
