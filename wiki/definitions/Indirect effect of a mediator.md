---
type: definition
kind: quantity
summary: The indirect effect of a mediator is the difference in a target metric between a model as it runs and the model with the mediator set to a counterfactual value.
source: "[[mueller2024quest]]"
locator: "Section 2, Counterfactual interventions"
review: draft
---

The **indirect effect** of a mediator is the difference in a target metric between a model as it runs on an input and the model in which that mediator is set to a counterfactual value, with the model run on the same input in both cases. In a neural network the mediator is an intermediate representation between the input and the output, such as the activation of a component at one position, and the counterfactual value is a value that the mediator would not have taken without the intervention. The indirect effect of the activation of a component is what activation patching measures, with the counterfactual value taken from a run of the model on another input.

```quote
Causal mediation analysis (Pearl, 2001) provides a framework for performing counterfactual interventions and interpreting their results. Given input $X$, output $Y$, and a causal graph consisting of many intermediate nodes $V$ between $X$ and $Y$, the causal influence of an intermediate node (mediator) $V_{i}\in V$ on the output $Y$ is quantified as $V_{i}$’s indirect effect (IE; Pearl, 2001; Robins and Greenland, 1992). This metric is based on the notion of counterfactual dependence, where one measures the difference in some target metric $m$ before and after intervening on the mediator.
```

## Remarks

The counterfactual value can be taken from another input, from a mean over many inputs, from a constant such as zero, or from added noise, and the source says that these are conceptually distinct operations that uncover different kinds of components. The definition does not fix the target metric: probability, logit difference and KL divergence are three that the studies on this page use, and [[zhang2024best]] find that the choice changes which components are found. The source writes the target metric as `m`; this note does not give it a symbol, because $m$ is the width in this wiki's notation.
