---
type: result
summary: Updating the residual improves the second choice from 75 to 96 correct at scale 0.03. At scale 0.15 the gain shrinks to two starts.
rigor: empirical
experiment: neuron-second-feature
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Fixed finite width]]", "[[Small initialization of the weights]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Residual growth time on tetrahedral inputs]]"]
uses: ["[[Residual growth time on tetrahedral inputs]]", "[[Growth time of a neuron on tetrahedral inputs]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

On the [[Tetrahedral inputs with unit labels|tetrahedron with unit labels]], compare two forecasts from the same initial weights. The first takes the runner-up by [[Growth time of a neuron on tetrahedral inputs|original growth time]]. The second uses the [[Residual growth time on tetrahedral inputs|updated residual]] after the first neuron grows. A correct forecast needs both the neuron and the vertex of its largest signed prediction.

On 96 fixed Gaussian starts at scale $0.03$, the first growth calculation gets the first choice right 96 times. The original runner-up favors the first vertex in 20 starts. For the **second** choice the original order gets 75 right and the residual update gets 96 right. The largest absolute relative error in the scaled time of the second crossing is at least $78\%$ for the original order and at most $0.9\%$ with the update.

On the same draws at scale $0.10$, the first forecast gets 95 right. The original second forecast gets 79 right and the updated one gets 90. At scale $0.15$ the respective counts are 95, 82 and 84. Thus the improvement shrinks from 21 correct choices to two over this range.

At each of the three scales, halving the full solver's step factor changes neither choice on any start. The maximum relative change in the second crossing time is at most $0.01\%$.

## Method

Use the [[Two-layer network with an output scale|two-layer network]] without biases, output scale one and activation $\varphi(z)=z^2\tanh z$. Draw standard normal entries in neuron order, output weight first, with seeds 201 through 232 for width eight and 301 through 364 for width twelve. Multiply by each $\varepsilon\in\{0.03,0.10,0.15\}$ for the training runs. Use the unscaled draws for both forecasts.

**Forecasts.** Compute the first growth times by the [[Matching growth times fills eight directions under gradient flow on tetrahedral inputs|growth integral quadrature]]. Use the corrected signs in the [[Residual growth time on tetrahedral inputs|residual growth calculation]] to predict the first vertex and the original runner-up's vertex. For every survivor integrate the two successive cubic fields by classical fourth-order Runge–Kutta with scaled step $0.04/\lVert q\rVert^2$, shortening the step at the switch. Use the first step endpoint with norm at least 1024 as a numerical estimate of divergence. Stop following candidates after the best time found so far. Use the largest $\alpha v^\top x_i$ at that endpoint for the vertex.

**Measurement.** Independently integrate [[Gradient flow (definition)|gradient flow]] in both layers on half the mean [[Squared loss|squared loss]]. Recompute all four residuals at every Runge–Kutta stage. For $s_j=\lVert w_j\rVert$ use physical step

$$\frac{0.30}{\max\left\{\max_j s_j^2,\ \max_j |a_j|s_j,\ \frac14\sum_j\left(\varphi(s_j)^2+a_j^2\varphi'(s_j)^2\right)\right\}}.$$

Bisect the first step crossing loss $0.45$ for 28 iterations and restart at the upper endpoint. Repeat at loss $49/122-0.01$. At each crossing choose the largest Euclidean norm of a neuron's four predictions, excluding the observed first neuron at the second crossing. Record the vertex of its largest signed prediction. Multiply physical times by $\varepsilon^2$. For timing error take the absolute difference divided by the measured second time. Repeat with numerator $0.15$ in the step, dividing the change by the finer time. Both solvers have a horizon of four scaled time units. A missing crossing fails the run.

> [!notation]
> - $\alpha$ — the rescaled output weight of a neuron in the growth equation.
> - $z$ — argument of the activation.
> - $s_j$ — input weight norm of neuron $j$.
> - $a_j$ — output weight of neuron $j$.

## Remarks

These are paired comparisons on fixed seeds. The larger scales were added after seeing the performance at $0.03$. The threshold is a probe of the [[The first residual predicts the second loss drop on the tetrahedron|small-initialization prediction]]. The proof leaves open how large a fixed decrease it covers. Neither the finite norm cutoff nor the step comparison certifies the exact divergence time.
