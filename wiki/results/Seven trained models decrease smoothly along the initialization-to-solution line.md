---
type: result
summary: For seven trained models spanning several architectures, the objective generally decreases smoothly and monotonically along the initialization-to-solution line, with obstacles noted for a convolutional maxout network and an MP-DBM.
rigor: empirical
provenance: published
source: "[[goodfellow2014qualitatively]]"
locator: "Appendix B and Sections 2–5"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[Penn Treebank]]", "[[Random initialization of the network]]", "[[Training uses stochastic gradient descent usually with momentum]]"]
unreported: [objective]
uses: ["[[Monotonic linear interpolation (definition)]]", "[[Stochastic gradient descent (definition)]]"]
models: ["[[Deep linear network]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]", "[[Recurrent networks]]"]
about: ["[[Monotonic linear interpolation]]"]
shows: ["[[Monotonic linear interpolation]]"]
review: draft
---

For seven models of practical interest — including feed-forward fully connected networks with maxout, ReLU and sigmoid activations on [[MNIST]], a convolutional maxout network on [[CIFAR-10]], an MP-DBM, a dropout LSTM on [[Penn Treebank]], and a factored linear model — the training objective along the straight line

$$\theta_\alpha = (1-\alpha)\theta_0 + \alpha\theta_T, \qquad \alpha \in [0,1],$$

from a random initialization $\theta_0$ to the trained parameters $\theta_T$ is approximately convex and decreases smoothly and monotonically at the resolution of the experiments, with two exceptions noted in the source: the convolutional maxout network has a shallow barrier near initialization, and the MP-DBM has a secondary local minimum with high error within the linear interpolation, which SGD avoided ([[goodfellow2014qualitatively]], Sections 2–5 and Appendix B). For the factored linear model $y = u v x$ fitted with squared error to output $1$ at $x = 1$, the source carries out the interpolation analytically: a line from a small random initialization to a solution has a flattening near the origin and only one minimum, while a line between two global solutions crosses a barrier of higher loss even though the solutions form a connected manifold.

```quote
We have shown that, for seven different models of practical interest, there exists a straight path from initialization to solution along which the objective function decreases smoothly and monotonically, at least up to the resolution that our experiments investigated.
```

> [!notation]
> - $T$ — the end of training.
> - $\alpha$ — the interpolation coefficient, in $[0,1]$.
> - $u$ — the first scalar factor of the factored linear model.
> - $v$ — the second scalar factor of the factored linear model; the source writes the pair `w_1` and `w_2` and its loss is $(1 - uv)^2$.

## Method

Each model was trained on its benchmark (the source says training used stochastic gradient descent, usually with additional features such as momentum), and the training objective was evaluated on a grid of interpolation points $\alpha$ between what the source calls $\theta_i$ at initialization and $\theta_f$ at the end of training. The source reports the maxout network on MNIST (with and without adversarial training), ReLU and sigmoid networks on MNIST (from the Pylearn2 configurations listed in Appendix A), a convolutional maxout network on CIFAR-10, an MP-DBM on MNIST, a dropout LSTM on Penn Treebank, and the factored linear model; the source describes these as seven models of practical interest, with the factored linear model analyzed exactly rather than sampled. The paper reports that the curves are approximately convex apart from a flattening near $\alpha = 0$ (and a shallow barrier near initialization for the convolutional maxout network), and that looking outside the one-dimensional line reveals an obstacle for the adversarially trained maxout network, while the MP-DBM has a local minimum (or high-dimensional saddle) within the primary 1-D subspace that SGD avoided (Sections 4, Appendix B and Appendix C).

## Remarks

- The source describes the result as qualitative: its seven models were selected because they performed well on benchmarks, and it says more work is needed to decide whether the observation means that SGD never encounters obstacles or only that SGD works well when it does not (Section 1).
- For the factored linear model, two different global solutions are connected through the manifold $v = 1/u$, but their straight-line interpolation passes through higher loss; this is distinct from the monotonic path from initialization to a single solution (Section 5, Figures 9, 10 and 14).
- [[Large learning rates adaptive optimizers and batch normalization can break monotonic linear interpolation]] reports settings in which the monotonicity fails; [[Sufficiently wide fully connected networks satisfy monotonic linear interpolation]] gives conditions under which it holds with high probability.
