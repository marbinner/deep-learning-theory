---
type: conjecture
summary: The part of parameter space where the training loss stays below a low threshold forms one single connected component, so minima are not isolated points.
status: open
provenance: published
source: "[[draxler2018essentially]]"
locator: "Section 1 and Section 5"
about: ["[[Mode connectivity]]"]
review: draft
---

Let $\mathcal{L}$ be a training loss and $\tau$ a low threshold. [[draxler2018essentially]] conjecture that the set of parameter vectors where the loss stays below that threshold,

$$\{\theta \in \mathbb{R}^p : \mathcal{L}(\theta) \le \tau\} ,$$

is one single connected component, so that the minima that training reaches from different random initializations are points on one connected manifold of low loss rather than the bottoms of distinct valleys. The conjecture is supported by the empirical paths of [[draxler2018essentially]] and of [[garipov2018loss]], and it is not proved for any network that is trained in practice.

> [!notation]
> - $\tau$ — the threshold: the level of the loss below which the region is considered.

```quote
In this work, we conjecture that neural network loss minima are not isolated points in parameter space, but essentially form a connected manifold. [...] More precisely, we argue that the part of the parameter space where the loss remains below a certain low threshold forms one single connected component.
```

## Remarks

- The source states the conjecture with no conditions on the loss, the architecture, the data or the threshold, and names no setting for it; the tables of what is known leave it in a row of its own.
- The support is empirical: ten minima per architecture for several CNN, ResNet and DenseNet architectures on CIFAR-10 and CIFAR-100 ([[draxler2018essentially]], Section 4), and the paths of [[garipov2018loss]], are evidence for it, not a proof. The authors write that a formal proof is complicated by the loss depending on the training set and on the architecture ([[draxler2018essentially]], Section 5).
- In [[draxler2018essentially]] the conjecture follows the observation that the computed paths between minima have essentially no barrier; it is stated for neural network loss minima in general, not for one architecture. A condition the support rests on is that training reaches the minima at all: [[Training reaches a low training loss]] says what training returns, and the conjecture is about the region those returns bound.
- The source writes the parameter vector as `x` and the loss as `L`; they are $\theta$ and $\mathcal{L}$ here.
- Two proved results bound the conjecture from both sides, both from [[nguyen2021note]]. For fully connected networks with a strictly monotonic activation onto the real line, a first hidden layer with more units than training examples and narrowing layers above, every sublevel set of a convex loss is connected: [[With a first hidden layer wider than the number of examples every sublevel set of a convex training loss is connected]]. For two-layer networks with at most as many hidden units as examples, the global minima can be disconnected: [[With one hidden layer no wider than the number of examples the global minima can be disconnected]]. Neither concerns the networks on which the paths were observed.
