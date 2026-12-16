---
type: definition
kind: object
summary: "A sparse subnetwork masked at an early training step and retrained from the weights of that step rather than from initialization, reaching accuracy comparable to the dense network."
source: "[[you2020drawing]]"
locator: "Section 3 and Section 4.2"
review: draft
---

An **early-bird ticket** is a sparse subnetwork of a dense network that is masked at an early training step and trained in isolation with the mask fixed, starting from the weights $\theta_t$ at that step instead of from initialization. The source calls the dense network $f(x;\theta)$ and the masked subnetwork $f(x; \mu \odot \theta_t)$, where $\mu$ is a pruning mask; the ticket is an early-bird ticket when its accuracy after training is comparable to the accuracy of the dense network and the step at which it was drawn is much earlier than the iteration $i$ at which the dense network reaches its minimum validation loss. Unlike a [[Winning ticket|winning ticket]], an early-bird ticket keeps the weights of the early training step rather than the values at initialization.

```quote
We hypothesize that the winning tickets can emerge at a very early training stage, which we term as an Early-Bird (EB) ticket. Consider a dense, randomly-initialized network $f(x;\theta)$, $f$ reaches a minimum validation loss $f_{\rm loss}$ at the $i$-th iteration with a test accuracy $f_{\rm acc}$, when optimized with stochastic gradient descent (SGD) on a training set. [...] When being optimized with SGD on the same training set, $f(x;m\odot\theta_{t})$ reach a minimum validation loss $f^{\prime}_{\rm loss}$ with a test accuracy $f^{\prime}_{\rm acc}$, where $\theta_{t}$ denotes the weights at the $t$-th iteration of training. The EB tickets hypothesis articulates that there exists $m$ such that $f^{\prime}_{\rm acc}\approx f_{\rm acc}$ (even $\geq$), i.e., same or better generalization, with $t\ll i$ (e.g., early stopping) and a sparse $m$ (i.e., much reduced parameters). [...] Note that unlike the lottery ticket training in (Frankle & Carbin, 2019), EB Train inherits the unpruned weights from the drawn EB ticket instead of rewinding to the original initialization, as it has been shown that deeper networks are not robust to reinitializion with untrained weights (Frankle et al., 2020).
```

> [!notation]
> - $\mu$ — the pruning mask of the source's `m`, a vector in $\{0,1\}^{p}$: one for a kept weight and zero for a removed one.

## Remarks

- The source states the hypothesis as an existence statement, that there exists a mask with $t \ll i$ and few parameters whose retrained accuracy is comparable to the dense network's; the definition names the object, not the claim that one exists in every network.
- The source's `m` is written $\mu$ here because the wiki uses $m$ for width. The mask's entries mark kept channels in the source's structured pruning, and the definition applies to any mask.
