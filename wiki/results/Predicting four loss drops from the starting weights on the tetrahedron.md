---
type: result
summary: In eight fixed starts the recursion identifies all eight third neurons and peaks and seven of the eight fourth choices.
rigor: empirical
experiment: neuron-recursive-growth
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Fixed finite width]]", "[[Independent Gaussian weights with a common scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Successive growth times on tetrahedral inputs]]"]
uses: ["[[Successive growth times on tetrahedral inputs]]", "[[The last two growth equations on the tetrahedron select uncovered vertices]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use the [[Successive growth times on tetrahedral inputs|successive growth rule]] on eight fixed Gaussian starts of a twelve-neuron network. Count a hit only if the predicted neuron and the vertex of its largest signed prediction both match the full training run at the corresponding loss crossing.

The first three crossings each give eight hits. All eight fourth events occur in both calculations by scaled time twelve. The rule gets seven fourth choices right. The maximum absolute relative timing error over the paired third and fourth crossings, **including the wrong choice**, is at most $1.5\%$.

Halving the training step factor changes neither the choices nor which crossings occur by the time limit. The maximum relative timing change over all paired crossings is at most $0.15\%$.

## Method

Use the [[Tetrahedral inputs with unit labels|four unit vertices with labels one]], a bias-free two-layer sum with activation $\varphi(z)=z^2\tanh z$, and half the mean squared error. Draw independent standard normal weights in neuron order, output weight first, with seeds 401 through 408. The forecasts use these unscaled vectors. Multiply by $0.05$ to start gradient flow in both layers.

**Prediction.** Use the [[Growth time of a neuron on tetrahedral inputs|growth integral]] for the first arrival with the [[Matching growth times fills eight directions under gradient flow on tetrahedral inputs|geometric quadrature]]. Retain every survivor's state at each switch. Use all ones before the first switch, $7/61$ at the first peak and $63/61$ elsewhere after it, then zero on the covered vertices and one elsewhere. Integrate the rescaled gradients with classical fourth-order Runge–Kutta and step $0.04/\lVert q\rVert^2$, clipping at each switch. Estimate second and third divergence by the first step endpoint of norm at least 1024. Take the peak there and use the [[The last two growth equations on the tetrahedron select uncovered vertices|one-vertex formula]] for the fourth time.

**Observation.** Use the coupled solver and step denominator of the [[Updating the residual changes which neuron grows second on the tetrahedron|second-choice experiment]] with step numerator $0.60$. Recompute all residuals at each stage. Bisect the crossing step 28 times and restart at the upper endpoint for successive loss levels $0.45$, $49/122-0.01$, $0.24$ and $0.115$. Exclude all earlier observed neurons, then take the largest Euclidean norm of an individual neuron's four predictions. All four vertices remain eligible for its peak. Multiply physical times by $0.05^2$. Stop after the fourth event or at scaled time twelve. Divide absolute timing errors by observed times. Repeat the training with numerator $0.30$ and divide timing changes by the finer times.

> [!notation]
> - $z$ — argument of the activation.
> - $q$ — rescaled four-vector of a surviving neuron.

## Remarks

The first four seeds also served as pilots. The [[Successive residuals predict all four loss drops on the tetrahedron|limit theorem]] does not give an error bound at this scale. The finite radius, time limit and step sizes are numerical choices. The initial time limit of three was extended to twelve after one forecast fell past the original limit.
