---
type: assumption
summary: The inputs have norm at most one, and the target is a bias-free ReLU network with bounded weights.
source: "[[malach2020proving]]"
locator: "Section 1.2 and Theorem 2.1"
assumes: ["[[Inputs in the unit ball]]", "[[ReLU target network with bounded weights]]"]
review: draft
---

What is asked of the problem, as distinct from the network that is pruned:

- the inputs are [[inputs in the unit ball]];
- the target is a [[ReLU target network with bounded weights]].

## Remarks

The network that is pruned has conditions of its own, which a result names beside these: its architecture, its initialization, its depth and its width.
