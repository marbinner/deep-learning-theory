---
type: open-problem
summary: "Which observables of a trained transformer depend on whether depth or width is taken to infinity first?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For an observable of a trained transformer — a loss, a generalization gap, a learned feature, the spectrum of the input-output Jacobian — does the limit of its value depend on the order in which the depth and the width are sent to infinity, and which observables are order-independent?

```figure
id: depth-width-order-diagram
title: The depth and width limits do not commute for the log-norm of a product of random matrices
about: A schematic of the two orders of limits for the log-norm, drawn from the Gaussian computation of [[The depth and width limits of a product of large random matrices do not commute]]: width first at a fixed depth degenerates to zero, depth first at bounded widths diverges, and only the joint limit gives a Gaussian with a variance no iterated limit reaches.
frame: -0.6 .. 6.6 | -0.6 .. 4.6
text: (0.2, 4.2) | the two limits
arrow: (0.8, 3.4) (4.6, 3.4) | width first | above
arrow: (0.8, 2.6) (0.8, 0.6) | depth first | left
dot: (4.6, 3.4) | log-norm → 0 | above
dot: (0.8, 0.6) | log-norm → ∞ | below
dot: (2.7, 2.0) | joint limit: Gaussian | center
curve: 1.2 .. 4.2 | 2.0 + 0.35*(x - 2.7) | joint paths
```

## The question

The question asks which observables of a trained transformer depend on whether depth or width is taken to infinity first. It is the question the two limit frameworks of this wiki leave between them: [[Infinite-width limits]] freezes the features and lets the width grow at a fixed depth, [[Infinite-depth limits]] freezes the terminal time and lets the depth grow at a fixed width, and on their own they do not say what happens when both sizes grow together, in which order, or at what relative speed. For one class of trained residual networks, over a fixed number of steps, the answer is known: the joint limit exists and does not depend on the path, as long as the hidden dimension stays small against the total number of neurons. For transformers the question is open.

No source states this question as precisely as a theorem or a conjecture for a trained transformer, so no conjecture note states it here: the list below says "no conjecture yet". The closest precise statements in the sources are the following.

- [[hanin2019products]] prove, in the exactly solvable case of a product of large random matrices with Gaussian entries, that the depth and width limits of the log-norm **do not commute** (Section 1.1, Eqs. (8)–(9)): at fixed depth with the widths growing the log-norm degenerates to zero almost surely, at uniformly bounded widths with the depth growing it diverges, and only the joint scaling limit — the number of factors and the widths growing together with $\sum_i 1/n_i$ bounded — gives a Gaussian log-norm with a variance no iterated limit reaches ([[The depth and width limits of a product of large random matrices do not commute]]). This is a statement about a product of matrices at initialization, not about a trained transformer, but it shows that the order of the limits changes the answer for at least one observable of a deep network.
- [[peluchetti2019infinitely]] raise the doubly infinite limit for residual networks as future work, and say what is missing for a precise statement: "it would be interesting to investigate the behavior of the limiting SDEs when both depth and width grow unbounded. In this setting it is possible for the order of the limits and for the relative speed of convergence of $L$ and $D$ to affect the limiting dynamics" (Appendix C, where $D$ is the width of the state), and "it would be instructive to characterize the distribution of NNs which are both infinitely deep and wide" (Section 5). No theorem of that paper takes the width to infinity; its diffusion limit holds at a finite fixed width and a fixed terminal time.

> [!notation]
> - $D$ — the width of the state of the residual networks of [[peluchetti2019infinitely]], as in the quotation above; the wiki's $m$ is the width of a hidden layer.

A precise statement of the question for a trained transformer would name, for each observable, whether its limit exists jointly in the depth $L$ and the width $m$, whether the two iterated limits $\lim_{m\to\infty}\lim_{L\to\infty}$ and $\lim_{L\to\infty}\lim_{m\to\infty}$ exist and agree, and along which paths $(L, m)$ in the $(L, m)$ plane the joint limit is taken. What is missing is a theorem that covers a trained transformer at growing depth and growing width at once; the closest one is for residual networks without attention ([[A deep and wide residual network trained for a fixed number of steps follows gradient descent on a Gaussian mean ODE]]). The relative speed of the two sizes is part of the statement, as the Gaussian example above shows — the joint limit of [[hanin2019products]] is a limit along paths with $\sum_i 1/n_i$ bounded, and a different path can give a different answer.

