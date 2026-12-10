---
type: framework
summary: "What happens to an infinite-width network as its width is finite: the corrections in inverse width around the limits, what they measure, and where the limits stop."
home:
  - "[[Frameworks]]"
  - "[[Training dynamics]]"
prerequisites: []
review: draft
---

> [!claim]
> At a finite width the exactly solvable infinite-width limits are approached at a measurable rate, and the distance to the limit is itself a quantity that theory bounds and experiments measure: the output of a wide network trained on the squared loss stays within $O(m^{-1/2})$ of its linearization at initialization ([[lee2019wide]]), and the distribution of a finite random network approaches its Gaussian process limit as the width grows, more slowly as the depth grows ([[matthews2018gaussian]]).

A finite network is not an infinite-width network: its output is not Gaussian at initialization, its tangent kernel moves during training, and its dynamics are not the dynamics of any kernel. The [[Infinite-width limits]] are exact statements about the limit; this page collects what is known about the way there — the corrections in inverse width that measure the distance to each limit, what they bound, what experiments measure, and where the limits stop being useful. The corrections are not one expansion but three, one per limit: a distance in distribution to the Gaussian process for the prior limit, a distance in norm to the linearization for the lazy limit, and, for the third corner of solvable theory, an exact description of a finite-width student in the large input dimension, where the width stays finite by design.

```widget
id: wide-network-output-distribution
caption: The density of the output at one input of a random ReLU network with one hidden layer of width $m$, over its random weights, against the standard normal density that [[Wide fully connected networks converge to a Gaussian process]] gives as its limit. The network has the [[Gaussian initialization of a fully connected network]] with $\sigma_w^2 = 2$ and no bias; the area is a simulation with 4000 random hidden layers of width $m$. At a small width the density has a peak at zero and heavy tails; as the width grows it approaches the bell curve. This is the distance the prior limit leaves at finite width, which [[The distance between a finite random network and its Gaussian process limit falls with width and rises with depth]] measures.
```

## The idea

The three infinite-width limits of [[Infinite-width limits]] each say that a family of networks converges to an exactly solvable object as the width grows. A finite-width correction is a statement about the gap at finite width: a bound on it, a measurement of it, or an exact description of the network for which the gap is the only error. Three kinds of statement fill the page:

- **A bound on the distance.** [[lee2019wide]] prove that a fully connected network trained by gradient descent below a critical learning rate stays within $O(m^{-1/2})$ of its linearization at initialization, in output, in parameter displacement and in tangent-kernel drift, uniformly in time as the common hidden width $m$ grows. This is the lazy limit made quantitative: the corrections to kernel gradient descent are the terms the theorem bounds.
- **A measurement of the distance.** [[matthews2018gaussian]] compare finite random networks with their Gaussian process limits by the maximum mean discrepancy and find the distance falling as the width grows, larger and falling more slowly as the depth grows. This is the prior limit made empirical.
- **An exact description at finite width.** [[goldt2020dynamics]] keep the width finite and take the input dimension to infinity instead: the learning dynamics of a two-layer student trained by online SGD follow closed ordinary differential equations to within a constant that depends on the training horizon but not on the dimension, divided by the square root of the dimension, and the final generalisation error is read off from them. Here the finite width is not a correction to a limit but the setting itself.

The three corrections share a structure: the object at finite width is the object of the limit plus a term whose size is controlled. What differs is what the term is — a distance in distribution, a distance in norm, or the whole dynamics of a network whose width does not grow.

### The prior limit: a distance in distribution

The Gaussian process of [[Wide fully connected networks converge to a Gaussian process]] is the limit of the network's output distribution at initialization. The correction is the distance between the two, and [[matthews2018gaussian]] measure it with the squared maximum mean discrepancy between samples of a finite random network and samples of its Gaussian process:

![[The distance between a finite random network and its Gaussian process limit falls with width and rises with depth]]

The measurement holds at initialization: no network is trained, and the parts of the setup the experiment does not report — the data, the target, the objective, the algorithm — are listed under `unreported`. The theorem behind it is the convergence theorem of the prior limit:

![[Wide fully connected networks converge to a Gaussian process]]

