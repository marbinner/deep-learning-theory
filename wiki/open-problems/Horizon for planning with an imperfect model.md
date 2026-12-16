---
type: open-problem
summary: "Can uncertainty along candidate trajectories predict the rollout length that minimizes error in the first action chosen?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> On a sequential decision problem with an imperfect learned model, can a quantity computed along a candidate rollout — the model's own uncertainty, or its measured error — predict, before the action is taken, the rollout length at which the error in the first action the controller chooses stops decreasing?

## The question

A controller that plans with a learned model of the environment must choose how far ahead to roll the model out. Roll too short and the plan is myopic; roll too long and the bound on the plan degrades — the bound of Theorem 4.2 taken literally is maximized at zero model steps (Section 4.3), and deterministic propagation performs poorly at a high horizon (Appendix A.7). The question asks whether that length can be *predicted* rather than tuned: given a candidate trajectory — a state, an action sequence and the model's predictions along it — is there a quantity computable from the model itself, its uncertainty or its measured error along the trajectory, that says at which length the error in the **first action** the controller chooses stops decreasing?

No paper states this question as a conjecture, so the page states no conjecture of its own: what is missing is a statement, precise enough that the predicted length could be checked against the realized one, of what the candidate trajectory's uncertainty has to measure and what the error in the first action has to be measured against. Four things a precise statement would fix are absent from every source below:

- **the error in the first action**: each source either bounds the return of a whole policy or measures the performance of a whole controller, and none defines the error of the first action alone — whether it is the deviation of the chosen action from the action an optimal controller would choose, the regret of executing it, or the probability that executing it leads off the optimal trajectory;
- **the uncertainty along the trajectory**: the sources that carry uncertainty along a rollout measure the spread of an ensemble or of particles, and none states that this spread is the quantity that decides the length, or compares it with the realized error;
- **the length that is predicted**: the closest a source comes is a rollout length that minimizes a *bound* on the return under an empirically estimated model error, which is a different object from the length that minimizes the realized error in the first action;
- **the setting**: whether the rollout augments training data, as in [[Model-based policy optimization]], or is scored by a controller that executes only its first action, as in [[PETS]], and whether the model is re-fitted between decisions.

The question is the horizon half of the compounding-errors problem. A sequentially trained predictor whose per-step error rate under the expert's own states is $\varepsilon$ can pay $T^2\varepsilon$ over a horizon of $T$ steps:

![[A sequentially trained predictor costs at most quadratically in the horizon]]

The horizon is what the controller chooses; the question asks what in the trajectory itself says where to stop.

> [!notation]
> - $\varepsilon$ — the per-step error rate of the predictor, as in [[Compounding of errors]]; the clash with the noise vector of [[Soft actor-critic]] is not this page's subject.

## What is known

What is known is a set of bounds and observations, none of them a prediction of the length from the trajectory. They say that the optimal length exists and is short, that it depends on quantities measured on policies rather than on trajectories, and that in practice it is chosen by hand.

**The compounding is quantified, and branching removes it from the bound.** For full rollouts under a learned model, the true return of a policy is bounded below by its model return less a term that grows as the square of the effective horizon:

![[A full model rollout under an imperfect model costs at most the model error over the squared effective horizon]]

A [[Branched rollout|branched rollout]] — begin at a state under the data-collecting policy's distribution, then run $k$ steps under the model — replaces the squared factor by a term linear in $k$:

![[A branched rollout keeps the model error out of the compounding term of the return bound]]

Both theorems hold under [[Model error and policy shift bounded in total variation|bounds on the model error and the policy shift in total variation]], and both bound the return of the whole policy; neither measures the error in the first action, and neither computes a length from anything along the rollout.

**The bound has a positive optimum, but only after the model error is estimated.** Taken literally, the bound on a branched rollout with the model error measured under the data-collecting policy is maximized at $k = 0$: the constants prevent the trade-off the two factors in $k$ suggest. Replacing the model error with the error under the *current* policy — estimated by a linear extrapolation in the policy divergence whose slope is measured empirically (Figure 1 of [[janner2019when]]) — gives a bound whose minimizer is positive when that error is low enough:

![[The bound on a branched rollout is minimized at a positive rollout length when the model error under the current policy is low]]

This is the closest a source comes to the question, and it differs from it in three ways: the length it predicts minimizes a bound on the return, not the realized error in the first action; the quantity it uses — the model error under the current policy — is estimated from the policy's divergence from the data-collecting policy, a property of the policy, not of any candidate trajectory; and the estimate is measured, not proved. The source itself says the insight "does not immediately suggest an algorithm design by itself".

**In practice the length is short.** On the MuJoCo tasks, fixing the branched-rollout length at one step retains much of the benefit of the model; 200-step rollouts are accurate enough as predictions but worse as training data than shorter ones, and 500-step rollouts are too inaccurate:

![[Short branched rollouts retain much of the benefit of the model on MuJoCo tasks]]

The source reads this as agreement with its theory, which prescribes short rollouts to mitigate compounding errors; the length is never computed from a measured quantity along the rollout. The same source reports, on the Hopper task, that the returns of a trained policy under the model and under the real environment are highly correlated, which the source reads as indicating that a policy trained on model-predicted transitions may not exploit the model at all if the rollouts are sufficiently short — an observation that short rollouts keep the model's predictions trustworthy, and not a rule for when to stop.

