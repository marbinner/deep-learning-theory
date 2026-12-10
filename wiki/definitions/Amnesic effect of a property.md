---
type: definition
kind: quantity
summary: The drop in a model's accuracy on its task when the linearly decodable information about a property is removed from a representation, compared with the drop from removing the same number of random directions.
source: "[[elazar2021amnesic]]"
locator: "Sections 2 and 3.3"
review: draft
---

The **amnesic effect** of a property on a model and a task is the drop in the model's accuracy on the task when the information about the property that a linear probe can recover is removed from a representation, at a chosen layer: the accuracy before the removal minus the accuracy after. It is negative when the removal improves accuracy. The source compares it with a control that removes the same number of random directions, and concludes that the property is used when the control's impact is lower, and that there is no evidence of use when the control's impact is similar or higher.

```quote
Each data point $x_{i}$ is also associated with a property of interest $z_{i}$ which represents additional information, which may or may not affect the decision of the classifier $c$.

In this work, we are interested in the change in the prediction of the classifier $c$ on the prediction $\hat{y_{i}}$ which is caused due to the removal of the property $Z$ from the representation $h(x_{i})$, that is $h(x_{i})^{\neg Z}$. [...] In order to control for the information loss of the representations, we make use of a baseline that removes the same number of directions as INLP does, but randomly. [...] If the Rand impact on performance is lower than the impact of amnesic probing for some property, we conclude that we removed important directions for the main task. Otherwise, when the Rand control has a similar or higher impact, we conclude that there is no evidence for property usage by the main task.
```

## Remarks

The property is removed by **iterative nullspace projection**: linear probes are trained to predict the property, each is read as a direction of the representation that carries it, and the directions are projected out one after another until no probe does better than majority. The source notes that only linearly decodable information is removed, and that the removal is an approximation of removing the property itself.

The effect can be measured on the accuracy or on the Kullback–Leibler divergence between the model's output distributions before and after the removal; the two are reported to show the same trend in opposite directions: a larger divergence goes with a larger drop in accuracy, so a lower divergence indicates a smaller change. A negative effect means that removing the property slightly improved accuracy.