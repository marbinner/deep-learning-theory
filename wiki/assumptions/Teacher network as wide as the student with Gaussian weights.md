---
type: assumption
summary: "The labels are the noiseless outputs of a fixed two-layer network with the width, activation and readout of the trained one and with independent standard normal first-layer weights."
axis: target
source: "[[zhou2026mesoscopic]]"
locator: "Section II.1, Eq. (1)"
uses: ["[[Teacher-student setup (definition)]]"]
models: ["[[Teacher-student setup]]", "[[Committee machine]]"]
review: draft
---

The labels are the outputs of a teacher network of width $m$,

$$y = \frac{1}{\sqrt{m}} \sum_{i=1}^m \varphi\!\left(\frac{\langle w_i^\star, x \rangle}{\sqrt{d}}\right),$$

where all entries of the teacher weights $w_i^\star$ are independent standard normal variables. There is no label noise. The student has the same width and the same activation.

```quote
where ${\mathbf{W}}^{0}\in\mathbb{R}^{k\times d}$ is the fixed first-layer weight matrix with i.i.d. standard Gaussian entries; the labels are noiseless. [...] The student network possesses the same architecture and produces the prediction
```

> [!notation]
> - $w_i^\star$ — the first-layer weight vector of the $i$-th teacher neuron.

## Remarks

- When the width grows with the input dimension, the target has a number of features that also grows. It is then not a multi-index model with a fixed number of directions.
- All teacher neurons have the same weight in the target, so no neuron is more important than another.
