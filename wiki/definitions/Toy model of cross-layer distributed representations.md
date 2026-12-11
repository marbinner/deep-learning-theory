---
type: definition
kind: object
summary: A residual MLP with its neurons split across two or three layers, trained to compute more piecewise-linear functions of its features than it has neurons.
axis: architecture
source: "[[braun2025apd]]"
locator: "Section 3.3"
review: draft
---

The **toy model of cross-layer distributed representations** is the [[Toy model of compressed computation]] with its $m$ neurons spread over several residual MLP blocks instead of one: the two-block case, with $25$ neurons in each of the two MLPs, is braun2025apd's toy model of cross-layer distributed representations, and bushnaq2025spd add a three-block case with $51$ neurons over three MLPs and $102$ input features. Each block has an input and an output weight matrix, and the task and the labels are as in the toy model of compressed computation. The model computes each of its functions with neurons that live in more than one layer.

```quote
We extend the model and task used in the previous section by adding an additional residual MLP layer (Figure 9). [...] our $50$ MLP neurons are now split across layers, with $25$ in each of the two MLPs.
```

## Remarks

- [[bushnaq2025spd]] apply SPD to the two-block model and to a three-block model that spreads $51$ neurons over three MLPs to compute functions of $102$ input features, and report that APD struggled to decompose a model with more than two layers due to hyperparameter sensitivity while SPD succeeds.
- The source writes the embedding and unembedding `W_{E}` and `W_{U}` and the residual stream width `d_{\rm resid}`; the toy model of compressed computation translates them to $E$ and $d_{\mathrm{resid}}$.
- The two-block model has $100$ input features and the three-block model $102$; the output matrices of the source are decomposed into a single component that spans all the blocks, which the source reads as one rank-$m$ identity component.
- The two sources call the setting by two names: [[braun2025apd]] call the two-block case a toy model of cross-layer distributed representations, and [[bushnaq2025spd]] add a three-block case.