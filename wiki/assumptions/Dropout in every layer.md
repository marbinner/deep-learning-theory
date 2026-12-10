---
type: assumption
summary: Every layer of the network drops each of its units independently with a fixed probability, and the surviving activations are rescaled so that the mean preactivation is unchanged.
axis: algorithm
source: "[[schoenholz2017deep]]"
locator: "Section 3.1, eq. (10)"
review: draft
---

**Dropout in every layer** of a network with the [[Gaussian initialization of a fully connected network|Gaussian initialization]] keeps each unit of a layer independently with probability $\rho$ and sets it to zero otherwise, and divides the surviving activations by $\rho$ before the next layer, so that the preactivation is

$$z^{(l)}_j = \frac{1}{\rho} \sum_{k \in \mathcal{K}^{(l)}} W^{(l)}_{jk}\, \varphi\bigl(z^{(l-1)}_k\bigr) + b^{(l)}_j ,$$

where $\mathcal{K}^{(l)}$ is the random set of units of layer $l$ that are kept. The masks are drawn independently for two inputs passed through the network, as they are in training. The rate $\rho = 1$ is no dropout.

```quote
The mean field formalism can be extended to include dropout. The main contribution here will be to argue that even infinitesimal amounts of dropout destroys the mean field critical point, and therefore limits the trainable network depth. In the presence of dropout the propagation equation, eq. 1, becomes,

$$z_{i}^{l}=\frac{1}{\rho}\sum_{j}W^{l}_{ij}p_{j}^{l}y_{j}^{l}+b_{i}^{l}$$

(10)

where $p_{j}\sim\text{Bernoulli}(\rho)$ and $\rho$ is the dropout rate. As is typically the case we have re-scaled the sum by $\rho^{-1}$ so that the mean of the pre-activation is invariant with respect to our choice of dropout rate.
```

> [!notation]
> - $\rho$ — the probability that a unit is kept, which the source calls the dropout rate; $\rho = 1$ is no dropout.
> - $\mathcal{K}^{(l)}$ — the random set of units of layer $l$ that dropout keeps.

## Remarks

- The source finds that the variance of one input with dropout obeys the same recursion as without it with the weight variance divided by $\rho$, while the covariance of two inputs obeys a recursion of the same form as without dropout (Appendix 7.3 and 7.4). It follows that dropout behaves like a larger weight variance for the length and not for the correlation.
- Dropout is recorded on the algorithm, as [[Note types and properties]] says: "Early stopping and dropout belong to the `algorithm`." It is applied to the activations during a pass and changes neither the layers' parameters nor the loss.
