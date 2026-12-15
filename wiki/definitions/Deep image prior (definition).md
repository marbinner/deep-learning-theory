---
type: definition
kind: procedure
axis: algorithm
summary: Fitting an untrained convolutional generator, applied to a fixed random input tensor, to a single degraded image by minimizing a task-dependent data term over its parameters.
source: "[[ulyanov2020deep]]"
locator: "Section 2, Eq. (2)"
review: draft
---

In an [[image restoration task]], the **deep image prior** is the procedure that represents the image as the output $f_\theta(z)$ of a network with parameters $\theta$ on a fixed random input tensor $z$, and minimizes the data term over the parameters instead of the pixels:

$$\theta^\star = \arg\min_\theta E\bigl(f_\theta(z); x_0\bigr), \qquad x^\star = f_{\theta^\star}(z).$$

The minimization starts from a random initialization of the parameters $\theta$ and uses an optimizer such as gradient descent. The parameters of the network are not trained on any dataset before this fit: the only data, besides the architecture of the generator, is the single observed image $x_0$.

```quote
In this work, we drop the explicit regularizer $R(x)$ and use instead the implicit prior captured by the neural network parametrization, as follows:
[...]
$$\theta^{*}=\operatornamewithlimits{argmin}_{\theta}E(f_{\theta}(z);x_{0}),\qquad x^{*}=f_{\theta^{*}}(z)\,.$$
[...]
The (local) minimizer $\theta^{*}$ is obtained using an optimizer such as gradient descent, starting from a random initialization of the parameters $\theta$ (see fig. 2). Hence, the only empirical information available to the restoration process is the noisy image $x_{0}$.
```

> [!notation]
> - $z$ — the fixed random input tensor that the generator maps to an image.

## Remarks

- The source writes the generator output as `x=f_{\theta}(z)`, the minimizer as `\theta^{*}` and the restored image as `x^{*}`; this wiki writes the minimizer $\theta^\star$ and the image $x^\star$, and leaves $x_0$ for the observed image.
- The source observes that optimizing the code $z$ is also possible but does not do so in the experiments; $z$ is a fixed randomly initialized tensor there (Section 2).
- With a fixed number of optimization iterations, the source describes the procedure as a projection onto the images that a network with parameters not too far from initialization can produce (Section 2.1).
