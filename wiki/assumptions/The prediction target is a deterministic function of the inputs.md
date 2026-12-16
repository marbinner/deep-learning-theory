---
type: assumption
summary: The function a predictor is trained to predict is a deterministic function of its inputs, so no input pair has two different target values and stochastic transitions cannot inflate the prediction error.
axis: target
source: "[[burda2019exploration]]"
locator: "Section 2.2.1"
review: draft
---

The target of the prediction problem that defines an exploration bonus is a deterministic function of the inputs of the prediction: for a forward-dynamics bonus this rules out environments whose transitions are stochastic, because there the answer to the prediction problem is a stochastic function of the inputs — stochastic transitions are, in the source's words, a source of prediction error for forward-dynamics prediction (Section 2.2.1) — and, in the large-scale study's words, the expected reward is the entropy of the transition even with a perfect dynamics model ([[burda2018large]], Section 5). The condition is what [[Random network distillation]] satisfies by construction: its target network is a fixed, randomly initialized network that maps an observation to an embedding, a deterministic function of the observation.

```quote
We propose an alternative solution to this undesirable stochasticity by defining an exploration bonus using a prediction problem where the answer is a deterministic function of its inputs. Namely we predict the output of a fixed randomly initialized neural network on the current observation.
```

## Remarks

- The source motivates the condition by the sources of prediction error it lists in Section 2.2.1: training data (epistemic uncertainty), stochasticity (aleatoric uncertainty), model misspecification and learning dynamics; only the first is what makes prediction error a useful novelty signal. A forward-dynamics target with stochastic transitions meets factor 2, which the source calls the noisy-TV problem.
- The condition is about the target function, not about the environment's dynamics as a whole: an exploration bonus of this kind can be used in a stochastic environment, as long as the quantity it predicts is a deterministic function of the observation.