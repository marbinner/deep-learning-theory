---
type: definition
kind: quantity
summary: The change in a chosen score after retraining without a group, compared with the derivative as the group starts to lose weight.
source: "[[koh2019accuracy]]"
locator: "Section 2, equations (1)–(4)"
review: draft
---

To measure the **effect of removing a group of training examples**, reduce the weight of every example in a group $J$ from one to $1-u$, keeping all other weights and the regularization fixed. Write $q_J(u)$ for a scalar measurement on the refitted model, such as the loss at a fixed test example.

The actual effect is $q_J(1)-q_J(0)$. The first-order influence estimate is $q_J'(0)$, the slope at the full training set extrapolated to complete deletion.

```quote
[...] that the actual effect $\mathcal{I}^{*}_{f}(w)$ can be written as $q_{w}(1)-q_{w}(0)$. [...]
```

> [!notation]
> - $J$ — indices of the examples to remove.
> - $u$ — fraction of their weight removed, between zero and one.
> - $q_J$ — the chosen measurement as a function of that fraction.

```figure
id: group-deletion-tangent
title: From a small change of weight to removing a group
about: A schematic of the group deletion definition. The curved path shows a possible score as the group loses weight. The dashed tangent gives the first-order estimate at full deletion. The vertical gap at the right is the approximation error in this example.
frame: -1.5 .. 11.5 | -1 .. 6.5
line: (0, 0) (9, 0) | fraction of group weight removed | grey below
line: (0, 0) (0, 5.8) | | grey
line: (0, 1) (9, 2.8) | | grey dashed
curve: 0 .. 9 | 1+0.2*x+0.035*x^2 |
line: (9, 2.8) (9, 5.635) | | third
dot: (0, 1) | | grey
dot: (9, 2.8) | tangent | second below
dot: (9, 5.635) | refit | above
text: (0, -0.45) | 0
text: (9, -0.45) | 1
text: (1.5, 5.4) | score
```

## Remarks

For a fixed test prediction or test loss, the first-order estimate adds the contributions from individual examples. If the measurement is the sum of losses on the removed examples themselves, changing the group also changes the measurement. The latter requires a separate calculation for each group ([[koh2019accuracy]], Section 2.1).
