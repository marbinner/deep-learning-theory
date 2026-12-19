---
type: definition
kind: quantity
summary: "A real-valued function of an example that measures how different it is from a bag of old examples; the input the conformal algorithm ranks."
source: "[[shafer2008tutorial]]"
locator: "Section 4.1, Equation (10)"
review: draft
---

A **nonconformity measure** is a real-valued function $A(\mathcal{A}, z)$ that measures how different an example $z$ is from the examples in a bag $\mathcal{A}$ of old examples. A point predictor $\hat z(\mathcal{A})$ and a distance $\rho(z, z')$ between examples give one:

$$A(\mathcal{A}, z) := \rho(\hat z(\mathcal{A}), z).$$

The conformal algorithm produces valid prediction regions from any nonconformity measure; the regions are small only when the measure ranks the examples well.

```quote
The starting point for conformal prediction is what we call a nonconformity measure, a real-valued function $A(B,z)$ that measures how different an example $z$ is from the examples in a bag $B$. [...] A method $\hat{z}(B)$ for obtaining a point prediction $\hat{z}$ for a new example from a bag $B$ of old examples usually leads naturally to a nonconformity measure $A$. In many cases, we only need to add a way of measuring the distance $d(z,z^{\prime})$ between two examples. Then we define $A$ by $A(B,z):=d(\hat{z}(B),z).$ [...] The prediction regions produced by the conformal algorithm do not change when the nonconformity measure $A$ is transformed monotonically.
```

> [!notation]
> - $z$ — an example: an input together with its label, $(x, y)$, or a value to predict on its own.
> - $A(\mathcal{A}, z)$ — the nonconformity measure: how different the example $z$ is from the examples in the bag $\mathcal{A}$.
> - $\mathcal{A}$ — a bag of old examples, the examples seen so far, without a fixed order. The source writes it `B`; this wiki writes it $\mathcal{A}$ because the letter $B$ is the batch size ([[Notation for training]]) and $\mathcal{B}$ is the squared bias ([[Notation for losses and risks]]).
> - $\hat z(\mathcal{A})$ — the point prediction for a new example, made from the bag $\mathcal{A}$.
> - $\rho(z, z')$ — a distance between two examples. The source writes it `d`; this wiki writes it $\rho$ because the letter $d$ is the input dimension ([[Notation for data and models]]).

## Remarks

- The source writes a bag with angle brackets and the prediction as `\hat{z}(B)`; this wiki writes the bag as $\mathcal{A}$ and keeps the hat on the prediction, which marks it as computed from the sample.
- The prediction regions do not change when $A$ is transformed monotonically, so the choice of the distance $\rho$ matters less than the choice of the point predictor $\hat z(\mathcal{A})$.
- In the split conformal prediction of [[Split conformal prediction]], the score function ranks candidate labels by how badly they agree with the input, as the nonconformity measure ranks examples; the source of that page states no relation between the two objects beyond the ranking.