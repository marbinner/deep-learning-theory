---
type: definition
kind: procedure
summary: A training procedure that changes the network parameters along the negative of a gradient of the loss, from a given initialization.
axis: algorithm
source: "[[malach2019deeper]]"
locator: "Corollary 4"
review: draft
---

**Gradient-based training** is any procedure that starts from an initialization and updates the parameters of a network by steps proportional to the negative gradient of the training or population loss, with the learning rate and the stopping rule as parameters. The procedure may use the full gradient or an estimate of it.

```quote
Any gradient-based algorithm trying to learn a neural-network
of depth $t$ and width $k$,
with initialization and loss described in Theorem 5,
returns a network with error $\frac{1}{2}$
w.p $\geq 1-\delta$.
```

## Remarks

- The source names the class of gradient-based algorithms but does not define it formally; the definition here is the reading the corollary needs: an update that follows a gradient of the loss from the stated initialization.
- The source's statement is for the initialization of Theorem 5 and the hinge loss on the population; it does not cover training procedures that do not follow the gradient, such as Gaussian elimination on a parity or a random search.
- The class includes stochastic gradient descent, because an estimate of the gradient is a gradient-based update; the paper analyses the population gradient and argues that stochastic gradient steps are highly unlikely to converge to a solution with error better than $1/2$ when that gradient is exponentially small.
