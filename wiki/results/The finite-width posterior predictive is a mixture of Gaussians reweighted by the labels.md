---
type: result
summary: At every hidden width above the output dimension the posterior predictive of a deep linear Bayesian network with one output is a mixture of Gaussians, the prior measure over the random kernel reweighted by the labels.
rigor: proved
kind: proposition
provenance: published
source: "[[bassetti2025feature]]"
locator: "Proposition 6, with output dimension one"
assumes: ["[[Deep linear network (definition)]]", "[[Gaussian prior on the weights]]", "[[Gaussian likelihood with an inverse temperature]]", "[[Full-rank test and training inputs]]"]
independent-of: ["target", "regime", "algorithm"]
quantity: ["[[Posterior feature kernel of a Bayesian network]]"]
about: ["[[Bayesian feature learning at finite width]]", "[[Function priors at finite depth]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Take a [[Deep linear network (definition)|deep linear network]] with $L-1$ hidden layers of widths $m_1, \dots, m_{L-1}$, each of them greater than the output dimension $c = 1$, one output, [[Gaussian prior on the weights|independent Gaussian weights]] of variance $1/\tau_l$ in layer $l$, and the [[Gaussian likelihood with an inverse temperature|Gaussian likelihood]] at inverse temperature $\beta$. Let $x'$ be a test input and let the Gram matrix of the test input together with the training inputs be invertible.

Then the posterior predictive of the output at $x'$ is a mixture of Gaussians. Each component is the Gaussian that Gaussian process regression gives with the kernel

$$K(x, x') = \frac{q}{\tau^\star} \, \frac{x^\top x'}{d}, \qquad q = Q_1 \cdots Q_{L-1},$$

and the mixture is over the $L-1$ positive numbers $Q_l$, each of which has the law of the average of $m_l$ squared standard normal variables, drawn from the measure

$$p(Q \mid y) \propto \exp\Bigl(-\frac{\Phi_\beta(Q, y)}{2}\Bigr) \prod_{l=1}^{L-1} p_l(Q_l),$$

where $p_l$ is the law of $Q_l$ and

$$\Phi_\beta(Q, y) = y^\top \bigl(K(X,X) + \beta^{-1} I\bigr)^{-1} y + \log\det\bigl(I + \beta K(X,X)\bigr),$$

with $K(X,X)$ the $n \times n$ Gram matrix of $K$ on the training inputs. The first term of $\Phi_\beta$ is the quadratic form of the labels under the covariance of the kernel $K$; it is the only place where the labels enter.

> [!notation]
> - $Q_l$ — the random scale of the kernel contributed by layer $l$, the average of $m_l$ squared standard normal variables.
> - $q$ — the product of the $Q_l$, the total scale of the kernel.
> - $\tau_l$ — the inverse variance of a weight of layer $l$ under the prior.
> - $\tau^\star$ — the product of the $\tau_l$ over all the layers of the network, including the readout: the inverse variance of the whole map.
> - $\Phi_\beta$ — the exponent that reweights the mixing measure: the squared error of the kernel plus the log-determinant of the likelihood's covariance.

```quote
Let $p_{\mathrm{pred}}(\mathbf{s}_{0}|\mathbf{y}_{1:P},\mathbf{x}_{0},X)$
be the posterior predictive of
the FC-DLN and assume that
$\det(\tilde{X}^{\top}\tilde{X})>0$. Then
for every $\mathbf{s}_{0}\in\mathbb{R}^{D}$ one has
```

## Proof

In the source, Proposition 1 gives the prior as a mixture of Gaussians by conditioning on the previous layer's activations and integrating each layer's weights into a Wishart matrix, layer by layer from the readout backwards; Proposition 6 follows from Proposition 12, which completes the square in the joint Gaussian posterior of the test and training outputs and integrates out the training outputs (Appendix A.2).

## Remarks

- The source states the result for $c$ outputs; this note takes $c = 1$, where the $Q_l$ are scalars and the mixture is over $L-1$ positive numbers. For $c > 1$ the $Q_l$ are $c \times c$ positive definite matrices with a Wishart law and the kernel is multiplied by a Kronecker product. The source's `L` is its number of hidden layers, the wiki's $L-1$.
- The source writes the inverse variance of a weight of layer $l$ as `\lambda_\ell`, its product over the layers as `\lambda^*`, the width as `N_l`, the sample size as `P`, the number of layers as `L` and the output dimension as `D`; the variances of [[Gaussian prior on the weights]] are $\sigma_w^2 = 1/\tau_l$.
- The mixture is exact at every width the source covers, $\min_l m_l > c$, so here every hidden layer of width at least two; it holds whatever the sample size is, the widths entering the representation only parametrically, and the condition on the matrix of test and training inputs is the source's, making the Gaussian regression formula well defined.
- The kernel of each component is the [[Neural network Gaussian process|Gaussian process]] kernel of the network multiplied by the random factor $q$; the data leave the kernel of each component unchanged, reweight the mixing measure by $\exp(-\Phi_\beta/2)$ and enter the mean of every component through the Gaussian-regression formula. For one output the source calls this rescaling of the kernel by a scalar order parameter a scalar renormalization of the kernel; it reserves kernel shape renormalization for the multiple-output and convolutional cases, where the order parameters are matrices, a term it takes from the physics literature.
- The kernel $K$ is the kernel of the whole network's output, so it carries the inverse variance of the readout as a factor on top of the feature kernel of the last hidden layer; [[Posterior feature kernel of a Bayesian network]] leaves the readout variance out, and this statement uses the source's normalization, with $q$ the product of the hidden layers' scales.
- On [[Function priors at finite depth]]: for a deep linear Bayesian network of finite widths $m_1, \dots, m_{L-1}$ with one output under [[Gaussian prior on the weights]], within each component of the mixture the posterior predictive at a test input is Gaussian, the labels reweight the prior mixing measure over the kernel scales $Q_1, \dots, Q_{L-1}$ and enter the mean of every component, while the kernel $K$ of each component is unchanged by the data.