---
type: result
summary: On two small feedforward setups, the critical points found by Newton's method concentrate on an increasing curve of the error against the index fraction, and the Hessian spectrum shifts to the left as the error grows.
rigor: empirical
provenance: published
source: "[[dauphin2014identifying]]"
locator: "Section 3 and Appendix C, Figure 1"
assumes: ["[[MNIST downsampled to ten by ten]]", "[[CIFAR-10 downsampled to ten by ten]]", "[[Saddle-free Newton method]]", "[[Stochastic gradient descent (definition)]]", "[[Newton's method]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [objective, initialization, regime]
about: ["[[Saddle points in high dimensions]]"]
review: draft
---

On a single-hidden-layer [[Multilayer perceptron|multilayer perceptron]] trained by the [[Saddle-free Newton method|saddle-free Newton method]] on [[MNIST downsampled to ten by ten]] and on three-layer tanh networks trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] on [[CIFAR-10 downsampled to ten by ten]], the [[Critical point|critical points]] found by [[Newton's method]] from points saved along the training runs and from points drawn uniformly in the unit cube concentrate on a monotonically increasing curve in the plane of the error $\varepsilon$ against the [[Index of a critical point|index fraction]] $\alpha$: the larger the error, the larger the fraction of the Hessian's eigenvalues that are negative. The distribution of the Hessian eigenvalues shifts to the left as the error increases, so that critical points of high error have more directions of negative curvature, and it has a large mode at zero at all three critical points plotted. The eigenvalues are not exactly distributed according to the semicircle, the source says, and the distribution is of the points that the Newton search converged to.

```quote
This empirical test confirms that the observations by
Bray and Dean (2007) qualitatively hold for neural networks.
Critical points concentrate along a monotonically increasing
curve in the $\epsilon$–$\alpha$ plane. Thus the prevalence of high error saddle points
do indeed pose a severe problem for training neural networks. While the eigenvalues do
not seem to be exactly distributed according to the semicircular law, their
distribution does shift to the left as the error increases.
The large mode at 0 indicates that there is a plateau around any critical
point of the error function of a neural network.
```

> [!notation]
> - $\alpha$ — the index fraction of a critical point: its index divided by the number of parameters.

## Method

In [[dauphin2014identifying]], Section 3, with the setup in Appendix C. On MNIST the source used a single-hidden-layer multilayer perceptron trained by the saddle-free Newton method, with both MNIST and CIFAR-10 downsampled to images of $10\times 10$ pixels (Section 7.1.1). The MNIST critical points were sought by Newton's method from 200 starting points: 100 from parameters at a random epoch between $0$ and $20$ of one of 20 runs of the saddle-free Newton method, with uniform noise of amplitude one of $10^{-1}$, $10^{-2}$, $10^{-3}$ or $10^{-4}$ added, and 100 from weights drawn uniformly in the unit cube. For CIFAR-10, 100 three-layer tanh networks were trained by stochastic gradient descent with different initializations for between 10 and 300 epochs, their parameters were saved at each epoch, and Newton's method was run from each saved point to a nearby critical point. At each critical point the source computed the index fraction and the spectrum of the Hessian, and plotted the critical points in the plane of the error against the index fraction and the eigenvalue distributions at three errors (Figure 1). The source does not say which loss it minimized, how wide the networks were, or how the initial parameters were distributed.

## Remarks

- The source writes the error `$\epsilon$` and the index fraction `$\alpha$`; this wiki's [[Index of a critical point]] defines the index as a count and the index fraction as that count divided by the dimension, which is the source's $\alpha$.
- The finding is a measurement on two small networks, not a theorem: the critical points are those that Newton's method converged to from the starting points that were tried, and the source says that it is the first attempt it knows of to measure these statistics of a network's error surface.
- The eigenvalue distribution is not exactly semicircular, which the source says; what it reports is that the distribution shifts to the left as the error increases and has a large mode at zero.
- The training algorithms and the critical-point search are different: the MNIST network was trained by the [[Saddle-free Newton method|saddle-free Newton method]] and the CIFAR-10 networks by [[Stochastic gradient descent (definition)|stochastic gradient descent]], while [[Newton's method]] is only the search that converged to the critical points (Appendix C).
- The error is the value of the training objective, so the curve is about the training landscape and says nothing about the test loss.
