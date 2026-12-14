---
type: result
summary: A one-neuron fit predicts both growing neurons in a paired test on three sample families, with a separate failure where preserving the original weights helps.
rigor: empirical
experiment: neuron-finite-samples
assumes: ["[[A fixed finite sample of real vectors]]", "[[Real-valued labels]]", "[[Fixed finite width]]", "[[Independent Gaussian weights with a common scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Residual growth times on finite samples]]"]
uses: ["[[Residual growth times on finite samples]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

In a width-eight network, predict the first two distinct neurons to reach root mean square prediction $0.05$. Use the [[Residual growth times on finite samples|cubic growth equations]] with five choices of update after the first predicted arrival. In the following 24 runs with 16 examples, the counts of **both neuron identities correct in order** are

| Update | Matches |
| --- | ---: |
| Fit one neuron from its predicted direction | 24 |
| Keep the initial residual and take the runner-up | 16 |
| Fit from the direction but reset the surviving neurons | 18 |
| Subtract only the projection onto the first cubic feature | 22 |
| Fit one neuron from its original weights | 23 |

For the direction fit the root mean squared relative error of the second absolute arrival time is at most $0.01$. The mean signed cosine between the predicted and measured second features on fresh inputs is at least $0.99$.

A separate selected failure uses eight random-sign examples with seed 728. On both activations the direction fit gets the first neuron right and misses the second. The fit from the original weights gets both right. For the second feature both direction-fit cosines are at most $-0.30$ and both original-weight cosines are at least $0.99$.

## Method

**Samples.** For each of seeds 737 through 740 draw eight independent standard Gaussian four-vectors, output first. Reuse them across tasks and activations. In three dimensions draw inputs using the repository generator with the seed plus 10000, restarting for each task.

- Random signs use independent normalized Gaussian inputs. Assign label $-1$ below $0.5$ and $1$ otherwise in an independent uniform stream with the seed plus 20000.
- Parity uses the same inputs and the sign of the product of the three coordinates.
- Clusters cycle through the three positive coordinate vectors and the normalized all-ones vector. Add independent Gaussian noise with standard deviation $0.15$ to each coordinate and normalize each input. Cycle labels $1,1,1,-1$.

Cross the four seeds and three tasks with $\varphi(z)=z^3$ and $\varphi(z)=z^2\tanh z$. For the two separate runs change only the seed, task selection and sample size as indicated above.

**Measurement.** Multiply each starting vector by $\varepsilon=0.04$. Train both layers of the bias-free sum $f(x)=\sum_j a_j\varphi(w_j^\top x)$ by gradient flow on half mean squared error. Use classical fourth-order Runge–Kutta. At each step divide $0.6$ by the greater of the maximum squared neuron norm and $n^{-1}\sum_i\lVert\nabla_\theta f(x_i)\rVert^2$ to obtain the physical step. Stop at the second crossing or scaled time $\varepsilon^2t=6$. Detect the first crossing of the largest individual root mean square prediction on the sample, then repeat excluding that observed neuron. Bisect each step containing a crossing 28 times and restart at the upper endpoint. The observed choices are independent of the forecast.

**Forecast.** Start the leading equations at the unscaled weights with labels as residual. Use the same order of integration with scaled step $0.04/\lVert q\rVert^2$ for each neuron. Approximate divergence by first reaching norm 1024. Remove the winner and integrate each survivor to this switch time, shortening the last step as needed. Continue to the next divergence or scaled time six.

For the main update, start a single neuron of norm $0.4$ in the first predicted direction. Fit it alone for 512 physical time units on the same sample, activation and loss with step factor $0.4$ in place of $0.6$. Use its final residual for the surviving trajectories. The runner-up leaves the residual unchanged. The reset control uses the main residual but replaces each survivor's current state by its unscaled starting vector. The projection control removes from the labels their orthogonal projection onto the vector of cubed input projections of the first predicted neuron.

The last update starts the isolated neuron at its own original scaled weights. Run to the first accepted step with individual root mean square prediction at least $0.05$ by scaled time six. Continue for $\varepsilon^{-3/2}=125$ physical time units and use that residual. Both isolated fits are auxiliary calculations. Their cost in physical time is never added to the predicted switch time.

**Scores.** A hit requires two present and matching identities in order. Each time error is predicted time divided by measured time minus one, on the scaled clock from initialization. For the signed cosine use 256 new normalized Gaussian inputs from the seed plus 30000. Evaluate the second predicted neuron with its cubic profile, including its output weight, at the numerical divergence and the second observed neuron with the actual activation at its crossing. Compute the cosine of these two vectors without centering or taking absolute values. This measures agreement of individual features on new directions. It does not measure accuracy on new labels.

> [!notation]
> - $\varepsilon$, $z$ — initialization scale and activation argument.
> - $a_j$, $q$ — output weight and one neuron's rescaled vector.

## Remarks

These are paired finite simulations. Neither the threshold nor the one-neuron fit is certified by the [[When an isolated fit determines the second neuron on a finite sample|conditional second-growth theorem]]. The longer isolated fit is motivated by the [[The first growth direction can lose the coordinate that decides whether a second neuron grows|intermediate time scale on orthogonal inputs]]. Seed 728 was selected after observing the failure. The change of initial state and fit duration together does not isolate which change explains a particular match.
