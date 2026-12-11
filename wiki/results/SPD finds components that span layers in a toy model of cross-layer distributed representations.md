---
type: result
summary: In a toy model of cross-layer distributed representations, SPD finds one parameter component per input feature whose subcomponents span both or all three MLP layers, and one output component that spans all the layers.
rigor: empirical
provenance: published
source: "[[bushnaq2025spd]]"
locator: "Section 3.4"
assumes: ["[[Sparse uniform feature inputs]]", "[[Toy model of cross-layer distributed representations]]", "[[Stochastic reconstruction objective]]", "[[Stochastic Parameter Decomposition (definition)]]"]
unreported: [initialization, regime]
about: ["[[Parameter decomposition]]"]
review: draft
---

In the [[Toy model of cross-layer distributed representations]], a residual MLP computes $100$ (resp. $102$) piecewise-linear functions of sparse features with neurons spread over two (resp. three) layers, so a mechanism for one function uses neurons in more than one layer. Stochastic Parameter Decomposition (SPD) finds one subcomponent per input feature in the input matrices of the layers: for each feature the subcomponents span the layers and together compute that feature's function, while the subcomponents of the output matrices all co-activate as a single component spread over all the layers. The paper reports sensitivity to random seeds in the two- and three-layer cross-layer models, possibly due to an unfavorable random initialization. [[braun2025apd]] reports that its two-layer results have more imperfections than its one-layer case, and [[bushnaq2025spd]] report that APD struggled to decompose a model with more than two layers due to hyperparameter sensitivity, while SPD succeeds.

```quote
In the two-layer model, the MLP input matrices $W^{1}_{\text{in}},W^{2}_{\text{in}}$, which each have shape ($\text{d\_mlp}\mathbin{=}25$, $\text{d\_embed}\mathbin{=}1000$), are decomposed into $100$ components that each compute the functions for one of the input features, using neurons spread over both MLP layers. The MLP output matrices $W^{1}_{\text{out}},W^{2}_{\text{out}}$ are decomposed into a single rank $50$ component. Notably, however, this component is now spread over both layers (Figure 12). [...] In the three-layer model, the MLP input matrices $W^{1}_{\text{in}},W^{2}_{\text{in}},W^{3}_{\text{in}}$, which each have shape ($\text{d\_mlp}\mathbin{=}17$, $\text{d\_embed}\mathbin{=}1000$), are likewise decomposed into $102$ components all spread over 3 layers, and the MLP output matrices $W^{1}_{\text{out}},W^{2}_{\text{out}},W^{3}_{\text{out}}$ are decomposed into a single rank $51$ component spread over all three layers (Figure 13).
```

## Method

The target models are [[Toy model of cross-layer distributed representations|residual MLPs]] of the compressed-computation task with the $50$ neurons split across two blocks of $25$ and with $51$ neurons split across three blocks of $17$. SPD is run on every input and output weight matrix; a subcomponent is assigned to a feature by its causal importance on that feature's one-hot input, and the components are found by clustering the subcomponents that co-activate. The match between a learned subcomponent and the target is measured by the neuron contributions of each — the elementwise product of how strongly a neuron reads from the feature and how strongly its output influences that feature's label — plotted against each other for the target and for the subcomponent.

## Remarks

- The result is an empirical observation on toy models with a known ground truth, not a theorem.
- The paper reports the two- and three-layer results as sensitive to random seeds and says the best causal importance functions for arbitrary models may need more expressivity than one function per subcomponent.
- The output component is read as one rank-$m$ identity component: the subcomponents of the output matrices co-activate for every input, so they belong to a single parameter component rather than to one per feature.
- The source writes the input matrices `W_{\text{in}}^{l}`; the wiki's notation for the matrices of the compressed-computation model is in [[Toy model of compressed computation]].