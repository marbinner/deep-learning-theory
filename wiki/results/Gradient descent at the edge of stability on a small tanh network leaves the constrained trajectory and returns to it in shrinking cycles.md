---
type: result
summary: "On a one-hidden-layer tanh network of 16 units, full-batch gradient descent at the edge of stability overshoots the threshold 2/η, strays from the constrained trajectory and returns to it, in cycles whose overshoot shrinks."
rigor: empirical
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-13"
experiment: edge-of-stability-constrained-trajectory
assumes: ["[[Gradient descent (definition)]]", "[[No explicit regularization]]", "[[Squared loss]]"]
shows: ["[[Edge of stability]]", "[[Progressive sharpening]]"]
uses: ["[[Sharpness (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Mechanism of the edge of stability]]", "[[Self-stabilization]]", "[[Edge of stability]]"]
review: draft
---

Take a network with one hidden layer of $16$ units with the [[Hyperbolic tangent|hyperbolic tangent]] as activation, one input and one output. It is fit by [[Gradient descent (definition)|full-batch gradient descent]] on half the mean [[Squared loss|squared error]] to the polynomial $8x^4 - 8x^2 + 1$ at $12$ equally spaced inputs from $-1$ to $1$. There are seven starts: four seeds at the learning rate $\eta = 0.2$, and three at $\eta = 0.25$, where the fourth seed is unstable from the outset. In each, the [[Sharpness (definition)|sharpness]] rises until it reaches $2/\eta$. From that moment, gradient descent is compared over $300$ units of training time with gradient flow and with the constrained trajectory of [[damian2023self]]: projected gradient descent on the parameters where the sharpness is at most $2/\eta$. Gradient descent does not stay on the constrained trajectory. It leaves it and returns to it in cycles:

- In the first cycle, the sharpness of gradient descent rises at least $5$ percent above $2/\eta$ before a spike of the loss brings it back below. The lowest peak over the starts is $1.08$ times the threshold at $\eta = 0.2$ and $1.16$ times at $\eta = 0.25$.
- Over the span, gradient descent strays from the constrained trajectory by at least a quarter of the distance that separates it from gradient flow at the end. The smallest such share over the starts is $0.37$ at $\eta = 0.2$ and $0.34$ at $\eta = 0.25$.
- After the first cycle, gradient descent comes back to within a tenth of its distance from gradient flow. The largest closest approach over the starts is $0.051$ of that distance at $\eta = 0.2$ and $0.062$ at $\eta = 0.25$.
- The overshoot of the second cycle is at most nine tenths of that of the first. The largest ratio is $0.54$ at $\eta = 0.2$ and $0.83$ at $\eta = 0.25$, over the six starts that complete two cycles.

Along the constrained trajectory, the second eigenvalue of the Hessian stays below $0.95$ times $2/\eta$ (at most $0.59$ and $0.67$ times it). So there is one unstable direction, as the theory of [[damian2023self]] assumes.

## Method

The experiment is `edge-of-stability-constrained-trajectory`. Its page gives every size, and its findings are the numbers above.

The network, the data and the starts are those of the figure on the sharpness at the edge of stability. The hidden weights and biases start as standard normal draws, the output weights as normal draws with variance $1/16$, and the output bias at zero. Seeds $0$ to $3$ give the starts. A start whose sharpness is above $2/\eta$ from the outset is left out: seed $1$ at $\eta = 0.25$. The sharpness is the eigenvalue of the Hessian of the training loss that is largest in absolute value. It is found by power iteration with exact products of the Hessian and a vector.

Gradient descent runs until the sharpness first reaches $2/\eta$. From that point three trajectories are followed for $300$ units of training time, the learning rate times the number of steps:

1. Gradient descent.
2. Gradient flow, integrated by the classical Runge-Kutta method with step $0.05$.
3. The constrained trajectory. Its set is where the sharpness is at most $2/\eta$ and the gradient has no component along the top eigenvector of the Hessian. As in Appendix D of the source, the projection onto that set is linearized. Each gradient step is followed by three rounds of correction. Each round is a Newton step along the top eigenvector that sets the gradient's component along it to zero. Then, if the sharpness is above $2/\eta$, a step along the gradient of the sharpness brings it to $2/\eta$ to first order. The gradient of the sharpness is the third derivative of the loss along the top eigenvector twice. It comes from a central difference of Hessian-vector products.

Every $2$ units of time the experiment measures:
- the distance from gradient descent to the constrained trajectory, where gradient descent is the mean of its last two iterates, which removes its oscillation of period two;
- the distance from gradient descent to gradient flow;
- the sharpness at the mean of the last two iterates;
- the second eigenvalue on the constrained trajectory.

A cycle ends where the sharpness of gradient descent falls from above $2/\eta$ to below it.

## Remarks

- [[damian2023self]] report that in their experiments on CIFAR-10 and SST-2 the deviation from the constrained trajectory settles after a few cycles at a fixed point. There, the distance from gradient descent to the constrained trajectory is the size of its oscillation along the top eigenvector, and gradient descent stays close to the constrained trajectory throughout training ([[Gradient descent tracks projected gradient descent at the edge of stability]]). In this small network the settling is slow: after $300$ units of time the second overshoot is still $0.54$ to $0.83$ of the first. During each overshoot, gradient descent is far from the constrained trajectory by the measure used here.
- The cycles are those of the source's simplified two-dimensional dynamics, of the displacement along the top eigenvector and the change in sharpness. With constant coefficients these dynamics cycle and conserve a quantity: [[The sharpness of the simplified dynamics has a conserved quantity and bounded fluctuations]]. A conserved quantity alone would keep the cycles at one size. The shrinking measured here comes from what the simplification holds fixed.
- In this wiki's reading, which the experiment does not measure: when gradient descent first reaches $2/\eta$, its displacement along the top eigenvector has been shrinking through the whole stable phase. The instability therefore needs time to grow, and meanwhile the sharpness keeps rising past the threshold.
- One small network, one set of twelve points and seven starts. Whether the cycles shrink as slowly in larger networks, and why they shrink at all, is part of [[Mechanism of the edge of stability]].
