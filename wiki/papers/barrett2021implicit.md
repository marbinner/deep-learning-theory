---
type: paper
title: "Implicit gradient regularization of gradient descent trajectories"
authors: [David G. T. Barrett, Benoit Dherin]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2021"
arxiv: "2009.11162"
summary: Shows by backward error analysis that the steps of gradient descent follow the flow of a modified loss that adds a penalty proportional to the mean squared gradient, and reports empirically that this bias favours flat minima.
review: draft
---

The title of this note names the paper it cites, "Implicit Gradient Regularization" (Barrett and Dherin, ICLR 2021), and the concept the paper introduces has that name of its own: [[Implicit gradient regularization]]. A note's name and title are unique in the wiki, and the paper's title cannot be written here as it is, so the display title describes the paper instead; the record of its identifier keeps the paper's own title.

> [!notation]
> - $E$ — the loss of the source, written $\mathcal{L}$ in this wiki.
> - $\tilde{E}$ — the modified loss of the source, written $\tilde{\mathcal{L}}$ in this wiki.
> - $\mu$ — the rate of the explicit gradient regularization of the source's Equation 8, a free hyper-parameter, unlike the implicit rate.

## What it shows

- By backward error analysis of the explicit Euler method, one step of [[Gradient descent (definition)|gradient descent]] with step size $\eta$ on a loss $E$ lies at distance $O(\eta^3)$ from the exact flow of the modified loss $\tilde E = E + \frac{\eta}{4} \lVert \nabla E \rVert^2$, while the flow of the original loss is at distance $O(\eta^2)$ (their Theorem 3.1). They call the penalty Implicit Gradient Regularization (IGR).
- The implicit regularizer is proportional to the square of the slope of the loss surface, the graph of the loss in parameter space (their Proposition 3.3), so the modified loss penalizes steep regions and the source reads it as a bias towards flat minima (their Corollary A.6.1).
- The modified loss and the original loss share their local minima and their zeros, for a non-negative loss (their Proposition A.10), so the regularization changes the trajectory and the selected minimum rather than the set of minima.
- For a least squares loss the implicit regularizer is expressible through the neural tangent kernel of the model (their Proposition A.11).
- In a two-parameter model and in MLPs on MNIST and a ResNet-18 on CIFAR-10, the source reports empirically that larger learning rates and larger networks reach smaller values of the implicit regularizer relative to the loss, at the time of maximum test accuracy, together with higher test accuracy, shallower loss surface slopes and more robustness to multiplicative parameter noise (its Figures 1 to 3 and A.3 to A.8).
- The penalty can also be added explicitly, with a free rate $\mu$ instead of the implicit one (their Equation 8); on the two-parameter model and on a ResNet-18 it improves test accuracy, on the ResNet-18 by a boost of more than 12% in test accuracy in their experiment.

## Limits

- The analysis is for full-batch gradient descent; extending it to stochastic gradient descent the source states is beyond the scope of the paper, and its experiments with SGD are numerical consistency, not a theorem.
- The modified equation is a formal series in the step size; the approximation holds in what the source calls the moderate learning rate regime, below a bound it does not compute (its Remark 3.2), and at large learning rates gradient descent ricochets or diverges.
- The predictions about test accuracy are tested empirically, on small networks and datasets; the paper does not prove that the implicit regularization improves generalization.
- The theory says nothing about what the step size does to the sharpness at the edge of stability; the paper connects its work to the break-even point of Jastrzębski et al. in a substantive sentence, suggesting that at a break-even point gradient descent with large learning rates moves toward flatter regions.