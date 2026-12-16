---
type: result
summary: "In model predictive control with a learned model, a planning horizon too short biases the chosen action and one too long inflates variance; particle propagation tolerates a horizon set too long, deterministic propagation does not."
rigor: empirical
provenance: published
source: "[[chua2018deep]]"
locator: "Appendix A.7, Figures A.7 and A.8"
assumes: ["[[PETS]]"]
unreported: [initialization, objective, regime]
review: draft
---

With [[PETS]] controlling a simulated robot by model predictive control through a learned probabilistic dynamics model, the planning horizon — the number of steps ahead over which candidate action sequences are scored — trades one error for another: a horizon that is too short makes the controller suffer from bias, and one that is too long makes it suffer from variance. The source reports that probabilistic propagation methods, which propagate a set of particles through the ensemble, are robust to horizons set too long, because the particles separate over time and the action-selection procedure then effectively ignores the unpredictable; deterministic methods, which propagate a single mean prediction, have no such mechanism, and their model bias compounds over longer horizons, giving poor performance when the horizon is set too high (Figure A.8 of the source, on halfcheetah).

```quote
choosing the MPC horizon $T$ is nontrivial: ‘too short’ and MPC suffer from bias, ‘too long’ then variance. Probabilistic propagation methods are robust to horizons set ‘too long’. This effect is due to particle separation over time (e.g. Figure A.7), which reduces the dependence of actions on expected-cost further in time. The action selection procedure then effectively ignores the unpredictable with our method. Deterministic methods have no such mechanism to avoid model bias (Deisenroth et al., 2014), which compounds over longer time horizons, resulting in poor performance if the horizon is set ‘too high’ as seen in Figure A.8.
```

## Method

The source varies the planning horizon of its model predictive controller on the halfcheetah task and plots, after different amounts of trials, the median and the 5th and 95th percentiles over five repeats of the experiment (Figure A.8); the caption does not name the quantity plotted. The source's experimental setting reports the mean and standard deviation of the *cost* for each condition (Appendix A.6), so the quantity of Figure A.8 is plausibly the cost, though the source does not say so. The figure also shows the propagation of particles through the ensemble at a horizon where they separate (Figure A.7). The controller scores candidate action sequences by the mean reward of the particles propagated through the probabilistic ensemble — Algorithm 1's evaluation step, `Σ_τ (1/P) Σ_p r(s_τ^p, a_τ)` — and executes only the first action of the best sequence; the prose of Section 5 writes the criterion as the expected sum of rewards over the horizon.

## Remarks

- The finding is what the source reports for its algorithm on the halfcheetah task; the source states no threshold horizon and no criterion for choosing one, and the figure it points at compares horizon lengths by the performance they attain, not by an error measured along the rollout.
- The two errors the passage names are of different kinds: the bias of a short horizon is the cost of the myopia of the plan, and the variance of a long one is the spread of the predicted returns of actions whose fates diverge under the model. The source's mechanism for the robustness of particle propagation — particles separating over time, so that the score of an action sequence depends less on the steps far ahead — is an observation about the spread of the particles, not a bound.
- The source does not report how the horizon interacts with the size of the ensemble, with the number of particles, or with tasks beyond its four; the parts of the setup those would fix are listed under `unreported`.
- The horizon this statement concerns is the planning horizon of a model predictive controller, over which candidate action sequences are scored and only the first action executed; it is not the length of a rollout used to augment training data, as in [[Short branched rollouts retain much of the benefit of the model on MuJoCo tasks]], and neither source computes the horizon from a quantity measured along the candidate rollout.