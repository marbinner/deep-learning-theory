---
type: definition
kind: property
summary: An ability is emergent if it is not present in smaller models but is present in larger models.
source: "[[wei2022emergent]]"
locator: "Section 2"
review: draft
---

An ability is **emergent** if it is not present in smaller models but is present in larger models. An emergent ability would not have been predicted by extrapolating a scaling law from small-scale models; drawn as a scaling curve, performance stays near-random until a certain critical threshold of scale is reached, and then increases to substantially above random. This qualitative change is also called a phase transition.

```quote
An ability is emergent if it is not present in smaller models but is present in larger models.
Emergent abilities would not have been directly predicted by extrapolating a scaling law (i.e. consistent performance improvements) from small-scale models.
When visualized via a scaling curve ($x$-axis: model scale, $y$-axis: performance), emergent abilities show a clear pattern—performance is near-random until a certain critical threshold of scale is reached, after which performance increases to substantially above random.
This qualitative change is also known as a phase transition—a dramatic change in overall behavior that would not have been foreseen by examining smaller-scale systems (Huberman & Hogg, 1987).
```

The definition names an observation about models and a threshold of scale, not a mechanism. It does not say what makes the ability appear, and the scale at which an ability first appears depends on a number of factors — the amount and quality of the data, and the number of parameters — and is not an immutable property of the ability (Section 2); elsewhere the paper names architecture and training procedure as further candidates (Section 5.2). [[schaeffer2023emergent]] argue that abilities judged emergent under this definition can be created by the researcher's choice of a nonlinear or discontinuous evaluation metric; see [[Emergent capabilities]].

## Remarks

- The threshold of scale is a property of the observation, not of the ability: the same task can be emergent for one model family and not for another, and can be emergent at different scales for different families ([[wei2022emergent]], Section 2).
- The paper gives no threshold for "near-random": the definition is potentially subjective, and two co-authors worked together and agreed with confidence on every task labelled emergent (Appendix A.3).
- [[schaeffer2023emergent]] re-measure the arithmetic curves of the InstructGPT/GPT-3 family with more test data and find that every model in the family, including the smallest, has above-chance accuracy.
- Few-shot performance of a task is one of the abilities the definition is applied to: [[wei2022emergent]] define an emergent few-shot ability as one where a model has random performance until a certain scale, after which performance increases to well above random (Section 3).