---
type: conjecture
summary: Every dense, randomly initialized feed-forward network contains a sparse subnetwork that, trained in isolation from that initialization, matches its accuracy in no more iterations.
status: open
provenance: published
source: "[[frankle2019lottery]]"
locator: "Section 1"
uses: ["[[Winning ticket]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

Let $f(x;\theta)$ be a dense feed-forward network with parameters randomly initialized at $\theta_0 \sim \mathcal{I}$. Train $f$ with stochastic gradient descent on a training set, and suppose it reaches its minimum validation loss at some iteration with test accuracy $a$. Then there is a [[Winning ticket|pruning mask]] $\mu \in \{0,1\}^{\lvert\theta\rvert}$ such that the subnetwork $f(x;\mu\odot\theta_0)$, trained with stochastic gradient descent on the same training set with $\mu$ fixed, reaches its minimum validation loss at an iteration no later than $f$ does, reaches test accuracy at least $a$, and has $\lVert\mu\rVert_0 \ll \lvert\theta\rvert$.

```quote
More formally, consider a dense feed-forward neural network $f(x;\theta)$ with initial parameters $\theta=\theta_{0}\sim\mathcal{D}_{\theta}$.
When optimizing with stochastic gradient descent (SGD) on a training set, $f$ reaches minimum validation
loss $l$ at iteration $j$ with test accuracy $a$ . [...]
The lottery ticket hypothesis predicts that $\exists~m$ for which $j^{\prime}\leq j$ (commensurate training time),
$a^{\prime}\geq a$
(commensurate accuracy), and
$\lVert m\rVert_{0}\ll|\theta|$ (fewer parameters).
```

> [!notation]
> - $\mathcal{I}$ — the distribution from which the initial parameters are drawn.
> - $a$ — the test accuracy of the dense network at its minimum validation loss.

## Remarks

- The source writes the initialization distribution as `D_θ`; here it is $\mathcal{I}$ because $\mathcal{D}$ is the distribution of the data.
- The source states this as a hypothesis and calls it the lottery ticket hypothesis. It supports it with experiments in fully connected and convolutional networks for MNIST and CIFAR-10, and does not prove it in general.
- The source states a separate conjecture about the role of stochastic gradient descent in [[SGD seeks out a well-initialized subnetwork]]. That conjecture is not the same statement as this one: this one asserts that a winning ticket exists, while the other asserts that training finds one.
