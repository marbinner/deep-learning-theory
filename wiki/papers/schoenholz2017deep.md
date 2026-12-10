---
type: paper
title: "Deep Information Propagation"
authors: ["Samuel S. Schoenholz", "Justin Gilmer", "Surya Ganguli", "Jascha Sohl-Dickstein"]
year: 2017
venue: International Conference on Learning Representations (ICLR) 2017
arxiv: "1611.01232"
summary: Derives depth scales from the mean-field theory of random networks, shows that the correlation depth scale diverges at the order-to-chaos transition, and that gradients vanish or explode according to the phase.
review: draft
---

## What it shows

- Under the mean-field approximation for a fully connected random network with Gaussian weights whose variance is divided by the width of the layer below and Gaussian biases, the variance of a layer's preactivations and the correlation between two inputs obey recursions whose fixed point is approached exponentially with depth, at depth scales for the length and for the correlation (Section 3, eqs. 6-9).
- The correlation depth scale diverges at every order-to-chaos transition, at which the linearization of the correlation map at a correlation of one has slope one (Section 3, eq. 9 and the paragraph after it).
- Dropout at any rate below one makes a correlation of one no longer a fixed point of the correlation map, so the transition disappears and the depth scale stays finite (Section 3.1, eq. 13).
- A mean-field theory of backpropagation gives a gradient depth scale whose inverse is minus the logarithm of the slope of the correlation map at a correlation of one, so gradients vanish in the ordered phase, are stable at criticality and explode in the chaotic phase (Section 4, eq. 16).
- Observationally, fully connected networks of depth up to 300 trained on MNIST and CIFAR-10 are trainable when their depth is at most about six times the correlation depth scale, and even small dropout rates bound the trainable depth (Section 5, figs. 5 and 6).

## Limits

- The mean-field theory replaces the preactivations of a finite-width layer by a Gaussian with matching first two moments, and the paper takes the approximation as given (Section 2).
- The paper says the framework does not apply to unbounded activations such as rectified linear units, where the variance recursion can lack a fixed point, and that it applies directly only to fully connected feed-forward networks (Section 6).
- The backpropagation theory additionally assumes that the weights used in the forward pass are drawn independently of those used in the backward pass (Section 4).
- The statement that trainable depth is bounded by a multiple of the correlation depth scale is a hypothesis tested on four training setups, not a theorem.
