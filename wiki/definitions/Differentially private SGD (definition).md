---
type: definition
kind: procedure
summary: Stochastic gradient descent that clips each per-example gradient, adds Gaussian noise to the average, and accounts for the privacy cost of its steps.
axis: algorithm
source: "[[abadi2016deep]]"
locator: "Section 3.1, Algorithm 1"
review: draft
---

**Differentially private SGD** is stochastic gradient descent on a training objective $\mathcal{L}$ in which, at every step $t$, a lot of $B$ examples is drawn independently with probability $q = B/n$, the gradient of the loss on each example in the lot is clipped to Euclidean norm at most $G$, the clipped gradients are averaged, Gaussian noise of scale $\sigma G / B$ is added to every coordinate of the average, and the parameters move by $-\eta_t$ times the noisy average:

$$\theta_{t+1} = \theta_t - \eta_t \left( \frac{1}{B} \sum_{i \in B_t} \frac{g_t(x_i)}{\max\bigl(1, \lVert g_t(x_i) \rVert / G\bigr)} + \mathcal{N}\Bigl(0, \frac{\sigma^2 G^2}{B^2} I\Bigr) \right),$$

where $g_t(x_i)$ is the gradient of the loss on example $x_i$ at $\theta_t$ and $B_t$ is the lot. The privacy cost of the steps is accumulated by a privacy accountant.

```quote
At each step of the SGD, we compute the gradient
$\nabla_{\mathbb{\theta}}\mathcal{L}({\mathbb{\theta}},x_{i})$ for a random subset of examples,
clip the $\ell_{2}$ norm of each gradient, compute the average, add
noise in order to protect privacy, and take a step in the opposite direction of this
average noisy gradient.
```

> [!notation]
> - $q$ — the sampling probability of a lot: the lot size divided by the number of training examples.
> - $G$ — the bound on the norm of the gradient of the loss with respect to the parameters.
> - $g_t(x_i)$ — the gradient of the loss on example $x_i$ at the parameters $\theta_t$.

## Remarks

- The source writes `L` for the lot size and calls the group a lot, to distinguish it from the computational batch. The wiki writes $B$, the batch size, and uses it for the lot over which the average and the noise are taken.
- Clipping each gradient at $G$ bounds the influence of one example on the average, which is what makes the Gaussian noise enough to hide it; see [[Gradient clipping (definition)]].
- The source's Algorithm 1 outputs the parameters and computes the overall privacy cost with a privacy accountant. Its moments accountant gives the guarantee of Theorem 1: with a large enough noise scale, which grows with the sampling probability and the square root of the product of the number of steps and the logarithm of the reciprocal of the failure probability, and falls with the privacy parameter, the procedure is differentially private for a privacy parameter up to a constant times the square of the sampling probability times the number of steps.
- The noise scale $\sigma$ and the clipping threshold $G$ are hyperparameters of the procedure, not part of the definition of differential privacy. The learning rate, the number of steps and the lot size are those of the training run.
