---
type: result
summary: For a deep linear network of width one with independent unit-variance starting weights, gradient descent with high probability needs a number of iterations exponential in the depth to come within a constant of the optimum.
rigor: proved
kind: theorem
provenance: published
source: "[[shamir2019exponential]]"
locator: "Theorem 1"
assumes: ["[[Deep linear network of width one]]", "[[Lipschitz cost of the product that needs a product below minus one half]]", "[[Independent unit-variance scalar weights with mean absolute value below one]]", "[[Gradient descent (definition)]]", "[[Depth tending to infinity at a fixed width]]"]
independent-of: [data, target]
supports: ["[[Deep plain networks have exponentially low convergence rates]]"]
models: ["[[Deep linear network]]"]
about: ["[[Deep linear network]]"]
review: draft
---

Take a [[Deep linear network of width one|deep linear network of width one and depth $L$]], trained by [[Gradient descent (definition)|gradient descent]] on a [[Lipschitz cost of the product that needs a product below minus one half|Lipschitz cost of the product of its weights that is lowest only at a product below $-1/2$]]. Start from [[Independent unit-variance scalar weights with mean absolute value below one|independent weights of mean zero and variance one]], such as standard Gaussian ones. There are constants, independent of the depth, with the following property. For any learning rate $\eta$ up to $\mathrm{e}^{cL}$, with probability at least $1 - \mathrm{e}^{-\Omega(L)}$ over the start, gradient descent needs at least $\mathrm{e}^{\Omega(L)}$ iterations to come within a constant of the optimum. This is a statement about the [[Depth tending to infinity at a fixed width|depth growing at a fixed width]] of one.

```quote
The following holds for some positive constants $c,c^{\prime}$ independent of $k$: Under Assumptions 1 and 2, if gradient descent is ran with any step size $\eta\leq\exp(ck)$, then with probability at least $1-\exp(-\Omega(k))$ over the initialization, the number of iterations required to reach suboptimality less than $c^{\prime}$ is at least $\exp(\Omega(k))$.
```

> [!notation]
> - $c$ — the constant in the bound on the learning rate, independent of the depth.

## Proof

The source proves it in its Section 5.1. A constant share of the starting weights is, with overwhelming probability, small enough that the product of any constant share of them is exponentially small in the depth. The gradient with respect to one weight is the derivative of the cost times the product of all the other weights, so it is exponentially small at the start. The main step of the proof shows that it stays exponentially small at every point within a bounded distance of the start, although the gradient is not Lipschitz there. The start is a constant away from the optimum, since the optimum needs a product below $-1/2$. With exponentially small steps, gradient descent needs exponentially many of them to get there.

## Remarks

- The source writes the depth as `k` and the cost as `f`.
- The same lower bound holds when every weight starts within a small power of $1/L$ of one, the analogue of the identity initialization of a residual network (the source's Theorem 2): [[Gradient descent on a deep linear network of width one from a near-identity start needs a number of steps exponential in the depth]]. There, gradient descent shrinks the weights until their product is exponentially small, and stays in that flat region until one weight changes sign. A number of iterations exponential in $L$ up to logarithmic factors also suffices, for the squared loss with a negative target (its Theorem 3).
- How this bears on [[Deep plain networks have exponentially low convergence rates]], in this wiki's reading: it is a proof of the conjectured mechanism, a convergence time that grows exponentially with the depth of a network without shortcuts, in the simplest such network. That network is far from the convolutional networks with batch normalization of the conjecture's source. Width one forces the product of the weights through zero when it changes sign. In its experiments with $25 \times 25$ matrices, the source sees exponential growth from Xavier starts, but it reports that the phenomenon is not common across the other objectives it tried (its Section 4).
