---
type: assumption
summary: The input that multiplies the product of weights along each path is its own independent standard normal variable, so that different paths share no input.
axis: data
source: "[[choromanska2015loss]]"
locator: "Section 3.3, \"Input\""
review: draft
---

The input attached to a path through the network is an independent standard normal variable for each path, and the variables of different paths are independent of each other and of the activation variables. This is not the input of a network, where one input unit feeds every path that leaves it: it is the fully decoupled model that the source substitutes for the network, and it is the assumption under which the loss becomes a sum of independent terms.

```quote
We assume each input $X_{i,j}$ is a normal random variable such that $X_{i,j}\sim N(0,1)$.
Clearly the model contains several dependencies as one input is associated with many paths in the network.
That poses a major theoretical problem in analyzing these models as it is unclear how to account for these dependencies.
In this paper we instead study fully decoupled model [De la Peña and Giné, 1999], where $X_{i,j}$’s are assumed to be independent.
```

## Remarks

- The source writes the input of a path `$X_{i,j}$`, indexed by the input unit and the path. This wiki gives it no letter.
- The source says why the assumption is a change of model and not a step towards a proof of something about networks: no description of the optimization problem exists for a network with dependencies, with or without the independence assumption ([[choromanska2015loss]], Section 3.3).
- The paths are also assumed to be equally likely to be active, and the source assumes the independence of the `$X$`'s and the `$A$`'s; that part is a condition on the architecture and is stated with [[Reduction image with equally likely paths and uniform weights]].