The theorem says the distance goes to zero; the measurement says how far it is at the widths and depths of the experiment. The two together are the correction: the limit tells us what the finite network approaches, the measurement tells us how fast, and both say that depth works against the approximation.

### The lazy limit: a distance in norm

The lazy limit says the trained network follows kernel gradient descent with the limiting tangent kernel. [[lee2019wide]] prove the finite-width version: below a critical learning rate, the trained network stays near its linearization at initialization, with the three discrepancies bounded by $O(m^{-1/2})$:

![[A trained network stays within O(m to the minus one half of its linearization as the width grows)]]

The theorem is asymptotic in the width: it bounds the corrections as $m \to \infty$, and says nothing about the constant at any finite width. Its content at finite width is the direction of the bound — the corrections are at most $O(m^{-1/2})$ — which the source verifies empirically: the measured change of the tangent kernel during training is bounded by $O(m^{-1/2})$ but is closer to $O(1/m)$ ([[lee2019wide]], Figure 1). The limit that the theorem corrects is the Gaussian process of training:

![[The output of a wide network trained on squared loss is a Gaussian process]]

And at finite width the linearization itself still predicts the training: the observed trajectories of fully connected, convolutional and wide residual networks agree with the closed-form dynamics of their linearization, and the dynamics predicted with the empirical kernel at initialization match the data better than those predicted with the limiting kernel ([[lee2019wide]], Section 3):

![[Finite-width networks follow the dynamics of their linearization]]

### The third corner: the width stays finite

The two corrections above expand around a limit in which the width goes to infinity. [[goldt2020dynamics]] take the opposite corner, in which the width stays finite and the input dimension grows: a two-layer student trained by online SGD on teacher data has learning dynamics captured by closed ordinary differential equations, with an error bounded by a constant times the inverse square root of the dimension, uniform in the number of examples seen:

![[The learning dynamics of a finite-width student follow closed ODEs in the large input dimension]]

This is a finite-width statement by construction: the student has a finite number of hidden units, and the exact description is in the large input dimension instead. Its final generalisation error is read off the equations, and the source uses them to show how the error depends on the width of the student — the quantity the other two corrections measure as a distance to a limit.

## A worked example

The smallest setting in which all three corrections are visible is a fully connected network with one hidden layer of $m$ ReLU units, no bias, and the [[Gaussian initialization of a fully connected network]] with $\sigma_w^2 = 2$ and $\sigma_b^2 = 0$:

$$f(x) = \frac{1}{\sqrt{m}} \sum_{j=1}^{m} a_j\, \varphi\bigl(w_j^\top x\bigr).$$

**The prior correction.** The output at one fixed input is a sum of $m$ independent contributions, so its distribution approaches a Gaussian as $m$ grows; the density at a small width has a peak at zero and heavy tails, and the approach is what the figure above shows. The same network trained by gradient descent on the squared loss has the empirical tangent kernel of [[A trained network stays within O(m to the minus one half of its linearization as the width grows)]], and the bound says the trained network stays within $O(m^{-1/2})$ of its linearization. The two corrections are not independent: the Gaussian process of training is built from the kernel at initialization, so the distance of the kernel to its limit is part of the distance of the output to its limit.

**The measurement.** The maximum mean discrepancy of [[matthews2018gaussian]] is computed for exactly this kind of network — one hidden layer of $m$ ReLU units, Gaussian weights with the width-scaled variances, no training — against its Gaussian process limit, over the three width functions of Definition 3 of the source. The distance falls as $m$ grows for each depth, and at equal units per layer it is larger for deeper networks.

**The exact description.** [[goldt2020dynamics]] keep $m$ finite — the student has a fixed number of hidden units — and take the input dimension $N$ to infinity. The student's learning dynamics follow closed ordinary differential equations to within a constant times the inverse square root of the dimension, and the final generalisation error is computed from them: for a student with both layers trained, the error falls with the number of hidden units, in contrast with the fixed-output-layer case in which it grows. The correction here is the $\sqrt{N}$ of the input dimension, not of the width: the finite width is what makes the exact description possible.

The three corrections are one picture at three widths of the question: how far a finite network is from the object the theory solves exactly.

> [!notation]
> - $a_j$ — the output weight of hidden unit $j$ in the worked example, as on the [[Infinite-width limits]] page.

## What it has explained

