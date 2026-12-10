---
type: result
summary: A threshold network with almost-linearly many neurons and weights memorizes any dataset of points whose pairwise distances are at least delta.
rigor: proved
kind: theorem
provenance: published
source: "[[rajput2021]]"
locator: "Theorem 1"
about: ["[[Memorization capacity]]"]
assumes: ["[[Inputs separated by a minimum distance]]", "[[Threshold network (definition)]]"]
independent-of: [target, initialization, objective, algorithm, regime]
review: draft
---

Let $x_1, \dots, x_n$ be $n$ points in $\mathbb{R}^d$ that are [[Inputs separated by a minimum distance|$\delta$-separated]]: each has norm at most one and every pair is at least $\delta$ apart. There is a [[Threshold network (definition)|threshold network]] that [[Memorization of a dataset (definition)|memorizes]] them, with

$$\tilde O\left(\frac{1}{\delta} + \sqrt{n}\right) \text{ neurons and } \tilde O\left(\frac{d}{\delta} + n\right) \text{ weights},$$

where $\tilde O$ hides factors logarithmic in $n$ and $1/\delta$. Only the first layer has real weights, which are i.i.d. Gaussian; every later layer has binary or integer weights.

```quote
There exists a threshold activated neural network with ${\mathcal{O}}(\frac{\log^{2}n}{\delta}+\sqrt{n}\log^{2}n)$ neurons and ${\mathcal{O}}\left(\frac{(d+\log n)\log n}{\delta}+n\log^{2}n\right)$ weights that can memorize any dataset of size $n$ in $d$ dimensions that is $\delta$-separated.
```

## Proof

The source proves the result in its appendix, by a construction in layers (Section 5 gives the sketch). The first layer has $\tilde O(\log n / \delta)$ neurons with i.i.d. Gaussian weights and turns the inputs into binary vectors that are unique to the points: a random hyperplane separates two points at angle at least $\delta$ with probability at least $\delta/2\pi$, so $\tilde O(\log n/\delta)$ hyperplanes separate every pair with positive probability. A sparse subnetwork of threshold neurons compresses these binary vectors to length $\tilde O(\log n)$ using linear codes, simulating XOR by threshold activations. Further layers lift the compressed vectors to $\tilde O(\sqrt{n}\log^2 n)$ coordinates in which $\sqrt{n}$ of them at a time are linearly independent, so that a single neuron can memorize $\tilde O(\sqrt{n}\log^2 n)$ points with integer weights; $\sqrt{n}$ such neurons memorize the whole dataset, and a final neuron sums their outputs.

## Remarks

- The bound improves the dependence on the minimum distance from exponential, as in Vershynin (2020), to almost linear, and it does not require the points to lie on a sphere, only to have norm at most one.
- The construction is about representation: it says that a setting of the weights exists for every labelling, not that training finds it. The source states that it studies memorization only and does not discuss generalization.
- The $\tilde O(\sqrt{n})$ neurons match the lower bound of [[A separated dataset forces a threshold network to use many first-layer neurons]] up to logarithmic factors in the first layer, and the $\tilde O(n)$ weights are optimal up to logarithmic factors by the bit-complexity bound of the same paper.
