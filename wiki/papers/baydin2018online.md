---
type: paper
title: "Online Learning Rate Adaptation with Hypergradient Descent."
authors: ["Atılım Güneş Baydin", "Robert Cornish", "David Martinez Rubio", "Mark Schmidt", "Frank Wood"]
year: 2018
venue: "International Conference on Learning Representations (ICLR 2018)"
arxiv: "1703.04782"
summary: An online update rule for a step-size hyperparameter obtained by differentiating the gradient-descent update with respect to the step size, with a convergence proof for a transitioning variant.
review: draft
---

## What it shows

- Derives the hypergradient descent (HD) update rule: the step size of gradient descent is itself updated by gradient descent on the loss at the next iterate, the update being a dot product of the two consecutive gradients times a hypergradient learning rate, computed online without storing the training trajectory (Section 2, equations (1)–(8)); the derivation treats the learning rate as a hyperparameter of the inner descent.
- Proves that a transitioning variant, in which the learning rate used for the updates transitions smoothly to a fixed value $\gamma_t = \delta(t)\,\alpha_t + (1-\delta(t))\,\alpha_\infty$ with $\delta(t) \to 0$, converges: if the objective is convex and $L$-Lipschitz smooth with the gradient norm bounded by $M$ at every point, then the iterates converge to a minimizer when the limiting step size is below $1/L$ and the step-size movement $\delta(t)$ vanishes when multiplied by $t$ (Theorem 5.1).
- Reports experiments adapting the learning rate of stochastic gradient descent for logistic regression (on MNIST), a multi-layer neural network (on MNIST) and a VGG network (on CIFAR-10), with the adapted rate tracking the loss reduction (Sections 4 and 5).

> [!notation]
> - $M$ — an upper bound on the norm of the gradient of the objective, assumed finite for all parameters; the source writes it `M`.
> - $\delta$ — the transition function $\delta(t)$ of the transitioning variant: it mixes the two values below into the learning rate $\gamma_t$ used for the updates, with $\delta(1)=1$ and $\delta(t)\to 0$; the quantity the theorem requires to vanish when multiplied by $t$; the source writes it `\delta(t)`.
> - $\alpha$ — the hypergradient value of the step size at time $t$, written $\alpha_t$ for the sequence and $\alpha_\infty$ for the fixed value the transition approaches; the wiki writes its learning rate $\eta$, so the source's letter is kept here; the source writes it `\alpha`.
> - $\gamma$ — the learning rate used for the parameter updates of the transitioning variant, $\gamma_t=\delta(t)\,\alpha_t+(1-\delta(t))\,\alpha_\infty$: the hypergradient value early on, the fixed value late; the source writes it `\gamma`.

## Limits

- The convergence theorem covers the transitioning, non-stochastic variant of the rule, in which the learning rate used for the updates transitions smoothly to a fixed value; the stochastic online algorithm used in the experiments has no convergence proof in the paper.
- The theorem requires the limiting step size to be below $1/L$ with $L$ the smoothness constant, which the rule itself does not guarantee without the transition schedule.
- The paper attributes the idea of differentiating through the descent dynamics to Almeida et al. (1998) and does not claim novelty for the derivation itself; it differs from the reversible-learning approach of [[maclaurin2015gradient]] in updating the hyperparameter online at each iteration instead of propagating derivatives through the whole inner run.