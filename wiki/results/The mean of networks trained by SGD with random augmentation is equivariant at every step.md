---
type: result
summary: "Networks of any width, started from a group-invariant distribution and trained by minibatch SGD with a random group element for every example, have an exactly equivariant mean prediction at every step, though no single network has to be."
rigor: proved
kind: theorem
provenance: published
source: "[[nordenfors2024ensembles]]"
locator: "Theorem 4.10; Theorem 4.3 for gradient flow"
assumes: ["[[Compact group acting on every layer with equivariant nonlinearities]]", "[[Admissible layers closed under the group action on the weights]]", "[[Loss invariant under a group acting on the outputs]]", "[[Weights drawn from a group-invariant distribution]]", "[[Random element of a compact group applied to every drawn example]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [target, regime]
uses: ["[[Equivariant layers of an admissible architecture]]", "[[Ensemble predictor]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[Learned equivariance]]", "[[Data augmentation theory]]", "[[Stochastic collapse]]"]
review: draft
---

Let [[Compact group acting on every layer with equivariant nonlinearities|a compact group $G$ act on every layer of a network with equivariant nonlinearities]], by $\varrho_0(g)$ on the inputs and by $\varrho_L(g)$ on the outputs. Let [[Admissible layers closed under the group action on the weights|the admissible weights be closed under the group]] and [[Loss invariant under a group acting on the outputs|the loss be invariant]]. Draw the initial weights from [[Weights drawn from a group-invariant distribution|a distribution that the group does not change]]. Train by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with [[Random element of a compact group applied to every drawn example|one random group element for every drawn example]], in orthonormal coordinates of the admissible weights and with any sequence of learning rates. Let $\bar f_t(x)=\mathbb{E}\,f(x;\theta_t)$ be the mean prediction over the random start and the random batches. Then

$$\bar f_t\bigl(\varrho_0(g)\,x\bigr)=\varrho_L(g)\,\bar f_t(x)\qquad\text{for every } g\in G,$$

for every number of steps $t$, every input $x$ and every width of the layers.

```quote
Ensembles of i.i.d invariant initialized neural networks with a $\rho$-invariant architecture space trained with mini-batch SGD with random augmentations are equivariant.
```

> [!notation]
> - $G$ — the compact group.
> - $\varrho_0(g)$, $\varrho_L(g)$ — the linear maps by which the group element $g$ acts on the inputs and on the outputs.
> - $\bar f_t(x)$ — the mean prediction at the input $x$ after $t$ steps, over the random start and the random batches.

## Proof

Section 4.2. Transforming the weights by $g$ and then taking a step has the same distribution as taking a step and then transforming, because the random group elements are uniform and the loss is invariant. So if $\theta_t$ and $g\cdot\theta_t$ have the same distribution, the same is true after the step. By induction it is true at every step. The network with weights $g\cdot\theta$ computes $\varrho_L(g)\,f(\varrho_0(g)^{-1}x;\theta)$, and taking the mean gives the claim. The proof needs the average loss of a batch to be continuously differentiable in the weights almost surely.

> [!notation]
> - $g\cdot\theta$ — the weights after the action of $g$.

## Remarks

- **The distribution is symmetric, not the network.** The theorem says that the weights $\theta_t$ and $g\cdot\theta_t$ are equally likely. It does not say that $\theta_t$ is close to $g\cdot\theta_t$, which would make the layers of this one network equivariant. For that question see [[Small batches of augmented data push the layers of a network off the equivariant set]].
- **Finite ensembles.** A mean over $M$ runs is equivariant on the orbit of an input up to an error $\varepsilon$ with probability $1-\delta$, if $M$ exceeds a constant times $\max(V/\varepsilon^2,\,\xi/\varepsilon)\,\log\bigl((c+1)\,k/\delta\bigr)$. Here $V$ bounds the variance of the prediction over runs, $\xi$ its size, $c$ is the output dimension and $k$ the number of points of the orbit, which has to be finite (Proposition 4.11, first case). The source gives no bound on $V$ for a trained network.
- **Compared with the infinite-width result.** [[A large-width deep ensemble trained with full data augmentation is equivariant]] is about finite groups, all transforms of every example, and infinitely wide layers. Here the width is finite, the transforms are drawn at random and the group can be continuous. In exchange the initialization has to be invariant under the group.
- **It says nothing about the error** of the mean prediction, and nothing about how many examples are needed.
- **What the user has to know.** The augmentation draws from the group, so the group has to be known. The architecture and the initialization need not be built for it: fully connected layers with Gaussian weights meet both conditions for every group that acts by orthogonal matrices (Example 3.5 and Lemma 4.1). Convolutional filters can fail the condition on the architecture, if the group does not map their support to itself.
- **Without the condition on the architecture** the source measures ensembles that are less invariant, but not by much for quarter turns (Section 5.1). It leaves open whether the condition is necessary.
- For gradient flow on the loss averaged over the whole group the same holds at every time (Theorem 4.3).

> [!notation]
> - $M$ — the number of runs that are averaged.
> - $V$ — a bound on the variance of the prediction over runs.
> - $\xi$ — a bound on the norm of the prediction.
> - $c$ — the output dimension.
> - $\varepsilon$, $\delta$ — the allowed error, and the allowed probability of exceeding it.
