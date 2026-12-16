---
type: assumption
summary: Every input vector that a test sample feeds to a non-input component node also appears as the input to the corresponding component node in some training sample.
axis: data
source: "[[li2025theoretical]]"
locator: "Assumption 1"
review: draft
---

In the graph representation of the task of [[li2025theoretical]], each sample has input nodes and non-input component nodes paired with input vectors. The condition states that every test component input is seen in training: for every test sample and every non-input node, there is a training sample with a non-input node whose input vector equals it, or an equivalent condition holds.

```quote
If a model provably enables compositional generalization (Definition 5), then all test component inputs have been seen in training:

$\displaystyle\forall B\in\mathcal{D}_{\mathrm{test}},\forall h^{B}\in H^{B}\setminus X^{B},$

$\displaystyle\exists A\in\mathcal{D}_{\mathrm{train}},\exists h^{A}\in H^{A}\setminus X^{A}:\mathbf{h}^{A}=\mathbf{h}^{B},$

or an equivalent condition holds.
```

## Remarks

- [[li2025theoretical]] calls the assumption "Seen Test Component Inputs" and uses it only in the necessity direction of its Theorem 1; the sufficiency direction does not require it.
- The assumption is a coverage condition on the component inputs that occur in the test distribution, not on whole combinations; it decomposes the problem into in-domain subproblems for each component input. It is stated as a condition on the data, though the source phrases its necessity relative to a model that provably enables compositional generalization.
