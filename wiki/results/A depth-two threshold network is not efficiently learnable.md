---
type: result
summary: Under the average-case assumption of Daniely, Linial and Shalev-Shwartz, no polynomial-time algorithm learns a depth-two threshold network of superconstant size over the Boolean cube, even in the realizable case.
rigor: proved
kind: corollary
provenance: published
source: "[[livni2014computational]]"
locator: "Corollary 1"
assumes: ["[[Distribution-free Boolean inputs]]", "[[Realizable labels from the hypothesis class]]", "[[Threshold network (definition)]]", "[[Number of neurons growing without bound]]"]
independent-of: [algorithm, initialization, objective]
quantity: ["[[Classification error]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Hardness of learning neural networks]]"]
review: draft
---

Let the inputs be [[Distribution-free Boolean inputs|drawn from an arbitrary distribution]] on the Boolean cube $\{0,1\}^d$, and let the labels be given by a target in the hypothesis class, so that perfect predictions are possible ([[Realizable labels from the hypothesis class]]). Let the hypothesis class be the [[Threshold network (definition)|threshold networks]] of depth $t\ge 2$ and a number of neurons that grows without bound ([[Number of neurons growing without bound]]). Then, under the average-case complexity assumption of Daniely, Linial and Shalev-Shwartz (2014), no algorithm that runs in time polynomial in $d$ and returns a classifier evaluable in time polynomial in $d$ learns the class with classification error at most $\alpha$ and confidence $1-\delta$: for every such algorithm there is a distribution over the cube on which its classification error exceeds $\alpha$ with probability greater than $\delta$.

```quote
For every $t\geq 2,n=\omega(1)$, the class $\mathcal{N}_{t,n,\sigma_{0,1}}$ is not efficiently learnable (under the complexity assumption given in [12]).
```

> [!notation]
> - $\alpha$ — the error the learner must stay below: its classification error must be at most this value.
> - $\delta$ — the failure probability: the statement holds with probability at least $1-\delta$.

## Proof

The source reduces the problem to learning intersections of halfspaces. A depth-two threshold network with $k$ hidden units computes the conjunction of $k$ threshold functions, so its hypothesis class contains the class of intersections of $k$ halfspaces with integer weights of polynomial size (Theorem 2). Klivans and Sherstov (2006) show that this class is not efficiently learnable when $k$ is a constant power of $d$ under a cryptographic assumption, and Daniely, Linial and Shalev-Shwartz (2014) extend the result to $k$ growing without bound under their average-case assumption (Section 3 and Corollary 1). If a class is not efficiently learnable, every class that contains it is not either, which gives the corollary.

## Remarks

- The result is a worst-case statement over the data distribution: it says that no efficient algorithm succeeds on every distribution, not that a particular algorithm fails on a particular one.
- The assumption is not the existence of one-way functions alone; the source names the average-case assumption of Daniely, Linial and Shalev-Shwartz (2014), and says that the earlier cryptographic hardness of Klivans and Sherstov (2006) gives the result for a constant power of $d$ hidden units.
- The source's `n` is the number of neurons, not the number of training examples; this note writes the size in words to avoid the clash with the wiki's $n$.
- The corollary also covers sigmoidal and ReLU networks whose input weights are unbounded, and the same networks with an $\ell_1$ bound of order $d$ on each neuron (Corollary 2).
