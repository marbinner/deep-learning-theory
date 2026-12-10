---
type: definition
kind: object
summary: A linear network whose output is the sum of the outputs of two parallel deep linear pathways, each a product of its own weight matrices.
axis: architecture
source: "[[kleinman2024critical]]"
locator: "Section 3.1, Eqs. (1) to (3)"
models: ["[[Deep linear network]]"]
review: draft
---

A **deep multi-pathway linear network** with two pathways produces the output

$$y = \Big(\prod_{d=1}^{D_{\mathrm{a}}} W_{\mathrm{a}}^{d} + \prod_{d=1}^{D_{\mathrm{b}}} W_{\mathrm{b}}^{d}\Big) x ,$$

where $x$ is the input, the two pathways have depths $D_{\mathrm{a}}$ and $D_{\mathrm{b}}$ — the numbers of their weight matrices — $W_{\mathrm{a}}^{d}$ is the $d$-th weight matrix of the first pathway (and likewise $W_{\mathrm{b}}^{d}$ for the second), and the product of all the weight matrices of a pathway, in order from the input to the output, is its composite map. The composite map of the network is the sum of the two pathway composites, so the network computes a linear map; its training loss is not convex in the entries of the weights.

```quote
We consider a multipath linear network (Shi et al., 2022) where the output ${{\bf y}}$ is produced by propagating an input ${{\bf x}}$ through multiple pathways $\mathcal{P}=\{a,b\}$ as follows:
```

> [!notation]
> - $D_{\mathrm{a}}$, $D_{\mathrm{b}}$ — the depths of the two pathways: the numbers of weight matrices of each.

## Remarks

- The source writes the pathway composite as $\Omega_p$ and the composite of the network as $\Omega$, with the pathway index $p$ running over the two pathways; this note writes the two composites as the two products above because $\Omega$ is reserved for the asymptotic notation of [[General mathematical notation]].
- The source takes the squared error loss on a training set (Eq. 4 of [[kleinman2024critical]]); with whitened inputs the loss is minimized when the composite of the network equals the input-output correlation matrix of the data.
- With one pathway the model is a [[Deep linear network (definition)|deep linear network]]; the pathways compete for the output, and the competition is what the gating deficits of the source probe.