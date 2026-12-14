---
type: result
summary: In four starts at width 512, the norm of the sum of the slower neurons' predictions is at most 55 per cent of the sum of their norms.
rigor: empirical
experiment: neuron-width-transition
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Fixed finite width]]", "[[Independent Gaussian weights with a common scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Effective number of contributing neurons]]"]
uses: ["[[Growth time of a neuron on tetrahedral inputs]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

On [[Tetrahedral inputs with unit labels|four unit tetrahedral inputs with label one]], train both layers of a bias-free [[Two-layer network with an output scale|two-layer network]] with sum readout and activation $\varphi(z)=z^2\tanh z$ by [[Gradient flow (definition)|gradient flow]] on half the mean [[Squared loss|squared loss]]. Use [[Independent Gaussian weights with a common scale|independent Gaussian starts]] of standard deviation $\varepsilon$. The following hold on the indicated draws.

**Predictions at a prescribed time.** At width $m=512$ and $m\varepsilon^2=0.04$, use the smallest [[Growth time of a neuron on tetrahedral inputs|growth time]] $T_{(1)}$ among the unscaled draws. Measure at $\tau=\varepsilon^2t=T_{(1)}-\varepsilon$. In each of four starts the [[Effective number of contributing neurons|effective count]] is at least $1.47$. Excluding the earliest unit, the sum of the remaining prediction norms is at least $0.20\varepsilon^2$, while the norm of their sum is at most $55$ per cent of that sum of norms.

**Predictions at a prescribed size.** At width $2048$, set $\kappa_m=8m\varepsilon^2/(\sqrt{3}\log m)$ to $0.25$ and $2$ reusing the same four new standard normal draws of the network at both settings. Stop each run when a network prediction first has magnitude $\varepsilon^2$. Divide the largest absolute prediction of any individual unit at any vertex by this threshold. In each pair the value is at least $0.33$ at the smaller setting and at most $0.40$ at the larger setting. It decreases by at least $0.20$ within every pair.

> [!notation]
> - $z$ — argument of the activation.
> - $\varepsilon$ — common initial standard deviation.
> - $\kappa_m$ — product of width and initial variance times $8/(\sqrt{3}\log m)$.
> - $\tau$ — training time multiplied by the initial variance.

## Method

Use seeds 81 through 84 for the first comparison and 121 through 124 for the second, with the wiki's random generator. Draw four standard normals per unit, output weight first. Compute the growth times before multiplying by the scale. Evaluate the growth time integral with the change of variable $u=\zeta-\delta/(4\zeta)$, where $\delta$ is the gap between the two smallest squared coordinates. Starting at the transformed lower endpoint, apply eight-point Gauss–Legendre quadrature over successive intervals with endpoint ratio $1.5$ until exceeding $10^8$ times the largest coordinate magnitude.

At each field evaluation use the full activation and the current residuals. Use steps in training time of $0.08$ divided by the largest squared parameter, with modified midpoint extrapolation to zero squared substep size from 2, 4, 6, 8 and 10 substeps. For the prescribed time shorten the last step to reach that time. Each unit contributes its vector of four predictions including the output weight. Exclude the earliest unit by growth time from both sums, and include all units in the count. For the threshold comparison check that each run starts below the threshold, then bisect the first step ending at or above it 32 times. Report extrema across seeds, computing the paired decreases before taking the minimum.

> [!notation]
> - $\zeta$ — positive variable of integration after substitution.
> - $\delta$ — difference between the two smallest squared entries of an initial draw.

## Remarks

The two comparisons measure different effects at different observation times. These finite samples illustrate the [[Width changes the effective count before it changes the first prediction on the tetrahedron|distinction between norms and signed predictions]] and test the direction of the [[The first prediction on the tetrahedron switches from one neuron to the sum of many|change at the first threshold]]. Four starts per comparison cannot establish a limiting law.