## What is known

What is known is a patchwork: one corner of the plane at a time, one proof that the corners do not glue, and one proof that they do glue for a trained residual network. No result below is about a trained transformer; the transformer-specific results the wiki holds are expressivity constructions at finite size ([[Depth-to-width tradeoff in transformers]]), which say nothing about limits of trained networks.

**The two limits do not commute, for the log-norm of a product of random matrices.** The Gaussian computation above is the clearest evidence the order matters, and it is a theorem, not a heuristic.

![[The depth and width limits of a product of large random matrices do not commute]]

**The joint limit exists and gives a Gaussian log-norm, for products and for ReLU Jacobians at initialization.** In the joint scaling limit of [[hanin2019products]], with $0 < \limsup_{d\to\infty} \sum_i 1/n_i < \infty$, the log-norm of the product applied to a fixed unit vector is asymptotically Gaussian with an explicit variance, with a Kolmogorov–Smirnov error bound; through Proposition 2 the same holds for the log-norm of the input-output Jacobian of a fully connected ReLU network with i.i.d. weights of variance $2/n_i$ at initialization.

![[The log-norm of a product of many large random matrices is asymptotically Gaussian]]

![[The input-output Jacobian of a deep ReLU network with iid weights has a log-norm that is asymptotically Gaussian in the joint depth-width limit]]

These two results say the joint limit exists along the paper's paths and what it gives; the non-commutativity result says the answer depends on the path taken to it, so the joint limit is not a corollary of either iterated limit.

**The width limit at a fixed depth is a Gaussian process, and its convergence is measured, not proved.** Fully connected networks with Gaussian weights converge in distribution to the neural network Gaussian process as all widths grow together, at any fixed depth, for any activation with a linear envelope.

![[Wide fully connected networks converge to a Gaussian process]]

The convergence to the Gaussian process limit is empirical in its dependence on depth: at equal width the discrepancy to the limit rises with the depth, and the rate of convergence slows as the number of hidden layers grows, measured by maximum mean discrepancy over $2000$ networks per setting.

![[The distance between a finite random network and its Gaussian process limit falls with width and rises with depth]]

The tangent kernel of a wide network of any standard architecture, attention included through the source's larger language, converges to a deterministic limit at initialization as the hidden widths grow. That the kernel stays constant during training is a result of Jacot et al. for multi-layer perceptrons, which the source states but attributes to them; for any standard architecture the source leaves the training statement to a future paper of the series.

![[The neural tangent kernel of any standard architecture converges to a deterministic limit]]

**The depth limit at a fixed width has a continuum description, at initialization and in training.** An identity residual network with parameter increments that shrink like the square root of the layer step converges in law, at initialization and at a fixed terminal time and a finite width, to a diffusion process.

![[An infinitely deep residual network at initialization converges to a diffusion process]]

For the trained network, a fixed-width inverse-depth residual network under depth-rescaled gradient flow converges to a self-consistent continuum training dynamics with mean-square error of order $L^{-1}$, with Gaussian fluctuations of order $L^{-1/2}$.

![[A trained residual network at fixed width converges to its continuum training dynamics with mean-square error of order one over the depth]]

![[The trained residual network at fixed width has Gaussian fluctuations of order one over the square root of the depth in training time and depth]]

The depth-side results of [[peluchetti2019infinitely]] are at a finite width and at initialization; the training-side results of [[feng2026law]] are at a fixed width and a fixed training-time interval. Neither covers the joint limit, and the source that raises it says the order of the limits and the relative speed of convergence of $L$ and $D$ could affect the limiting dynamics ([[peluchetti2019infinitely]], Section 5; Appendix C).

**The joint limit exists for a trained residual network over a fixed number of steps, and it is the same along many paths.** [[chaintron2026infinite]] prove it for blocks that are two-layer networks divided by the depth, with an explicit error bound. The depth $L$ and the hidden dimension $D$ grow, and $D$ becomes small against the total number of neurons $Lm$. Within this condition the path does not matter, and the block width $m$ may stay at one.

