---
type: result
summary: "Across Boolean-gate MLPs of hidden width 2 to 5, median circuit interpretations rise from 38 to 910,000 and median minimal mappings from 8 to 3,700; none has a unique circuit interpretation."
rigor: empirical
provenance: published
source: "[[meloux2025everything]]"
locator: "Section 4.1.1, Figure 3"
assumes: ["[[Binary inputs with additive Gaussian noise]]", "[[Boolean logic-gate targets]]", "[[Multilayer perceptron for Boolean gates]]", "[[Mean squared error]]"]
unreported: [initialization, algorithm]
excludes: ["[[Identifiability of an explanation]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Circuits and mechanistic interpretability]]"]
review: draft
---

In [[Multilayer perceptron for Boolean gates|Boolean-gate multilayer perceptrons]] with hidden width $k$ ranging from 2 to 5, trained on [[Boolean logic-gate targets|2-input Boolean logic gates]] from [[Binary inputs with additive Gaussian noise|binary inputs with added Gaussian noise]] to a [[Mean squared error|mean squared loss]] below $n_{\mathrm{g}} \times 10^{-3}$, the number of computational abstractions rises with network size. The median number of circuit interpretations grows from 38 to 910,000, and the median number of perfect minimal mappings grows from 8 to 3,700, between $k = 2$ and $k = 5$. Less than 2% of the trained networks have exactly one valid minimal mapping, and no network has exactly one circuit interpretation. The result therefore excludes [[Identifiability of an explanation]] in this family of networks.

```quote
In both cases, we observe that the number of computational abstractions found significantly increases with network size, with median values growing from 38 to 910,000 in the circuit-first method and from 8 to 3,700 in the algorithm-first approach. Less than 2% of the trained networks contain exactly one valid minimal mapping, and no network contains exactly one circuit interpretation.
```

## Method

The experiment generates a multilayer perceptron with layer sizes $(2, k, k, n_{\mathrm{g}})$, trains it on binary samples with added Gaussian noise until its mean squared loss is below $n_{\mathrm{g}} \times 10^{-3}$, and enumerates explanations under both strategies for widths $k = 2$ to 5 (Section 4.1.1). The circuit-first search counts perfect circuits and consistent logic-gate interpretations for each; it restricts the search to circuits with two inputs and one output per target gate and with sparsity greater than 0.3, which the paper says makes both circuit and interpretation counts lower bounds. The algorithm-first search counts perfectly aligned algorithms and perfect minimal mappings for each. Networks with no valid mapping or interpretation are excluded from Figure 3. The paper reports that the number of computational abstractions increases significantly with network size in both strategies.

## Remarks

The source does not report the optimizer, learning rate, initialization or number of training examples in the main text. The paper adds that in a multiple-task experiment with fixed hidden width 3, the number of interpretations decreases significantly as the number of target gates rises from 1 to 4 and changes no longer significantly beyond that (Section 4.1.2), and that a reduced MNIST MLP with layer sizes (784, 128, 128, 3, 3, 3, 1), trained on the digits 0 and 1, yields 3,209 valid circuits in its extracted last three layers (Section 4.3).