**For a controller that plans, the horizon trades bias for variance, and uncertainty propagation softens the long end.** With [[PETS]], model predictive control through a probabilistic ensemble, a planning horizon that is too short biases the chosen action and one that is too long inflates variance; particle propagation tolerates a horizon set too long, because the particles separate and the score of an action sequence then depends less on the steps far ahead, while deterministic propagation compounds the model's bias:

![[A planning horizon trades bias for variance, and particle propagation tolerates a horizon set too long]]

The mechanism is an observation about the spread of the particles, not a bound, and the source states no threshold horizon and no criterion for choosing one. This page reads the spread of the particles as uncertainty along a candidate trajectory — the quantity in the literature that comes closest to being the predictor the question asks for — but no source connects it to the realized error in the first action, in either direction.

**What the trajectory's own uncertainty would have to beat.** The bounds above measure error against a policy's divergence from the policy that collected the data, a global quantity; the question asks for a local one, computed along the candidate trajectory itself. The compounding bound of [[A sequentially trained predictor costs at most quadratically in the horizon]] says why a local quantity is needed at all: the error that matters is the one measured on the states the controller's own choices bring about, which no dataset of the data-collecting policy's transitions measures.

## What a solution would have to show

A solution would state the predictor and check it against the realized error, in a setting where both are defined. Concretely it would have to reach what none of the above gives:

- **a definition of the error in the first action** — the deviation of the chosen action from the action an optimal controller would choose at the same state, or the regret of executing it, measured under the true dynamics — so that "the error stops decreasing" names a computable event;
- **a quantity computable along the candidate trajectory before the action is taken** — the model's uncertainty at each step, its measured prediction error, or the spread of an ensemble — stated as the predictor, with the direction of the prediction: the length at which the predictor crosses a threshold, the length at which its growth per step exceeds the decay of the compounding term;
- **a check that the predicted length is the realized one**, on tasks where the true dynamics are available and the error in the first action can be measured: the predictor evaluated at every candidate length, against the realized error at every candidate length, on at least the settings of [[Short branched rollouts retain much of the benefit of the model on MuJoCo tasks]] and [[A planning horizon trades bias for variance, and particle propagation tolerates a horizon set too long]], where the realized optimum is already known to be short;
- **a statement of what the predictor cannot do**: the bounds above hold under total-variation bounds on the model error that no trajectory reveals, so this page reads a trajectory-based predictor as at best a heuristic unless it is tied to a bound. [[The bound on a branched rollout is minimized at a positive rollout length when the model error under the current policy is low]] rests the positivity of the optimal length on an estimate of the error under the current policy taken from the policy's divergence from the data-collecting policy — a policy-level quantity, which this page reads as not a trajectory-level one.

An answer could also be negative: a construction in which the uncertainty along every candidate trajectory is uninformative about the realized error in the first action — for example a model whose ensemble spread is flat while its bias grows — would show that no trajectory-local quantity can predict the length, and that the policy-level quantities of the bounds are irreducible.

## Approaches tried

- **Minimizing a bound on the return.** [[janner2019when]] bounds the true return from below by the branched return less a term in the rollout length, and minimizes the bound over the length. With the model error measured under the data-collecting policy the minimum is at $k = 0$; with the error under the current policy, estimated by linear extrapolation in the policy divergence, the minimum is positive for sufficiently low error. The source says the insight "does not immediately suggest an algorithm design by itself", and builds on it a method that makes limited use of truncated, nonzero-length model rollouts; the algorithm it builds — [[Model-based policy optimization]] — uses thresholded linear schedules for the rollout length (Table 1 of the source) rather than computing the length from the bound.

- **Short rollouts as a design choice.** The same paper's experiments fix the rollout length at one step and find that much of the model's benefit survives, with 200-step and 500-step rollouts worse for training; its analysis of model exploitation finds, on the Hopper task, that the returns under the model and under the real environment are highly correlated, which the source reads as indicating that a policy trained on model-predicted transitions may not exploit the model at all if the rollouts are sufficiently short, likely because short rollouts are more likely to reflect the real dynamics. It went as far as showing that the optimal length is short and that short rollouts may avoid exploitation; the paper states thresholded linear schedules for the rollout length (Table 1) and gives no rule for the length beyond the bound of Theorem 4.3.

- **Uncertainty propagation in planning.** [[chua2018deep]] propagates an ensemble of particles through a probabilistic dynamics model and scores candidate action sequences by the expected sum of the rewards they propagate through the ensemble (Section 5, Algorithm 1), executing only the first action. Its appendix reports that probabilistic propagation is robust to a planning horizon set too long — the particles separate, and the score depends less on the far steps — while deterministic propagation degrades as the model's bias compounds. It went as far as a mechanism by which uncertainty softens the long-horizon end; it stopped short of a criterion: no threshold horizon is stated, and the particle spread is never compared with the realized error in the executed action.

- **The bound that motivates the question.** This page reads the compounding bound of [[A sequentially trained predictor costs at most quadratically in the horizon]] — a per-step error rate under the expert's states costs $T^2\varepsilon$ over the horizon — as the reason a horizon choice exists at all; the bound's tightness is shown by a sequence-prediction example the paper quotes (Kääriäinen, 2006), in which a policy with $\varepsilon$ 0-1 loss on the expert's state distribution incurs extra cost that grows quadratically in $T$. The paper is about imitation learning and says nothing about choosing a rollout or planning horizon. It measures error on the expert's states rather than on the candidate trajectory; the page's question is what, along the trajectory, says where the compounding has grown enough to stop the plan from improving.