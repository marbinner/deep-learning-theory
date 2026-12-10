---
type: definition
kind: quantity
aliases: [number of parameters needed to fit the data]
summary: The number of parameters at which training stops fitting all of the data, as the number of parameters is reduced at fixed data.
source: "[[geiger2019jamming]]"
locator: "Section IV"
review: draft
---

For a fixed training set of $P$ examples, let $N$ be the number of parameters of a fully connected network trained with the [[Hinge loss]] from a proper initialization. The **number of parameters needed to fit the data**, written $N^\star$, is the value at which the loss obtained after training approaches zero as $N$ is increased: the source states that for $N$ very small the loss after training stays positive, and that at $N^\star$ the loss approaches zero. The source locates $N^\star$ empirically, by decreasing the width at fixed depth until the network no longer classifies all the data.

```quote
We proceed as follows: we build a network with a number of weights $N$ large enough for it to be able to fit the whole dataset without errors. Next, we reduce the number of weights by decreasing the width $h$ while keeping the depth $L$ fixed, until the network cannot correctly classify all the data anymore within the chosen learning time. We denote this transition point $N^{*}$.
```

> [!notation]
> - $N$ — the number of parameters of the network, or of its effective degrees of freedom when the two differ.
> - $P$ — the number of training examples.
> - $N^\star$ — the number of parameters at which the loss obtained after training approaches zero as $N$ is increased: the location of the transition; for smaller $N$ the loss stalls at a positive value.
> - $h$ — the width: the number of neurons in each hidden layer.
> - $C_0$ — the fraction of negative eigenvalues of the second part of the Hessian of the loss.

## Remarks

The companion paper [[spigler2020jamming]] predicts $N^\star(P) \le P/C_0$, where $C_0$ is the fraction of negative eigenvalues of the second part of the Hessian; for rectified linear units $C_0 = 1/2$, giving $N^\star \le 4P$. The location depends mildly on the dynamics, as the critical density of the jamming of particles does.
