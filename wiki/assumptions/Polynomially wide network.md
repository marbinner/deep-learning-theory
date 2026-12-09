---
type: assumption
aliases: [Sufficiently wide network, Large finite width]
summary: The width is finite and exceeds a polynomial, which the result gives, in the other sizes of the problem.
axis: regime
source: "[[cao2021understanding]]"
locator: "Theorem 4.2"
review: draft
---

The width $m$ of the network is finite and large: it exceeds a bound that a result under this condition states, a polynomial in such sizes as the number of training examples, the number of training steps, the inverse of the accuracy that is asked for and the inverse of the smallest eigenvalue that matters.

```quote
For any $\epsilon,\delta>0$ and integer $k$, if $n\geq\widetilde{\Omega}(\epsilon^{-2}\cdot\max\{(\lambda_{r_{k}}-\lambda_{r_{k}+1})^{-2},M^{4}r_{k}^{2}\})$, $m\geq\widetilde{\Omega}(\mathrm{poly}(T,\lambda_{r_{k}}^{-1},\epsilon^{-1}))$, then with probability at least $1-\delta$, Algorithm 1 with $\eta=\widetilde{\mathcal{O}}(m^{-1}\theta^{-2})$, $\theta=\widetilde{\mathcal{O}}(\epsilon)$ satisfies
```

## Remarks

- [[Wide hidden layers]] is the limit of infinite width. This condition is on a network of finite width, and the bound says how wide is wide enough.
- At such a width, with a suitable initialization and a small learning rate, the parameters stay close to their initial values during training: the lazy regime of [[Two-layer ReLU network in the lazy regime]].