![[A deep and wide residual network trained for a fixed number of steps follows gradient descent on a Gaussian mean ODE]]

That the limit is the same along these paths is a property of the scaling and of the training time together. Each block is divided by $L$, so the random parts of many blocks average out. The blocks of the product of random matrices above are not divided in this way, and its fluctuations survive. At the boundary, with $D$ proportional to $Lm$, the authors do not expect a limit of so simple a form (Section 5). That the difference of the scalings explains the two opposite answers is the wiki's reading and not a statement of either source.

A calculation without error bounds asks what a network in this kind of limit learns first. For residual networks with one weight matrix in each block, two gradient steps give the output of training with the initial tangent kernel ([[After two gradient steps a wide and deep residual network has the output of training with its initial neural tangent kernel]]). If the number of examples and then the input dimension go to infinity after the depth and the width, only a linear function of the input is learned in few steps ([[At large input dimension a wide and deep residual network learns only a linear function early in training]]). The input dimension is thus a third size to place in the order of limits, and this calculation covers only the case in which it comes last.

**The doubly infinite setting is simulated, not proved.** [[peluchetti2019infinitely]] plot the function-space distribution of their residual networks for different combinations of the depth $L$ and the width of the state $D$ (Section 4.2, Figure 3; the appendix plots it for different values of both), observe similar dynamics across different orders of magnitude for $L$ and $D$, and read this as suggesting the existence of a stochastic limit in the doubly infinite setting where $L, D \to \infty$. This is a simulation, not a theorem, and the paper itself lists the doubly infinite limit as future work.

What none of the results above covers is a **trained transformer**: the width-side limits are for fully connected networks or for the tangent kernel at initialization; the depth-side limits are for residual networks, at initialization or under a rescaled gradient flow on a least-squares loss; the joint-limit theorems are for products of random matrices at initialization and for residual networks without attention, trained for a fixed number of steps. The question of the page is therefore open for the transformer: none of its observables is proved to have an order-independent joint limit. Order-dependence is proved only for the log-norm at initialization. [[chaintron2026infinite]] (Section 1.4) report a parallel line of work that derives large-depth limits of infinitely wide networks by dynamical mean-field theory, for many architectures and with transformers among them. They call these derivations difficult to fully justify, and the wiki has no page on them.

## What a solution would have to show

A solution would settle the question in three parts, each of which the results above leave out.

1. **A joint limit theorem, or a non-commutativity theorem, for a trained network.** For an observable of a trained network — the loss at a fixed training time, the generalization gap, the spectrum of the input-output Jacobian during training — prove that the joint limit in the depth and the width exists along a stated path, or prove that the two iterated limits differ as they do for the log-norm of [[hanin2019products]]. For residual networks with blocks divided by the depth, [[chaintron2026infinite]] prove the joint limit of the output at a fixed number of steps. What is missing is a training time that grows with the sizes, blocks divided by the square root of the depth, whose limit at initialization is random, and a hidden dimension proportional to $Lm$. The relative speed of the sizes must be part of the statement, since the Gaussian example of [[hanin2019products]] gives different answers along different paths.
2. **A statement for a transformer, or for the architecture class the statement covers.** The depth-side and joint limits are proved for residual networks with smooth activations, and the width-side limits for fully connected networks; the transformer's attention layer and layer normalization are outside both. [[yang2020tensor]] compute the tangent kernel of any standard architecture, attention included, in the width limit, but at a fixed depth; none of the wiki's sources proves a depth limit for a transformer. A solution would either prove a joint limit for a transformer architecture or say precisely which architecture class it covers and where the attention layer enters.
3. **An answer for an observable a practitioner measures.** The question asks about observables of a *trained* transformer: the loss, the generalization gap, learned features, the Jacobian spectrum during training. Every theorem above is at initialization, under a rescaled flow on a least-squares loss, or for a number of gradient steps that is fixed before the sizes grow; the only training statement of [[peluchetti2019infinitely]] is empirical, on MNIST with one epoch and a reparametrized gradient. A solution would connect the limits to what is measured on trained models, or prove that an observable's order-dependence is invisible at the widths and depths of practice.

