---
type: paper
title: "The Break-Even Point on Optimization Trajectories of Deep Neural Networks"
authors: [Stanisław Jastrzębski, Maciej Szymczak, Stanislav Fort, Devansh Arpit, Jacek Tabor, Kyunghyun Cho, Krzysztof Geras]
year: 2020
venue: "International Conference on Learning Representations (ICLR) 2020"
arxiv: "2002.09572"
doi: 10.48550/arXiv.2002.09572
summary: Argues from a model of early training that stochastic gradient descent has a break-even point beyond which curvature and gradient noise are implicitly regularized, and conjectures what controls the loss surface after it.
review: draft
---

## What it shows

- The paper builds a model of the early phase of training from four assumptions, among them that the spectral norm of the Hessian along the top eigenvector rises during training while training stays stable along that direction (Assumption 4), and that the batch size is small compared to the number of training examples. Under the model, for full-batch gradient descent the stability criterion is met with equality at sharpness $2/\eta$: the point where the left-hand side of the stability condition first reaches $1$, which the paper names the break-even point. Cohen et al. (2021) credit this assumption as the first conjecture of what they call [[progressive sharpening]].
- Two conjectures about the whole trajectory follow: the hyperparameters of [[Stochastic gradient descent (definition)|SGD]] used before the break-even point control the spectral norms of the gradient covariance and the Hessian, and their conditioning. A larger initial learning rate reduces the spectral norm of the gradient covariance along the trajectory.
- Experiments on classification tasks (including CIFAR-10) show that after the break-even point a larger initial learning rate reduces gradient variance and improves the conditioning of the gradient covariance; a small learning rate leaves the loss surface badly conditioned even with batch normalization.

## Limits

- The four assumptions are assumptions, not results: the authors state they are only used to build a theoretical model of the early phase of training, whose predictions they test empirically. The model treats the loss surface along the top Hessian eigenvector as one-dimensional and quadratic.
- The paper runs no full-batch gradient descent experiments, so it does not observe the [[Edge of stability]]; its experiments are with minibatch SGD.
- The stability criterion that defines the break-even point, $(1-\eta\lambda)^2 + s^2\frac{\eta^2(N-S)}{S(N-1)} \le 1$, includes the gradient-variance term, so the threshold sharpness depends on the batch size and not only on the step size: the break-even point is reached at sharpness $2/\eta$ only when the batch size equals the training-set size. Here $\lambda$ is the spectral norm of the Hessian along its top eigenvector, $s$ the standard deviation of the per-example curvatures $H_i(t)$ over the training examples, $S$ the batch size and $N$ the number of training examples, all as the source writes them.

> [!notation]
> - $s$ — the standard deviation of the per-example curvatures $H_{i}(t)$ over the training examples, as the source of the break-even criterion writes it.
> - $N$ — the number of training examples, as the source of the break-even criterion writes it.