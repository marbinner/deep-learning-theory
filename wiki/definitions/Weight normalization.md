---
type: definition
kind: object
family: normalization
summary: "Reparametrizes each weight vector of a network by a direction vector and a learned scale, so that training runs in the new parameters instead of the weights."
axis: architecture
source: "[[salimans2016weight]]"
locator: "Section 2, Eq. (2)"
normalizes-over: weights
centres: false
learned-scale: true
learned-shift: false
batch-statistics: false
review: draft
---

**Weight normalization** is a reparameterization of the weight vector of each unit of a network in terms of a direction vector and a scalar scale, so that training runs stochastic gradient descent in the two new parameters instead of in the weights. A unit still computes $\varphi(w \cdot x + b)$, with $w$ the weight vector of the unit, $x$ its input and $b$ its bias, but $w$ is not a parameter: it is expressed through a vector $v$ of the same size and a scalar $g$ as

$$w = \frac{g}{\lVert v \rVert} v ,$$

so that the Euclidean norm of the weight vector is $\lVert w \rVert = g$ whatever $v$ is, and the direction of $w$ is the direction of $v$. The parameters $v$ and $g$ are learned in place of $w$, the scale $g$ as a scalar of its own and the direction through $v$; the bias $b$ is kept as it was.

```quote
In an effort to speed up the convergence of this optimization procedure, we propose to reparameterize each weight vector $\mathbf{w}$ in terms of a parameter vector $\mathbf{v}$ and a scalar parameter $g$ and to perform stochastic gradient descent with respect to those parameters instead. We do so by expressing the weight vectors in terms of the new parameters using

$$\mathbf{w}=\frac{g}{||\mathbf{v}||}\mathbf{v}$$

where $\mathbf{v}$ is a $k$-dimensional vector, $g$ is a scalar, and $||\mathbf{v}||$ denotes the Euclidean norm of $\mathbf{v}$. This reparameterization has the effect of fixing the Euclidean norm of the weight vector $\mathbf{w}$: we now have $||\mathbf{w}||=g$, independent of the parameters $\mathbf{v}$. We therefore call this reparameterizaton weight normalization.
```

> [!notation]
> - $v$ — the direction parameter of a weight vector: a vector whose direction is the direction of $w$.
> - $g$ — the scale parameter of a weight vector: the Euclidean norm that the reparameterization gives $w$.

## Remarks

- The reparameterization changes the gradient. The gradient of the loss with respect to $v$ is the gradient with respect to $w$, scaled by $g/\lVert v \rVert$ and projected onto the complement of $w$, so the update to $v$ has no component along the current weight vector; the source derives this and reads it as bringing the covariance of the gradient closer to the identity ([[salimans2016weight]], Section 2.1).
- Under plain gradient descent without momentum the norm $\lVert v \rVert$ grows monotonically, since the update is orthogonal to the current weight vector and $v$ is proportional to it; the factor $g/\lVert v \rVert$ that scales the update therefore falls as the gradients are noisy and the effective learning rate stabilizes, which the source reports makes the method robust to the choice of learning rate ([[salimans2016weight]], Section 2.1). The source states that this does not hold strictly for optimizers with a separate learning rate per parameter, such as Adam, or with momentum, and that qualitatively the same effect is found there.
- For a network of a single layer whose inputs are whitened, normalizing the pre-activations of a mini-batch is equivalent to normalizing the weights: the mini-batch mean of the pre-activations is zero and their standard deviation is the norm of $v$. For deeper networks the equivalence does not hold in general, and the source presents the method as a cheaper and less noisy approximation to [[Batch normalization (definition)]] ([[salimans2016weight]], Section 2.2).
- Weight normalization does not fix the scale of the activations across layers as batch normalization does, so the source initializes the elements of $v$ from a normal distribution with mean zero and standard deviation 0.05 and then sets $b$ and $g$ from the statistics of one mini-batch, so that every pre-activation starts with zero mean and unit variance ([[salimans2016weight]], Section 3).
- The source also introduces mean-only batch normalization, which subtracts the mini-batch mean of the pre-activations without dividing by their standard deviation, and reports that the two combined reach a test error of 7.31% on CIFAR-10, the lowest in its table ([[salimans2016weight]], Sections 4 and 5.1).
- The source writes the weight vector as `w`, the direction parameter as `v` and the scale as `g`, which this note keeps. It writes the dimension of the weight vector as `k`; the note names no dimension, because in this wiki $d$ is the input dimension and $k$ is an index or a count.
