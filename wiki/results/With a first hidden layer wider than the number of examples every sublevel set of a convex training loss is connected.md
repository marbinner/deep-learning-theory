---
type: result
summary: For a deep network with a strictly monotonic piecewise-linear-type activation, a first hidden layer of at least the number of examples plus one, and narrowing layers above, every sublevel set of a convex training loss is connected.
rigor: proved
kind: theorem
provenance: published
source: "[[nguyen2021note]]"
locator: "Theorem 3.1"
assumes: ["[[Distinct training inputs]]", "[[Strictly monotonic activation onto the real line]]", "[[Activation that is not a combination of its own shifts]]", "[[A first hidden layer wider than the number of examples and narrowing layers above it]]", "[[A convex loss]]"]
independent-of: [target, initialization, algorithm, regime]
supports: ["[[The low-loss region of a trained network is one connected component]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Mode connectivity]]"]
review: draft
---

Train a fully connected network on $n$ [[Distinct training inputs|distinct inputs]], with any labels, by a training loss that is [[A convex loss|convex]] in the network's outputs. Its activation is [[Strictly monotonic activation onto the real line|strictly monotonic onto the real line]] and [[Activation that is not a combination of its own shifts|not a combination of its own shifts]], as a Leaky-ReLU is. Suppose [[A first hidden layer wider than the number of examples and narrowing layers above it|the first hidden layer has at least $n + 1$ units and the layers above it strictly narrow]]. Then:

- for every threshold $\tau$, the sublevel set $\{\theta : \mathcal{L}(\theta) \le \tau\}$ is connected;
- every non-empty connected component of every level set $\{\theta : \mathcal{L}(\theta) = \tau\}$ is unbounded.

So the loss has no bad local valleys, and its global minima, when they exist, lie in one connected valley.

> [!notation]
> - $\tau$ — a threshold on the training loss.

```quote
Consider an $L$-layer network. Let Assumption 1.1 and Assumption 1.2 hold. Suppose that $\boxed{n_{1}\geq N+1}$ and $n_{2}>\ldots>n_{L}.$ Then every sublevel set of $\Phi$ is connected, and every non-empty connected component of every level set of $\Phi$ is unbounded.
```

## Proof

The source proves it in its Section 3, building on [[nguyen2019connected]].

1. Take two points of a sublevel set. A path of constant loss that changes only the first two layers (Lemma 2.2, from Lemma 5.2 of the 2019 paper) moves each of them to a point where the matrix of first-layer activations on the training inputs has full rank $n$.
2. With the second point fixed, the first-layer weights of the first point are made equal to those of the second, one unit at a time, along paths on which the outputs do not change. For unit $k$:
   - there is a later unit whose activations on the training inputs are a combination of those of the units before it, because there are more than $n$ units;
   - that unit's output weight is moved onto the others without changing the outputs, and the unit is made a copy of unit $k$;
   - the copy takes over unit $k$'s output weight;
   - unit $k$, whose output weight is now zero, moves to its target first-layer weights in a straight line.

   This is where one unit more than $n$ is needed.
3. Once the two points share their first layer, its activations are fixed data for the layers above. Those data have full rank, so the case of linearly independent inputs applies (Theorem 3.2 of the 2019 paper). That case gives a path within the sublevel set between the two upper parts.

## Remarks

- [[nguyen2019connected]] proved the same conclusion with a first hidden layer of $2n$ units (its Theorem 5.1). The note lowers the width to $n + 1$. With one unit fewer, connectivity can fail for two-layer networks: [[With one hidden layer no wider than the number of examples the global minima can be disconnected]].
- The activation condition excludes the [[ReLU]], whose range is not the whole real line. The theorem is about fully connected networks with more first-layer units than training examples. The networks on which [[draxler2018essentially]] observed paths of low loss are convolutional networks, ResNets and DenseNets trained on CIFAR10 and CIFAR100, outside this setting. So the result supports the conjecture in a strongly over-parameterized fully connected setting, not in the setting where it was observed.
- The source writes the number of training examples as `N`, the widths as `n_k` and the loss as `Φ`; this wiki writes $n$, $m_l$ and $\mathcal{L}$.
