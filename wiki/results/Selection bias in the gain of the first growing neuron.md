---
type: result
rigor: empirical
experiment: neuron-selection-bias
assumes: ["[[Inputs uniform on the unit sphere]]", "[[Binary labels in plus or minus one]]", "[[Fixed finite width]]", "[[Independent Gaussian weights with a common scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Leave-one-out gain of a selected neuron]]", "[[Change in population loss from a neuron at fixed weights]]"]
uses: ["[[Leave-one-out gain of a selected neuron]]", "[[How stability controls the error of a leave-one-out neuron gain]]", "[[Change in population loss from a neuron at fixed weights]]", "[[The test effect of a cubic neuron on spherical parity data has a closed form]]", "[[Residual growth times on finite samples]]", "[[Predicting whether growing neurons improve test loss on spherical parity data]]"]
architectures: ["[[Multilayer perceptron]]"]
summary: Reselecting the neuron after each deletion reduces average optimism in a finite test. The error for a single predicted feature can remain large.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Forecast the first growing neuron of a width-eight cubic network on 64 uniform sphere examples. Score its [[Change in population loss from a neuron at fixed weights|gain]] on the fitting sample or with [[Leave-one-out gain of a selected neuron|one example removed at a time]]. The target for numerical error is the population gain of the **predicted** feature. The target for signs is the population gain of the **observed** neuron in the full network.

On 32 paired crossings the training score has mean signed error $0.009088$ and gets 13 signs right. Leave-one-out has mean signed error $-0.001104$ and gets 18 right. Keeping the full-data winner's index during deletions gives mean signed error $0.003377$.

On 32 new runs compare root mean squared errors for the predicted feature.

| Method | Error |
| --- | ---: |
| Leave one out | 0.014837 |
| One random split into halves | 0.007780 |
| Average over 32 random splits | 0.005067 |

Each error is stated within $0.0000005$. The second comparison was chosen after observing large errors when deletions changed the winner in a wider sweep.

## Method

**Draws.** Pair each seed from 8501 through 8516, then each from 8601 through 8616, with two [[Parity after a planar rotation with independent label noise|label laws]]. Use coordinate parity times a fair independent sign and parity rotated through $\pi/4$ times an independent sign of mean $0.25$. Use the repository generator for eight standard Gaussian four-vectors per seed, output coordinate first. At seed plus 10000 draw 64 normalized Gaussian triples. At seed plus 20000 draw uniforms and keep the parity sign below its positive probability, flipping it otherwise. Reuse streams across tasks.

**Forecast.** Use the [[Residual growth times on finite samples|first growth equations]] with the unscaled start, training labels and cubic activation. Integrate by classical fourth-order Runge–Kutta with scaled step $0.04$ divided by the current squared norm of the neuron. Approximate divergence by reaching norm 1024 before scaled time six. Take the earliest such neuron. Multiply its output weight by a positive factor giving training root mean square prediction $0.05$. Use zero background and assign zero contribution if no winner appears.

**Scoring.** Always use the original unscaled start. For deletion, redo the competition and normalization on the retained 63 points and score the omitted example. Average the 64 gains. The fixed-index diagnostic reruns only the original winner on each deletion and scores zero if that index is absent. For each random split start with the original order, shuffle from the last position down by exchanging each entry with a uniform entry up to and including itself, and fit each half to score the other. Use consecutive draws at seed plus 70000 across 32 shuffles. Average the two directions equally, then the splits equally. The first split supplies the single-split control.

Subtract the [[The test effect of a cubic neuron on spherical parity data has a closed form|exact population gain]] of the full forecast from each estimate. Average errors equally over the tasks and seeds in the first block. In the second take the square root of the average squared error.

**Observed signs.** Use the first crossing in the [[Predicting whether growing neurons improve test loss on spherical parity data|coupled network experiment]]. Scale the start by $0.04$ and train both layers of the bias-free cubic sum by gradient flow on half mean squared error. Divide step factor $0.6$ by the greater of the largest squared neuron norm and the mean squared norm of the full prediction gradient. Use the same integration order, cap at scaled time six and bisect the step containing the first individual training root mean square crossing of $0.05$ 28 times. Score the actual neuron against all remaining neurons there using the population formula. Count strict positivity as helpful, including pairs with different identities in the comparison.

## Remarks

The forecasting rules receive no target family or noise level. Repeated splitting changes the training size and can change the selected feature. Neither the observed error reduction nor the [[How stability controls the error of a leave-one-out neuron gain|stability bound]] guarantees correct signs on a particular training set.
