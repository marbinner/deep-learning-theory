---
type: result
summary: "For all p and L with p > C L > C^2 there is a ReLU network with at most p parameters and L layers whose VC dimension is at least p L log(p/L)/C."
rigor: proved
kind: theorem
provenance: published
source: "[[bartlett2019nearly]]"
locator: "Theorem 3"
assumes: ["[[Piecewise linear network (definition)]]", "[[The number of parameters exceeds the depth by a constant factor]]"]
independent-of: [data, target, initialization, objective, algorithm]
quantity: ["[[VC dimension (definition)]]"]
models: []
architectures: []
review: draft
---

Let $C$ be the universal constant of the theorem. For all integers $p$ and $L$ with $p > C L > C^2$, there is a ReLU network with at most $L$ layers and at most $p$ parameters whose VC dimension is at least

$$\frac{p \, L \log(p/L)}{C} .$$

> [!notation]
> - $C$ — a universal constant, independent of the size of the network.

```quote
There exists a universal constant $C$ such that the following holds. Given any $W,L$ with $W>CL>C^{2}$, there exists a ReLU network with $\leq L$ layers and $\leq W$ parameters with VC-dimension $\geq WL\log(W/L)/C$.
```

## Proof

In the source, Section 2, by the bit-extraction technique. The network selects one of several binary numbers and extracts one of its bits, where the digits encode an arbitrary labelling of a set of inputs; refining the extraction to read a block of bits at a time and choosing the block length of order $\log(p/L)$ gives the bound (Theorem 9).

## Remarks

- The source writes the number of parameters as `W` and the number of layers as `L`; here the parameters are $p$.
- The statement is an existence statement: it exhibits a network architecture for each pair of sizes. It does not say that every network with at most $p$ parameters and $L$ layers has VC dimension that large.
- The condition $p > C L > C^2$ is the range in which the construction is stated; it is a condition on the sizes of the network, not on how it is trained.
- Together with the upper bound, the theorem gives that the largest VC dimension of a piecewise linear network with $p$ parameters and $L$ layers lies between a constant times $p L \log(p/L)$ and a constant times $p L \log p$.