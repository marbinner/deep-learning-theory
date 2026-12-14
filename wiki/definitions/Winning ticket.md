---
type: definition
kind: object
summary: A subnetwork of a dense network, with a fixed pruning mask and the dense network's original initialization, that trained in isolation reaches minimum validation loss no later than the dense network and test accuracy at least as high.
source: "[[frankle2019lottery]]"
locator: "Section 1"
review: draft
---

Let $f(x;\theta)$ be a dense feed-forward network with parameters $\theta$, initialized at $\theta_0$, and let $\mu \in \{0,1\}^{\lvert\theta\rvert}$ be a **pruning mask**: an entry of $\mu$ is one for a weight that is kept and zero for a weight that is removed. A **winning ticket** is the subnetwork $f(x;\mu\odot\theta_0)$ whose kept weights retain their values from the original initialization. It is a winning ticket when, trained in isolation with stochastic gradient descent on the same training set with $\mu$ fixed, it reaches minimum validation loss at an iteration no later than the dense network and reaches test accuracy at least as high, while $\lVert\mu\rVert_0 \ll \lvert\theta\rvert$.

```quote
In addition, consider training $f(x;m\odot\theta)$ with a mask $m\in\{0,1\}^{|\theta|}$ on its parameters such that its
initialization is $m\odot\theta_{0}$. When optimizing with SGD on the same training set (with $m$ fixed),
$f$ reaches minimum validation loss $l^{\prime}$ at iteration $j^{\prime}$ with test
accuracy $a^{\prime}$. The lottery ticket hypothesis predicts that $\exists~m$ for which $j^{\prime}\leq j$ (commensurate training time),
$a^{\prime}\geq a$
(commensurate accuracy), and
$\lVert m\rVert_{0}\ll|\theta|$ (fewer parameters).
```

> [!notation]
> - $\mu$ — the pruning mask, a vector in $\{0,1\}^{\lvert\theta\rvert}$: one for a kept weight and zero for a removed one.
> - $P_\mu$ — the fraction of weights that the mask keeps, $P_\mu = \lVert\mu\rVert_0 / \lvert\theta\rvert$; the source calls this quantity "the sparsity of mask $m$" ([[frankle2019lottery]], Section 2, Notation).

## Remarks

- The source writes the mask as `m` and the fraction of kept weights as `P_m`. Here the mask is $\mu$ because $m$ is the width of a network in this wiki.
- The definition names the object whose existence the [[Every dense network contains a winning ticket|lottery ticket hypothesis]] asserts. The hypothesis is the claim that every dense network contains such a mask; the definition alone does not assert that one exists.
- Later work calls a subnetwork **matching** rather than a winning ticket when its surviving weights are rewound to an early training step instead of to initialization, because such a subnetwork is no longer randomly initialized ([[frankle2020linear]], Section 4.2).
