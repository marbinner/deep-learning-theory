---
type: definition
kind: procedure
summary: Stochastic gradient descent whose gradient at every step is taken on the training labels after a fresh independent noise term has been added to each of them.
axis: algorithm
source: "[[damian2021label]]"
locator: "Algorithm 1"
review: draft
---

**Label-noise stochastic gradient descent** (label-noise SGD) is [[stochastic gradient descent (definition)|stochastic gradient descent]] in which the label of every example in the batch is perturbed by a fresh independent noise term before the gradient is taken. It starts from parameters $\theta_0$ and at step $t$ draws a batch of $B$ examples and, for each example $i$ in it, an independent noise term $\xi_i$ with mean zero and variance $\sigma^2$, and moves

$$\theta_t = \theta_{t-1} - \eta \, \frac{1}{B} \sum_{i \in \text{batch}} \nabla_\theta \, \ell\bigl(f(x_i; \theta_{t-1}), \, y_i + \xi_i\bigr),$$

where the sum is over the batch, $\eta$ the learning rate and $\ell$ the loss on one example. The noise is drawn again at every step and is not kept between steps.

> [!notation]
> - $\xi_i$ — the fresh noise added to the label of example $i$ at a step of label-noise stochastic gradient descent.

```quote
Algorithm 1 SGD with Label Noise

Input: $\theta_{0}$, step size $\eta$, noise variance $\sigma^{2}$, batch size $B$, steps $T$

for $k=0$ to $T-1$ do

Sample batch $\mathcal{B}^{(k)}\subset[n]^{B}$ uniformly and label noise $\epsilon^{(k)}_{i}\sim\{-\sigma,\sigma\}$ for $i\in\mathcal{B}^{(k)}$.

Let $\hat{\ell}_{i}^{(k)}(\theta)=\frac{1}{2}\left(f_{i}(\theta)-y_{i}-\epsilon^{(k)}_{i}\right)^{2}$ and $\hat{L}^{(k)}=\frac{1}{B}\sum_{i\in\mathcal{B}^{(k)}}\hat{\ell}_{i}^{(k)}$.

$\theta_{k+1}\leftarrow\theta_{k}-\eta\nabla\hat{L}^{(k)}(\theta_{k})$

end for
```

## Remarks

- The definition fixes the noise only by its mean and variance. [[damian2021label]] draw it from the two-point distribution on $-\sigma$ and $\sigma$; [[blanc2020implicit]] use bounded noise of constant variance, and their theorem states unit variance.
- The noise is added to the label and not to the parameters or the gradient, so it enters the update multiplied by the gradient of the model with respect to its parameters. That is what makes its effect depend on the model, unlike isotropic gradient noise.
- The batch is drawn anew at every step. With the whole training sample as the batch the iteration is gradient descent on a perturbed objective at every step.