---
type: definition
kind: procedure
family: optimizer
summary: "An outer-loop optimizer that runs any inner optimizer for k steps and then moves a set of slow weights a fraction alpha of the way to the fast weights."
axis: algorithm
source: "[[zhang2019lookahead]]"
locator: "Algorithm 1 and Section 2"
adaptive: no
momentum: moving-average
decoupled-weight-decay: no
state-per-parameter: 1
update-geometry: euclidean
review: draft
---

**Lookahead** is an outer-loop optimizer that wraps another optimizer. It keeps two sets of weights: the fast weights, which the inner optimizer updates, and the slow weights, which after every $k$ inner steps move a fraction $\alpha$ of the way to the fast weights, after which the fast weights are reset to the slow weights. Write $\theta_{t,i}$ for the fast weights after $i$ inner steps of the $t$-th outer step, with $\theta_{t,0} = \psi_{t-1}$, and $\psi_t$ for the slow weights after $t$ outer steps. Let $A(\mathcal{L}, \theta)$ be the change that one step of the inner optimizer makes at the parameters $\theta$ on a minibatch of the training objective $\mathcal{L}$. Then

$$\theta_{t,i} = \theta_{t,i-1} + A(\mathcal{L}, \theta_{t,i-1}), \quad i = 1, \dots, k, \qquad \psi_t = \psi_{t-1} + \alpha (\theta_{t,k} - \psi_{t-1}), \qquad \theta_{t+1,0} = \psi_t .$$

The slow-weights step size $\alpha$ is one scalar for all coordinates. The paper lets the inner optimizer be any standard optimizer, and leaves its inner state, such as momentum, to be kept, interpolated or reset (Section 2 and Appendix D.1).

> [!notation]
> - $\psi_t$ — the slow weights after $t$ outer updates.
> - $\alpha$ — the slow-weights step size, shared by all coordinates.
> - $A$ — the change that one step of the inner optimizer makes on a minibatch.

```quote
Lookahead maintains a set of slow weights $\phi$ and fast weights $\theta$, which get synced with the fast weights every $k$ updates. The fast weights are updated through applying $A$, any standard optimization algorithm, to batches of training examples sampled from the dataset $\mathcal{D}$. After $k$ inner optimizer updates using $A$, the slow weights are updated towards the fast weights by linearly interpolating in weight space, $\theta-\phi$. We denote the slow weights learning rate as $\alpha$. After each slow weights update, the fast weights are reset to the current slow weights value.
```

## Remarks

- The source writes the slow weights as `\phi` and the fast weights as $\theta$. This note writes the slow weights as $\psi_t$, because $\varphi$ is the wiki's activation function and `\phi` is not an accepted spelling; the quote keeps the source's letter.
- The source leaves the inner optimizer open, so the entry records no order of its own; the analysis uses [[Stochastic gradient descent (definition)|stochastic gradient descent]] and classical momentum, and the experiments wrap [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]] on CIFAR-10/100 and ImageNet, stochastic gradient descent or [[Adam]] on Penn Treebank, and [[Adam]] on the translation task, where [[Adafactor]] is also compared; the CIFAR baseline that the paper calls Adam is AdamW (Appendix C.1).
- The source shows that the slow-weight trajectory is an exponential moving average of the fast weights at the end of each inner loop, whatever the inner optimizer (Equations (1) and (2)); the family's `momentum` records that moving average, which is over the fast weights rather than over the gradients directly.
- Lookahead keeps a single additional copy of the parameters (Section 2, "Computational complexity"), which is the one tensor per parameter that `state-per-parameter` records. The state of the inner optimizer is separate and is not counted.
- The outer update is a linear interpolation in weight space, so the geometry it records is Euclidean; the inner optimizer's own geometry is that of the optimizer it wraps.
- The source's experiments use $k = 5$ and $\alpha = 0.5$ on ImageNet, and $k = 10$ with $\alpha = 0.5$ for the translation model; on CIFAR the best setting was $\alpha = 0.8$ with $k = 5$, and the method was robust to these choices (Appendix C).