### What the limits miss, and by how much

The infinite-width limits are exact statements about the limit; the corrections say what they miss at finite width. For the prior limit, the Gaussian process is exact at infinite width and approximate at finite width, and the approximation degrades with depth: [[matthews2018gaussian]] measure a larger distance at equal width for deeper networks, and the source predicts that increasing the depth further would widen the gap. For the lazy limit, the trained network is a kernel method in the limit and its linearization at finite width: [[lee2019wide]] show the empirical kernel at initialization predicts the finite-width dynamics better than the limiting kernel does, because the empirical kernel differs from the limiting one by $O(m^{-1/2})$ while the kernel drifts during training by only $O(1/m)$.

### Where the finite-width corrections are exact

The corrections are not all bounds. For the teacher-student setting of [[goldt2020dynamics]], the finite-width student's dynamics are exactly the solution of closed ordinary differential equations to within a constant times the inverse square root of the dimension, and the final generalisation error follows from them — an exact description at finite width, not an approximation to a limit. The same source shows that the asymptotic error of a student with both layers trained falls with its width, in contrast with the fixed-output-layer committee machine, where it grows: the correction with width is real, and its sign depends on what is trained.

### What the corrections say about training

The lazy correction says that training at finite width is close to training in a fixed kernel, and the empirical-kernel finding says which kernel: the one at initialization, not the one in the limit. The Gaussian-process correction says that at initialization the prior of the finite network is close to the Gaussian process, and that the closeness is the one a Bayesian comparison would use: [[matthews2018gaussian]] compare the posterior of a finite Bayesian network with the posterior of its Gaussian process and find close agreement on five of the six datasets they study, the exception being the highest-dimensional one.

## Where it stops working

### The bounds are asymptotic, and the constants are not bounded

The $O(m^{-1/2})$ bound of [[lee2019wide]] says the correction vanishes as the width grows; it does not bound the constant at any finite width, and the theorem's probability is over random initialization — it holds with probability tending to one, not surely. The bound of [[goldt2020dynamics]] carries a constant depending on the training horizon, and its statement is about the expected distance between the macroscopic state and the solution of the equations, not the state itself. Neither correction is a bound that holds at every width with a known constant.

### Depth works against the prior correction

The Gaussian process approximation degrades with depth at fixed width: [[matthews2018gaussian]] measure a larger maximum mean discrepancy and a slower rate of convergence as the number of hidden layers grows, and the source predicts more difference still at substantially greater depth. The correction is therefore not uniform in the architecture: the deeper the network, the wider the gap between it and its limit.

### The corrections are measured where the limits are not tested

The experiments of the corrections run at the widths and depths of their sources: the maximum mean discrepancy experiment of [[matthews2018gaussian]] is at initialization on small networks, and the Bayesian comparison uses three hidden layers and 50 units per layer, which the source itself calls "on the small end of the range" studied in the literature. The linearization experiments of [[lee2019wide]] cover fully connected, convolutional and wide residual networks trained by gradient descent, momentum and stochastic gradient descent, but the source notes that some layers of modern networks may operate far from the linearized regime, and that the comparison of finite- and infinite-width performance is highly architecture-dependent. The corrections are statements about the settings the sources measured, not about every network.

### The finite-width corrections are not one expansion

There is no single series in inverse width that corrects every limit. The prior correction is a distance in distribution, the lazy correction a distance in norm, and the teacher-student correction an exact description at finite width in a different limit. What they share is that each is a statement about the gap between a finite network and the object the theory solves exactly, and that each is measured in the setting of its source. A general perturbative expansion in inverse width that covers all three at once is not what these sources give, and this page does not state one.

## Relation to other ideas

The corrections are the finite-width face of the three limits: the [[Infinite-width limits]] page describes what they converge to, and this page what the gap is. The prior correction belongs to the [[Neural network Gaussian process]], the lazy correction to the [[Neural tangent kernel]] and the [[Lazy and rich regimes]], and the teacher-student correction to [[Feature learning in deep non-linear networks]]. The finite-width behaviour of the trained network's accuracy is the subject of [[Trained networks approach the neural network Gaussian process as width grows]], and the corrections at finite width in the sample and dimension ratios are the subject of [[High-dimensional asymptotics]].