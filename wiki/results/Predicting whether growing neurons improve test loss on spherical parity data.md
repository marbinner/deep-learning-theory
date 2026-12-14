---
type: result
rigor: empirical
experiment: neuron-test-effect
assumes: ["[[Parity after a planar rotation with independent label noise]]", "[[Fixed finite width]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Independent Gaussian weights with a common scale]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Change in population loss from a neuron at fixed weights]]"]
uses: ["[[Change in population loss from a neuron at fixed weights]]", "[[The test effect of a cubic neuron on spherical parity data has a closed form]]", "[[Two label moments bound the test effects of all cubic neurons at once]]", "[[Residual growth times on finite samples]]", "[[Forecasting the first two neurons on random clouds clusters and parity data]]"]
architectures: ["[[Multilayer perceptron]]"]
summary: Two angular moments predict the sign of the gain at 49 of 62 paired crossings on weak rotated parity, including 17 of 26 harmful neurons.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

In 32 width-eight cubic networks with 64 examples each, forecast the sign of the [[Change in population loss from a neuron at fixed weights|gain]] at the first two distinct neuron crossings. Use [[Parity after a planar rotation with independent label noise|rotated parity]] with $\gamma=\pi/4$ and $\beta=0.25$. Two forecasts and two observed crossings are missing, leaving 62 pairs. Of these, 36 neurons help on new examples. The other 26 lower training loss but increase population loss.

| Score available before coupled training | Correct signs on 62 pairs |
| --- | ---: |
| Two angular moments | 49 |
| Assume axis parity | 42 |
| Set label correlation to zero | 43 |
| Training gain of the predicted feature | 36 |
| Always predict helpful | 36 |

The two-moment score identifies 17 of the 26 harmful neurons. On actual checkpoint weights the simultaneous two-moment intervals exclude zero at eight crossings, all with correct sign. A separate labelled test set agrees with the population sign at 57 crossings.

## Method

**Data.** Use seeds 8401 through 8432. For each seed draw eight standard Gaussian four-vectors, output weight first. Use separate streams at seed plus 10000 and plus 20000 for 64 independent normalized Gaussian triples and 64 uniforms. Take the sign of $(x_1^2-x_2^2)x_3$ and flip it when the uniform is at least $0.625$. Repeat with the two data seeds increased by 40000 for 16384 fresh labelled test examples.

**Observed crossings.** Scale the starting weights by $\varepsilon=0.04$. Train both layers of $f(x)=\sum_j a_j(w_j^\top x)^3$ without biases by gradient flow on half mean squared error. Follow the [[Forecasting the first two neurons on random clouds clusters and parity data|finite sample experiment]] with classical fourth-order Runge–Kutta. Divide $0.6$ by the greater of the largest squared neuron norm and the average squared norm of the full prediction gradient on the sample. Cap the step at scaled time $\varepsilon^2 t=6$. Bisect a step containing a crossing 28 times and restart at the upper endpoint. Record the full network when any neuron first reaches training root mean square prediction $0.05$, then repeat with that neuron excluded from detection.

**Forecast.** Run the [[Residual growth times on finite samples|growth equations]] with unscaled starts and training labels. Use the same integration order with scaled step $0.04/\lVert q\rVert^2$, ending at norm 1024 or scaled time six. Take the first divergence by this cutoff, integrate the survivors to its time and restart them with an updated residual to predict the next divergence.

Obtain that residual by fitting the predicted winner alone from its original scaled weights. Use the training integrator with factor $0.4$. Require an accepted step reaching the threshold by scaled time six and continue for $\varepsilon^{-3/2}$ more physical time units. Use the resulting isolated predictor as the second background. The first background is zero. At each predicted divergence rescale the output weight by a positive factor to give its feature training root mean square $0.05$.

**Signs.** Apply the [[Two label moments bound the test effects of all cubic neurons at once|training moment estimates]] to the predicted functions. The controls use the zero-angle estimate, zero label term, empirical gain on those functions or a constant positive prediction. Use strict positivity for a helpful prediction. Score against the [[The test effect of a cubic neuron on spherical parity data has a closed form|exact population gain]] of the observed crossing neuron against all remaining neurons, including when its identity differs from the forecast. Also evaluate the gain on the fresh test set. At the observed weights use the two-coordinate interval with failure probability $0.05$ per sample.

> [!notation]
> - $\varepsilon$, $a_j$, $q$ — initialization scale, output weight and rescaled neuron vector.

## Remarks

This is a small reproducible subset of an experiment designed after clean rotated tasks produced almost exclusively helpful neurons. The predictor knows the input law, target family and third axis. The sign bound concerns actual weights. The [[The first growing neuron can help or hurt on unseen parity labels|first crossing limit]] gives no threshold guarantee for this numerical experiment. Second crossings use an approximate isolated fit. Neither gain measures the effect of retraining or final accuracy.
