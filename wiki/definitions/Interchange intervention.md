---
type: definition
kind: procedure
summary: An operation on a causal model that runs it on a base input and fixes some variables to the values they take when it runs on a different source input.
source: "[[geiger2025causal]]"
locator: "Definition 49"
review: draft
---

An **interchange intervention** runs a causal model on a base input and sets a set of its variables to the values they take when the model runs on a different, source input. For source inputs $\mathbf{u}_1, \dots, \mathbf{u}_r$ and disjoint sets $\mathbf{T}_1, \dots, \mathbf{T}_r$ of variables that are not inputs, the intervention fixes each $\mathbf{T}_j$ to the values those variables take in the solution for $\mathbf{u}_j$. Running the intervened model on the base input gives a counterfactual output: what the model would output if the information at those variables came from the source input.

```quote
Let $\mathcal{M}$ be a causal model with input variables $\mathbf{X}^{\mathbf{In}}\subseteq\mathbf{V}$. Furthermore, consider source inputs $\mathbf{s}_{1},\dots,\mathbf{s}_{k}\in\mathsf{Val}_{\mathbf{X}^{\mathbf{In}}}$ and disjoint sets of target variables $\mathbf{X}_{1},\dots,\mathbf{X}_{k}\subseteq\mathbf{V}\setminus\mathbf{X}^{\mathbf{In}}$. Define the hard intervention

$$\mathsf{IntInv}(\mathcal{M},\langle\mathbf{s}_{1},\dots,\mathbf{s}_{k}\rangle,\langle\mathbf{X}_{1},\dots,\mathbf{X}_{k}\rangle)\overset{\textnormal{def}}{=}\bigcup_{1\leq j\leq k}\mathsf{Proj}_{\mathbf{X}_{j}}(\mathsf{Solve}(\mathcal{M}_{\mathbf{s}_{j}})).$$
```

> [!notation]
> - $\mathbf{u}_j$ — the $j$-th source input, a setting of the input variables.
> - $\mathbf{T}_j$ — the $j$-th set of target variables, which the intervention fixes.
> - $r$ — the number of source inputs and target sets.

## Remarks

- The name is used for the intervention on a neural network as well: the representation at a location for the base input is replaced by the representation the network creates for the source input. [[geiger2021causal]] apply the operation to networks, crediting it to earlier work rather than introducing it, and [[geiger2025causal]] defines it for any causal model as above.
- A *distributed* interchange intervention first rotates a representation, fixes the coordinates in chosen subspaces, and rotates back, so that the target is a subspace rather than a set of variables ([[geiger2024finding]], Definition 3).
- The source writes the source inputs as `s_j` and the target sets as `X_j`; this note writes them $\mathbf{u}_j$ and $\mathbf{T}_j$, because $X$ is the design matrix of the wiki.
