---
type: assumption
summary: A test prompt is a class-conditional Gaussian mixture with balanced clean labels, a possibly different mean radius and independent label flips.
axis: [data, target]
source: "[[frei2024trained]]"
locator: "Section 3.2, test-time in-context examples"
review: draft
---

At test time, for each example $i=1,\dots,M$ of a fresh task, the clean label $\tilde y_i$ is uniform on $\{-1,1\}$, the observed label $y_i$ equals $\tilde y_i$ with probability $1-\rho$ and $-\tilde y_i$ with probability $\rho$, the class mean $\mu$ is drawn uniformly from the sphere of radius $\tilde r$, the noise vector $z_i\sim\mathcal{N}(0,\Lambda)$, and the input is

$$x_i = \tilde y_i\mu + z_i.$$

The variables $\tilde y_i$, $\mu$ and $z_i$ are mutually independent. The test prompt may have a different length $M$ and mean radius $\tilde r$ from pretraining.

```quote
We assume for $i=1,\dots,M$,

- 1.

$\tilde{y}_{i}\sim\mathsf{Unif}(\{\pm 1\})$.

- 2.

$y_{i}=\tilde{y}_{i}$ w.p. $1-p$ and $y_{i}=-\tilde{y}_{i}$ w.p. $p$ (label flipping noise).

- 3.

$\mu\sim\tilde{R}\cdot\mathsf{Unif}(\mathbb{S}^{d-1})$.

- 4.

$z_{i}\sim\mathsf{N}(0,\Lambda)$ and $x_{i}=\tilde{y}_{i}\mu+z_{i}$.

We assume the random variables $\tilde{y}_{i},\mu,z_{i}$ are all mutually independent. We allow for the size of the cluster mean $\tilde{R}$ at test-time to potentially be different than the size of the cluster mean $R$ from the pretraining data, and indeed we shall see in Theorem 4.1 below that we can permit a smaller $\tilde{R}$ than what we require for $R$. Also note that we allow for a potentially different sequence length at test-time ($M$) than was observed during training ($N$); prior work in the linear regression setting showed that the transformer’s behavior can depend quite differently on $M$ vs. $N$ [ZFB24].
```

> [!notation]
> - $M$ — the number of test-time labelled examples in the prompt; the source writes it `M`.
> - $\rho$ — the probability that an observed label is flipped; the source writes it `p`, which this wiki reserves for the number of parameters.
> - $\tilde y_i$ — the clean label of test example $i$.
> - $\mu$ — the class-mean vector of the test task.
> - $\tilde r$ — the radius of the sphere on which the test class mean is drawn; the source writes it `\tilde{R}`.
> - $z_i$ — the Gaussian noise vector of test example $i$.
> - $\Lambda$ — the positive-definite covariance matrix of $z_i$.
