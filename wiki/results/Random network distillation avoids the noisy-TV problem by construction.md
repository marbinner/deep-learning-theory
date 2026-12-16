---
type: result
summary: Random network distillation's prediction target is a fixed deterministic network, so the stochasticity and misspecification sources of prediction error that draw a forward-dynamics agent to a noisy TV are absent by construction.
rigor: empirical
provenance: published
source: "[[burda2019exploration]]"
locator: "Section 2.2.1 and Section 3.6"
assumes: ["[[Random network distillation]]", "[[The prediction target is a deterministic function of the inputs]]"]
unreported: [initialization, regime, data]
about: ["[[Exploration through shared representations]]"]
review: draft
---

The prediction problem of [[Random network distillation]] has a deterministic target — a fixed, randomly initialized network maps an observation to an embedding — and, as the source states, the target network can be chosen to be deterministic and inside the model class of the predictor, so the bonus obviates the stochasticity (aleatoric uncertainty) and model-misspecification sources of prediction error that a forward-dynamics target carries. The stochasticity source is what produces the noisy-TV problem for forward-dynamics prediction: an agent rewarded for prediction error is drawn to transitions whose answer is a stochastic function of the inputs, such as a TV showing white noise or a coin flip. The source's ablation of the prediction problem replaces the distillation target by a forward-dynamics prediction of the next observation's random features, holding the rest of the method fixed: with the same CNN policy as RND, the dynamics-based agent performs significantly worse than RND on Montezuma's Revenge, PrivateEye and Solaris and similarly on Venture, Pitfall and Gravitar, and the dynamics-based agent in Montezuma's Revenge oscillates between two rooms, where the non-determinism of sticky actions makes the prediction error irreducibly high ([[burda2019exploration]], Section 3.6).

```quote
In general, prediction errors can be attributed to a number of factors: [...] 1. Amount of training data. Prediction error is high where few similar examples were seen by the predictor (epistemic uncertainty). 2. Stochasticity. Prediction error is high because the target function is stochastic (aleatoric uncertainty). Stochastic transitions are a source of such error for forward dynamics prediction. [...] For instance if the prediction problem is forward dynamics, then factor 2 results in the ‘noisy-TV’ problem. This is the thought experiment where an agent that is rewarded for errors in the prediction of its forward dynamics model gets attracted to local sources of entropy in the environment. A TV showing white noise would be such an attractor, as would a coin flip. [...] RND obviates factors 2 and 3 since the target network can be chosen to be deterministic and inside the model-class of the predictor network.
```

## Method

The source lists the four sources of prediction error in Section 2.2.1 and states that RND obviates factors 2 (stochasticity) and 3 (model misspecification) because the target network can be chosen to be deterministic and inside the predictor's model class; the statement of this note records that design property of the bonus, which the source argues rather than measures. The empirical part is the source's Section 3.6 ablation: with the same CNN policy and every other part of the method fixed, changing the loss so the predictor predicts the random features of the next observation given the current observation and action — a forward-dynamics bonus in the spirit of the prior work — yields significantly worse performance than RND on three of the six hard exploration Atari games and similar performance on the other three, and the behavior analysis at convergence finds the oscillation between two rooms in Montezuma's Revenge that the non-determinism of sticky actions renders unpredictable.

## Remarks

- The claim "obviates factors 2 and 3" is the source's design argument, not a theorem: it says the target has no stochasticity and the model class contains it, not that the trained predictor's error measures only novelty. Factor 1 (amount of training data) is what makes the error a novelty signal, and factors 2 and 3 are what the design removes; the source does not measure the residual error of a perfectly distilled target.
- The comparison in Section 3.6 changes the prediction problem while holding the rest of the method fixed, so the difference between RND and the dynamics-based bonus is attributable to the target; but both use the same PPO agent and the same games, and the source reports similarity rather than difference on three of the six games.
- This note is about the design property of the bonus. What the bonus does to exploration in a concrete stochastic environment is measured by [[Adding a noisy TV to a Unity maze slows curiosity-driven learning]] for the forward-dynamics family, not for RND.