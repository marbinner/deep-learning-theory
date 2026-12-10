---
type: assumption
summary: Each activation is kept independently with probability rho and the layer's output is rescaled by one over rho, with rho below one.
axis: architecture
source: "[[schoenholz2017deep]]"
locator: "Section 3.1, Eq. (10)"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The forward propagation of the network includes dropout. At every layer each activation is multiplied by an independent Bernoulli mask that is one with probability $\rho$ and zero otherwise, and the layer's output is rescaled by $1/\rho$, with $0<\rho<1$.

> [!notation]
> - $\rho$ — the dropout rate: the probability with which an activation is kept.

```quote
The mean field formalism can be extended to include dropout. The main contribution here will be to argue that even infinitesimal amounts of dropout destroys the mean field critical point, and therefore limits the trainable network depth. In the presence of dropout the propagation equation, eq. 1, becomes, [...] where $p_{j}\sim\text{Bernoulli}(\rho)$ and $\rho$ is the dropout rate. As is typically the case we have re-scaled the sum by $\rho^{-1}$ so that the mean of the pre-activation is invariant with respect to our choice of dropout rate.
```

## Remarks

- The source applies dropout to the forward propagation at initialization, not to a training algorithm, so the condition is on the function the network computes. This is why it restricts the architecture here, although dropout used as a regularizer during training belongs to the algorithm.
- The masks of two different inputs are drawn independently, which is how dropout is used in practice (Section 3.1).
- The condition is about the presence of dropout at all; the source's point is that any rate below one changes the fixed point of the correlation map.
