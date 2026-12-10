---
type: result
summary: In a two-pathway deep linear network with linear targets, a gating deficit to one pathway over the first epochs leaves every feature learned by the other pathway, in the continuous-time limit and in the simulations.
rigor: heuristic
provenance: published
source: "[[kleinman2024critical]]"
locator: "Section 3.2 and Figures 1 and 2"
assumes: ["[[Deep multi-pathway linear network]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Small initialization of the weights]]", "[[Targets are a linear map of the inputs]]", "[[Whitened inputs]]", "[[Early gating deficit on one pathway]]"]
shows: []
quantity: []
uses: []
models: ["[[Deep linear network]]"]
architectures: []
review: draft
---

Consider a [[Deep multi-pathway linear network]] with two pathways, trained on the [[Squared loss|squared loss]] on targets that are a linear map of the inputs ([[Targets are a linear map of the inputs]]) with whitened inputs ([[Whitened inputs]]) and a [[Small initialization of the weights|small initialization]], and impose a [[Early gating deficit on one pathway|gating deficit]] to one pathway over the window of epochs $[0, t_1]$ that starts at the beginning of training. Then every feature of the target ends up learned by the other pathway: in the continuous-time limit of the update equation, the composite map of the deprived pathway stays near zero and the composite of the other pathway converges to the whole generating map; in the finite-sample simulations of the source, stochastic gradient descent on a depth-4 network with 100 units per layer shows the same split, with the ordinary pathway "winning the competition" (Figure 2, left). Without a deficit the features split between the two pathways, and a deficit applied late, after the features are learned, leaves the split unchanged; a deficit applied in the middle of training affects only the modes that were not yet learned (Figure 2, middle and right). The effect grows with the depth of the pathways (Figure 1).

```quote
In particular, an early gating deficit (epoch 0 to 150; left) to pathway "B" leads to all features being learned in the other pathway ("A").
```

## Derivation

In the limit of infinitely many i.i.d. samples the loss depends on the weights only through the pathway composites, and the continuous-time limit of the update gives the differential equations (Eqs. (5) to (8) of the source): for each singular value of the input-output correlation matrix, one scalar equation per pathway in the scales of its final and of its intermediate matrices, with the difference of their squares constant during training. A gating deficit to one pathway freezes its equations over the window, so its modes stay at their initial values while the modes of the other pathway grow; the modes are learned in order of their magnitude, so the early deficit lets the other pathway take every mode before the deprived one can start. Integrating these equations with the step size of the source matches the stochastic-gradient-descent dynamics before, during and after the deficit (Figure 2). The source reports no proof that the discrete-time runs with a deficit follow the equations exactly; the match is numerical, over the runs it shows.

> [!notation]
> - $t_1$ — the epoch at which the early gating deficit ends: the deficit runs over the epochs from the start of training to $t_1$.

## Remarks

- The result is exact in the continuous-time limit on the infinite-sample loss and numerical on the finite-sample runs, so it is heuristic rather than proved; the source states no theorem about it.
- The deficit is a condition on the run, not on the setup: the same network and data give the split outcome when the deficit starts early and the unchanged outcome when it is applied after the features are learned.
- The source reports the same early-only sensitivity in nonlinear networks with tanh and ReLU activations (Figures 11 and 12), and a stronger effect at greater depth (Figure 1); the depth dependence follows from the exponent on the scale of the intermediate matrices in the equations of the scalar modes, which grows with the depth of a pathway.