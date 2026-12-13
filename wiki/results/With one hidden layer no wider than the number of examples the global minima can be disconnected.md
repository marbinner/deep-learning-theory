---
type: result
summary: A two-layer network with at most as many hidden units as training examples, fitting labels of which that many are linearly independent, has a disconnected set of global minima.
rigor: proved
kind: theorem
provenance: published
source: "[[nguyen2021note]]"
locator: "Theorem 4.1"
assumes: ["[[One hidden layer no wider than the number of examples]]", "[[Activation that is not a combination of its own shifts]]", "[[Linearly independent labels of as many examples as hidden units]]", "[[Realizable labels from the hypothesis class]]", "[[Squared loss]]"]
independent-of: [data, initialization, algorithm, regime]
contradicts: ["[[The low-loss region of a trained network is one connected component]]"]
models: ["[[Two-layer network]]"]
about: ["[[Mode connectivity]]"]
review: draft
---

Take a network [[One hidden layer no wider than the number of examples|with one hidden layer of $m \le n$ units]], with an activation [[Activation that is not a combination of its own shifts|that is not a combination of its own shifts]], as every piecewise linear activation with two or more pieces is. Suppose the labels have [[Linearly independent labels of as many examples as hidden units|a set of $m$ examples with linearly independent label vectors]], and that the network [[Realizable labels from the hypothesis class|can fit the training data exactly]]. Then the set of global minima of the training loss is disconnected.

So the region of lowest loss is not one connected component, for every activation of this kind, and for every such dataset.

```quote
Consider a two-layer network where the width of the hidden layer satisifes $n_{1}\leq N.$ Let Assumption 1.2 hold. Let $(X,Y)$ be some training data such that the following conditions are satisfied: (i) there exists $n_{1}$ samples indexed by the subset $\mathcal{I}\subseteq[n_{1}]$ with $\left|\mathcal{I}\right|=n_{1}$, such that $\left\{Y_{i:}\right\}_{i\in\mathcal{I}}$ are linearly independent, (ii) the network can fit perfectly the training data, i.e. $\exists\theta=(W_{1},b_{1},W_{2})\textrm{ s.t. }\sigma(XW_{1}+\mathbf{1}_{N}b_{1}^{T})W_{2}=Y.$ Then, the set of global minima of $\Phi$ is disconnected.
```

## Proof

The source proves it in its Section 4.

1. At a global minimum the network fits the data. On the $m$ chosen examples, the $m \times m$ matrix of hidden activations, times the output weights, equals the matrix of their labels. The labels are linearly independent, so that matrix of activations is invertible, and its determinant is not zero.
2. Exchanging two hidden units gives another global minimum. It exchanges two columns of the matrix, so its determinant changes sign.
3. A path of global minima between the two points would carry a continuous determinant from one sign to the other, which would vanish somewhere on the path. That is impossible.

## Remarks

- The proof uses only that the global minima are the parameters that fit the data exactly. It holds for any loss that is minimal exactly where the outputs equal the labels, of which the squared loss is the standard case.
- The conditions ask for at least as many outputs as hidden units, and for data that the network fits exactly. The result is a counterexample to the conjecture taken for every network: the region of lowest loss can be disconnected. It does not show that the networks on which [[draxler2018essentially]] observed paths of low loss, convolutional networks, ResNets and DenseNets on CIFAR10 and CIFAR100, have disconnected low-loss regions. Nor does it say anything about thresholds above the minimum.
- With one hidden unit more than examples, and the other conditions of [[With a first hidden layer wider than the number of examples every sublevel set of a convex training loss is connected]], every sublevel set is connected. So for two-layer networks the width $n + 1$ cannot be lowered in general.
- The source writes the width as `n_1`, the number of training examples as `N` and the loss as `Φ`; this wiki writes $m$, $n$ and $\mathcal{L}$.
