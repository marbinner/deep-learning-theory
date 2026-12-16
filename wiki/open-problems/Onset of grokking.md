---
type: open-problem
summary: "Can measurements taken before interpolation predict the delay to generalization on a new arithmetic task without fitting a new scaling law?"
home: "[[Open problems]]"
prerequisites: ["[[Grokking]]", "[[Modular addition task]]"]
status: open
review: draft
---

> [!open]
> Can a quantity measured before a network interpolates its training data predict how many further training steps pass before it generalizes on a new arithmetic task, using constants fixed in advance rather than a scaling law fitted to that task?

The delay between fitting the training data and generalizing is the defining feature of [[Grokking|grokking]], and the [[Grokking#What is not understood|phenomenon page]] records that no cited paper predicts its onset from the task, architecture and hyperparameters. The papers below state their own limits: [[khanh2026firstpassage]] says its validation does not establish a fully ahead-of-training prediction and still requires the per-run norm at memorisation, and [[khanh2026entropy]] does not claim its entropy threshold is universal across architectures. The question asks whether a predictor can meet the three clauses below.

## The question

No paper states this question as a conjecture, so this page states none of its own. What is missing for a precise published statement is a single quantity and a single prediction rule that can be tested prospectively across tasks.

The question has three clauses that must be kept together. **Before interpolation** means at a step at which training accuracy is still below one, or at least before the first step at which it reaches one, and not at or after the memorisation plateau. A purely post hoc fit to the full accuracy or loss trajectory does not satisfy this clause, even if its fitted parameters may be read after the run. **The delay** is the number of steps from the transition to generalization, or from a stated earlier reference such as the fit to the training set, to the rise of validation accuracy, rather than a binary judgment that generalization will or will not occur. **A new arithmetic task** means an operation, modulus, training fraction or architecture for which the prediction rule's numerical constants have not been fitted; "without fitting a new scaling law" means those constants are either fixed in advance or derived from the setting, and do not require calibration runs on the target task. A solution must also say what counts as predicting, for instance a held-out error below a stated threshold or an improvement over a baseline that uses only the training step or the hyperparameters.

## What is known

The results below measure distinct parts of the delay: early loss oscillations, fits to whole accuracy curves, the norm at or after memorisation, an intervention on the weight norm after memorisation, and the entropy of representations after memorisation. Each is embedded with the setting in which it holds.

### Before or around the memorisation transition

![[Early loss-curve spectral energy predicts whether grokking will occur]]

This result measures an early loss spectrum and predicts occurrence rather than delay, over a window that can overlap the memorisation transition.

![[Error-function fits give grokking sharpness decreasing with relative gap]]

These sharpness measures are extracted from fits to full trajectories, so they do not provide a pre-interpolation measurement and are not tested as predictors on a new task.

### At memorisation and after it

![[The norm-separation delay law predicts grokking delay at memorisation time]]

![[A calibrated first-passage law predicts grokking delay from the norm at memorisation]]

Both norm laws predict the delay from state measured at training accuracy 99%, the papers' practical proxy for interpolation (the norm-separation law uses the next 50–100 updates to fit its rate and floor), and both use fitted constants: an effective rate and norm floor in the first, and a calibration cell plus an architecture-dependent correction factor and threshold in the second. Neither tests a prediction from before interpolation; the first is evaluated at its calibration setting, while the second predicts an MLP architecture and other moduli from one calibration cell with larger error (18.0% and 23.3%).

![[Clamping the weight norm after memorisation makes grokking delay exponential in the held norm]]

The clamp establishes that the weight norm after memorisation causally controls the timescale, with an exponential dependence on the held norm. It is an intervention on a network after memorisation (training accuracy at least 0.99), not a prospective predictor, and it still requires the critical norm for the task.

![[Spectral entropy collapse precedes grokking and predicts remaining time with a fitted power law]]

The entropy collapse leads grokking and gives an online forecast of the remaining time, but its measurements begin at training accuracy at least 0.95 and its threshold and power-law constants are specific to the task and setting.

### The timescale of the phenomenon

Other results locate controls and stages of the delay without forming a pre-interpolation predictor. On six algorithmic tasks the delay grows with the length of sorted stretches at fixed exposure, setting in at about 22 steps on modular addition modulo 97, which shows that the order of the data controls the onset on a scale much shorter than the optimizer's memory; the source does not derive which timescale sets it.

![[The delay of a difficulty sort grows with the length of the sorted stretches]]

On modular addition a one-layer transformer forms its generalizing Fourier circuit before validation accuracy rises, and the rise coincides with the removal of memorising components. This locates when generalization happens but measures progress with task-specific losses and does not give a delay predictor.

![[Grokking proceeds through memorisation, circuit formation and cleanup]]

Without explicit regularization, grokking on algorithmic tasks with adaptive optimizers coincides with the onset of cyclic weight-norm growth and plateaus, and suppressing the cycles removes grokking. This is a co-occurrence and intervention, not a calibrated prediction.

![[Grokking at the onset of slingshots]]

The lazy-start account shows in a tractable model how the delay depends on the laziness of training and the alignment of the initial kernel with the target, and reports controls on other tasks, but it states no sharp characterization of the training time at which the transition happens.

![[Grokking as delayed feature learning from a lazy start]]

## What a solution would have to show

A solution would identify a measurable quantity, computed from the state or loss of the model before training accuracy reaches one, and a prediction rule for the delay to generalization whose constants are fixed without fitting on the target task. The rule would have to be tested prospectively: choose the quantity and constants on some arithmetic settings, then predict the delay on held-out operations, moduli, training fractions, architectures or optimizers and report the error on those runs. It would have to beat a baseline that ignores the proposed measurement, state the range of settings over which the constants transfer, and give an uncertainty or failure condition rather than only a correlation.

The results above leave several pieces of this missing. No cited result measures a delay predictor before interpolation: the norm and entropy predictors are evaluated at or after training accuracy 0.95 or 0.99, and the entropy forecast is fitted on the task's trajectories (with leave-one-out fits on held-out seeds reaching 3.21% final-step MAPE). The early spectral measurement is taken before the end of training but predicts occurrence, not delay, and its 400-step window can already contain interpolation. The sharpness measures require the whole trajectory. The norm laws and the clamp contain fitted or architecture-dependent constants (the AdamW correction factor, the critical or post-grokking norm, and the exponential exponent), so transferring them to a new arithmetic task carries those constants; the first-passage law reports larger, structured error on new architectures and moduli from a single calibration cell, and the norm paper notes that its post-grokking norm floor may need a pilot estimator when the task's Fourier structure is unknown. A solution would have to show either that such constants are derivable from the task and architecture, or that a different pre-interpolation quantity predicts the delay without them.

A negative answer would also settle the question: it could show that two arithmetic tasks with the same values of every pre-interpolation quantity have different delays, or that any predictor attaining a stated error needs constants that cannot be fixed without calibration runs on the target task.

## Approaches tried

**Early loss-spectrum prediction** ([[notsawo2023grokking]]) computed the spectral energy of the training loss over the first 400 steps and compared its pattern across learning rates and weight decays with validation accuracy at 10,000 steps, proposing it as a low-cost indicator of whether grokking will occur. It went as far as a qualitative proxy for occurrence, not a calibrated delay prediction, and its window is not guaranteed to end before interpolation.

**Sharpness from error-function fits** ([[miller2024sharpness]]) fit common error functions to training and validation accuracy curves, defined relative and absolute sharpness, and reported that both decrease as the relative grokking gap grows in a linear teacher-student setting and a concealed-parity MLP. It went as far as a trend between fitted quantities, stopping at post hoc whole-curve fits with no predictive test on a new task.

**Norm-separation prediction at memorisation** ([[khanh2026norm]]) proved a delay law for regularized first-order optimization and derived a three-input predictor that measures the norm at training accuracy 99%, fits an exponential over the next 50–100 steps, and predicts the delay with 34.6% mean absolute error over 60 seeds at one modular setting. It went as far as a practical predictor at memorisation; it uses a post-memorisation window and a task-specific norm floor, and the authors say a new task may require a pilot estimate.

**First-passage prediction with one-cell calibration** ([[khanh2026firstpassage]]) calibrated a first-passage law for AdamW delay on one calibration cell and reported held-out MAPE of 17.7% across hyperparameters, 18.0% across architectures and 23.3% across task scales, with larger error at the smallest modulus. It went as far as cross-setting prediction from the squared norm at training accuracy 0.99; it explicitly does not establish an ahead-of-training prediction, needs per-run norm and calibration constants, and its clean-SGD propositions do not cover AdamW.

**Causal norm clamp** ([[khanh2026weightnorm]]) showed that clamping the weight norm after memorisation makes the network grok at the held norm, with delay growing exponentially in the held norm over a tested range and one shared exponent across four moduli. It went as far as a causal test of the norm's role after memorisation; it is an intervention, not a prediction rule from before interpolation, and it still needs the task's critical norm.

**Entropy-collapse forecasting** ([[khanh2026entropy]]) monitored the normalised spectral entropy of representations, found that it collapses before generalization with task-specific thresholds, and fitted a power law that forecasts the remaining time with pooled MAPE 4.1% and mean lead 12,370 steps. It went as far as an online forecast during the post-memorisation plateau; the measurements start at training accuracy at least 0.95, the fit uses the target trajectories, and the threshold and constants do not transfer without refitting.


