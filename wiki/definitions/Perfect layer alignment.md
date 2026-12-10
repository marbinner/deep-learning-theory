---
type: definition
kind: property
aliases: [Perfect PRH alignment, Perfect alignment of two layers]
summary: Two layers of two networks measure the distance between every pair of their inputs the same way, up to one common positive factor on the inner products.
axis: architecture
source: "[[ziyin2025proof]]"
locator: "Definition 1"
uses: ["[[Representational similarity matrix]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let $q$ and $\rho$ be two layers, one of each of two networks, and let the inputs of the two networks be paired, so that every input of the first has one input of the second that pairs with it. The two layers are **perfectly aligned** if there is a constant $s > 0$ such that for every pair of inputs of each network,

$$s \, q(u)^\top q(v) = \rho(u')^\top \rho(v') ,$$

where $u$ and $v$ are the paired inputs of the first network and $u'$ and $v'$ the paired inputs of the second. The two layers then induce the same similarity structure on their inputs, up to the scale $s$: the [[Representational similarity matrix|representational similarity]] of one is a positive multiple of that of the other on the paired inputs. When every pair of layers of two networks is perfectly aligned, the two networks satisfy the **perfect platonic representation hypothesis**.

```quote
Two layers $h_{A}$ and $h_{B}$ are said to be (perfectly) aligned if there exists a constant $c_{0}$ such that for any $x_{1}^{A},\ x_{1}^{B},\ x_{2}^{A},\ x_{2}^{B}$, [...] The meaning of this definition is that when satisfied, the two models really encode the distance relationships between two different data points in the same way. [...] When two networks reach a perfect alignment between every possible pair of hidden layers, we say that these two networks satisfy the “Perfect” PRH.
```

> [!notation]
> - $q$, $\rho$ — a layer of each of the two networks, a function from the inputs of its network to a vector of features; the source writes both as `h`.
> - $u$ — an input of the first of the two networks; $u'$ is its paired input of the second.
> - $v$ — a second input of the first network; $v'$ is its paired input of the second. Every input of one network is paired with one of the other, as one event observed in two modalities would be.
> - $s$ — the constant by which the inner products of one layer are scaled to equal those of the other; the source writes it as `c_{0}`.

## Remarks

- The source writes the layers as `h_{A}` and `h_{B}`, the inputs as `x_{1}^{A}`, `x_{2}^{A}`, `x_{1}^{B}`, `x_{2}^{B}` and the constant as `c_{0}`; this note rewrites them so that the subscripts carry only the labels of the two networks, writes the two layers as $q$ and $\rho$ because the wiki already gives those letters other meanings, and reads the constant as positive, as the equality forces for a non-degenerate representation of real-valued layers.
- The source reads this definition as corresponding to the centered kernel alignment of [[huh2024platonic]] at its maximum value of $1$ (Section 2 of the source).
- Perfect alignment of every pair of layers is a property of the pair of networks; for the model the source solves, stochastic gradient descent makes all the networks it trains mutually aligned, so that there a solution can be called platonic on its own (Remark after its Definition 1).
- The definition is an idealization: real measurements report alignment scores well below its maximum ([[huh2024platonic]], Section 6).