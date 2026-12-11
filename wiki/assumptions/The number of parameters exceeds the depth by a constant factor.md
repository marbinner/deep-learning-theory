---
type: assumption
aliases: [Parameters exceed the depth, A constant factor between parameters and layers]
summary: The number of parameters is larger than the number of layers by a constant factor, and the number of layers is larger than a constant.
axis: regime
source: "[[bartlett2019nearly]]"
locator: "Theorem 3"
review: draft
---

For a network with $p$ parameters and $L$ layers, the two sizes satisfy $p > C L > C^2$ for the universal constant $C$ of the lower bound: the number of parameters is more than a constant multiple of the number of layers, and the number of layers is itself more than a constant. The lower bound of [[bartlett2019nearly]] is stated only for pairs of sizes in this range.

```quote
There exists a universal constant $C$ such that the following holds. Given any $W,L$ with $W>CL>C^{2}$, there exists a ReLU network with $\leq L$ layers and $\leq W$ parameters with VC-dimension $\geq WL\log(W/L)/C$.
```

> [!notation]
> - $C$ — a universal constant, independent of the size of the network.

## Remarks

- The condition is a condition on the two sizes and on their proportion, not on how the network is trained. It says that the depth is large and that the parameters outnumber the layers by a constant factor.
- The theorem is an existence statement over architectures of these sizes, so the condition restricts the pairs of sizes for which the construction is made; it does not restrict the data, the target or the training procedure.
- This is a weaker hierarchy than [[A size hierarchy between the two sizes]], which compares the number of parameters with the number of samples; here both sizes are those of the network.