The experiments that would settle it empirically are of one kind: train networks along paths in the $(L, m)$ plane — width first at growing depth, depth first at growing width, and the joint paths with the ratio fixed — and measure whether the observable converges to the same limit. The numerical observation of [[peluchetti2019infinitely]] is the beginning of this, at initialization and over several combinations of $L$ and $D$.

## Approaches tried

- **Free probability and the S-transform** ([[pennington2017resurrecting]]; [[tarnowski2019dynamical]]). Computes the whole singular value spectrum of the input-output Jacobian in the large-width limit, for Gaussian and orthogonal weights, and, for residual networks with biunitarily invariant weights, universality in the large-depth limit. It went as far as the spectrum of the product of $L$ random matrices in both limits at once, with the pre-activations at their fixed point; it stops at the joint limit being a limit of the empirical distribution of the width, with no theorem at finite width and no statement about training ([[The width is large and the depth is large]] is the regime it computes in, and its own remarks say the formulas hold at finite width only as simulations).
- **Random matrix products with path counting and a martingale CLT** ([[hanin2019products]]). Proves the joint-limit Gaussian log-norm for products of many large random matrices with a sum-over-paths moment bound and a martingale central limit theorem, with explicit Kolmogorov–Smirnov error bounds, and transfers it to ReLU Jacobians at initialization through Proposition 2. It went as far as a theorem in the joint regime for non-Gaussian entries with all moments finite; it stops at one observable — the log-norm of the product applied to a fixed vector — at initialization, and the source itself lists the joint law of several vectors and the limiting spectral distribution of the product as open questions for forthcoming work (Section 1.3).
- **Diffusion limits of residual networks** ([[peluchetti2019infinitely]]). Takes the depth to infinity at a fixed terminal time and a finite width, with parameter increments that shrink like the square root of the layer step, and gets an explicit stochastic differential equation as the limit, which keeps its dependence on the input. It went as far as a theorem at initialization with smooth activations and a non-explosive limit; it stops at the finite width and the fixed terminal time, and raises the doubly infinite limit — where the order of the limits and the relative speed of convergence could affect the dynamics — as future work, backed only by a simulation over several combinations of the depth and the width.
- **Continuum training dynamics at fixed width** ([[feng2026law]]). Trains an inverse-depth residual network by depth-rescaled gradient flow and proves a law of large numbers and a central limit theorem around a self-consistent continuum training dynamics. It went as far as the trained network in the depth limit at a fixed width and a fixed training-time interval; it stops at the fixed width and the rescaled flow, and says nothing about the joint limit or about an unrescaled network.
- **Averaging over depth and a common limit model** ([[chaintron2026infinite]]). Treats the depth as the time of a stochastic approximation, so that the neurons of many blocks average out even if each block is narrow ([[Averaging over depth brings a trained residual network close to its mean ODE at any block width]]). Networks of every hidden dimension are then compared with one [[Gaussian mean ODE]] by a stability estimate for gradient descent. It went as far as the joint limit of the trained network with an explicit error; it stops at a fixed number of steps, at blocks divided by the depth, and before attention and normalization layers.
- **Expansion in the learning rate and in the inverse input dimension** ([[narovlansky2026early]]). Computes the output of an infinitely wide and deep residual network after one, two and three gradient steps, and orders its terms by powers of the input dimension. It went as far as which part of the target is learned first; it stops at few steps and has no error bounds, and it takes its limits one after the other.
- **Tensor programs for the width limit of any architecture** ([[yang2020tensor]]; [[yang2021feature]]). Computes the infinite-width limit of any standard architecture, attention and layer normalization included, and classifies which width parametrizations learn features. It went as far as the deterministic tangent kernel limit for transformers at initialization; it stops at a fixed depth because it says nothing about the depth limit: its own account of the cost of the computation is that "nonlinear activation functions and higher depth face computational difficulties exponential with training time" ([[yang2021feature]], Section 8), a statement about training time, not about depth.