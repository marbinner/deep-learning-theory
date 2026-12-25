---
type: assumption
summary: "At the start of training the expected loss is not above that of the best prediction that ignores the input."
axis: initialization
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-25"
about: ["[[Initialization schemes]]", "[[Information exponent]]"]
review: draft
---

The parameters $\theta_0$ at the start satisfy

$$R(\theta_0)\le\inf_{\hat y}\ \mathbb{E}\,\ell(\hat y,y),$$

where $R$ is the expected loss, and the infimum is over predictions $\hat y$ that are the same for all inputs.

> [!notation]
> - $\hat y$ — a prediction that is the same for all inputs.

## Remarks

- A network whose output is zero at the start meets the condition if zero is the best constant. For the squared loss this means that the labels have mean zero, and for the cross-entropy loss that all classes are equally frequent. The weights of the last layer may be zero for this, or units may come in pairs that cancel.
- A random network with an output of the size of the labels does not meet it: its output is uncorrelated with the labels, or nearly so, and adds to the loss.
