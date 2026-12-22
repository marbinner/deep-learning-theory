---
type: open-problem
summary: "After a network fits the training data, what gradient signal can still reveal a feature that predicts unseen examples?"
home: "[[Open problems]]"
prerequisites: []
image: phase-retrieval-weight-error-spectrum
status: open
review: draft
---

> [!open]
> After a network fits the training data, what gradient signal can still reveal a feature that predicts unseen examples?

## The question

The question is the one the Open problems hub poses under feature discovery: after a network fits the training data, what gradient signal can still reveal a feature that predicts unseen examples? No paper states this question, and this page states no conjecture of its own. None of the cited papers defines the moment "fits the training data" as a condition on the run, and none measures the gradient signal a feature leaves once the training loss is small; what is missing for a precise statement is exactly that definition and that measure. "Fits" could mean a threshold on the training loss, the interpolation point, or the arrival of a plateau, and "reveals" could mean that the feature is represented in the trained network's output or that it changes predictions on examples the training set does not contain. The objective also has to be named, because the signal that remains depends on it. The cited papers each fix one piece. [[pezeshki2021gradient]] reports that on its two-moon task, once the stronger feature explains the labels of the examples that contain it, their gradient contribution is diminished, "a lack of sufficient gradient signal" that prevents the remaining features from being learned, under cross-entropy. [[kumar2023grokking]] reports that under a squared loss on polynomial regression, a network that first fits a kernel solution with its initial features can later learn a generalizing solution "after train loss is already low", without saying what gradient signal carries that late transition. And "weak" has to mean weak in some stated sense: a smaller strength in the feature basis of the data and of the trained network, as in [[pezeshki2021gradient]]; lower availability, one of the two properties that decide which feature a model uses alongside predictivity, as in [[hermann2024foundations]]; or a lower alignment of the initial features with the labels, as in [[kumar2023grokking]].

## What is known

**The feature can be starved while the loss is already fit.** In the linearized network of [[pezeshki2021gradient]], a stronger feature lowers the learned response to a weaker coupled one at the training optimum:

![[A stronger feature starves the response to a weaker feature under cross-entropy]]

The source gives the mechanism in words: once the stronger feature explains the labels of the examples that contain it, the gradient contribution of those examples is diminished, "a lack of sufficient gradient signal" that prevents the remaining features from being learned.

The setting is the two coupled feature directions of [[Two coupled feature directions of unequal strength]] in the linearized deep network of [[Deep fully connected network linearized around its Gaussian initialization]], trained with ridge-regularized cross-entropy to its optimum. The statement is about the optimum, not about a time after fitting, but the task it is about is the one the question asks: on a two-moon task shifted so that the classes are linearly separable with a small margin, the source reports that the network fits the training data with the horizontal axis alone, in runs averaged over ten random draws of the data and the initialization.

**More of the same training does not reveal the starved feature.** On that same two-moon task, longer training and the usual remedies do not encourage the curved decision boundary that uses both axes, and in the runs the source shows the ignored axis is not recovered:

![[Longer training and common regularizers do not recover a starved feature]]

This is the half of the question the source answers, negatively, in its setting: with the training loss already negligible, the remaining gradient signal is too small to learn the second feature, and none of the remedies the source tries recovers it in the runs it shows.

**Under a squared loss, the feature can be learned late.** The grokking setting of [[kumar2023grokking]] proposes a mechanism in which the network first fits the data in the lazy regime and later learns the feature that generalizes: the source hypothesizes that the "memorizing" solutions documented in prior work are early-time lazy dynamics, and that at late time the linearized approximation breaks down as the network extracts useful features.

![[Grokking as delayed feature learning from a lazy start]]

The source shows that the delay between the fall of the training loss and the fall of the test loss is controlled by how lazy the training is and by the alignment of the initial features with the target, and that the sample size has to lie in a "goldilocks" range — large enough that generalization is possible but not immediate — which is necessary but not sufficient for grokking. What the source does not say is what gradient signal carries the late transition: it names no quantity whose growth after the fit announces the feature.

**The labels can be fitted while most directions of the target are still unknown.** [[braun2025fast]] prove this for the smallest nonlinear model, one squared unit that learns a squared linear target from Gaussian inputs with power-law variances. The prediction error becomes small in a time that hardly grows with the dimension, and at that time the weights are still as wrong as at the start:

![[Phase retrieval with power-law inputs fits the labels while the weak directions are still unlearned]]

A weak direction here is one of small input variance. The gradient along it is multiplied by this variance, so it is small from the beginning and not because the labels are fitted. After the fit the signal that remains is a pull towards the right weight at a rate proportional to the variance, and [[In phase retrieval with power-law inputs the weight error falls along the spectrum after the labels are fitted|the weights are corrected one direction after another]]. The model learns by gradient flow on the population loss, so "fitted" means a small expected error and there is no training set that is memorized. A weak direction also hardly changes the predictions on new inputs from the same distribution, by the very fact that its variance is small. It matters for inputs with other variances.

**After the features are learned, a late intervention has a negligible effect.** In the multi-pathway deep linear network of [[kleinman2024critical]], a gating deficit applied after the features are learned leaves the features learned equally by both pathways and does not alter the previously learned features, while the same deficit applied early decides which pathway learns them:

![[A deficit applied late in training leaves the outcome unchanged]]

The source reports that the singular values are learned in order of their magnitude, higher first, and that blocking one pathway's updates after its features have grown changes nothing that is learned.

## What a solution would have to show

A solution would say, for a stated model system, objective and measure of fitting, what gradient signal remains after the fit and whether it reveals the weak feature. This page reads the requirement as three parts, each of which the results above leave out. A definition of "fits the training data" as a condition on the run — a threshold on the training loss or the arrival of a plateau — that the settings above can each meet or miss: the two-moon task of [[pezeshki2021gradient]] fits at its optimum, the grokking setting of [[kumar2023grokking]] fits before its features arrive, the squared unit of [[braun2025fast]] fits the population loss while most of its weights are still wrong, and the pathways of [[kleinman2024critical]] have finished learning when the late deficit falls. A statement of what the remaining gradient does to the weak feature in each: whether the response to it grows, stays, or falls, as a function of the signal's size and of the objective. And a measure that tells "revealed" from "not revealed" on examples the training set does not contain, since on the two-moon task the starved axis is relevant for the data distribution though the training set needs it not. None of the cited papers makes this comparison across objectives and stages of training; that reading is this page's, and a solution would have to say how much of it the sources support.

## Approaches tried

**A fixed-point account in the linearized regime.** [[pezeshki2021gradient]] defines features and responses through the singular value decomposition of the label-signed neural tangent random feature matrix, proves — for two coupled feature directions as in its Eq. (15), with the squared strength of the stronger feature above that of the weaker one, in a linear-regime network trained with cross-entropy on a binary task — that the response to the weaker feature falls as the strength of the stronger one rises (Theorem 2), and introduces Spectral Decoupling as a regularizer that mitigates starvation. It stops at the optimum of the linearized model: its statement is about the training optimum rather than about the gradient after the fit, its experiments report that the usual remedies do not recover the starved feature on its two-moon task, and the source itself leaves "a better understanding and control of Gradient Starvation and its impact on generalization" as an avenue.

**A timescale account of delayed generalization.** [[kumar2023grokking]] tracks sufficient statistics of the test loss of a two-layer network on a polynomial target and shows that the network first attempts to fit a kernel regression solution with its initial features and later learns generalizing ones, with the delay controlled by the output scale and the initial alignment and the sample size required to lie in a goldilocks range — necessary but not sufficient. It stops at the description of the transition: the source states that it provides no sharp characterization of the sample size or the training time needed to go from memorization to generalization, and it does not compute what gradient signal drives the late features.

**An exact account of the remaining gradient in one unit.** [[braun2025fast]] solve the infinite list of equations for the overlaps of a squared unit with power-law input variances, and bound the error of the weights after the fit by a sum of exponentials, one for each input direction. This names the signal after the fit: the variance of a direction times the error along it. It stops at one unit with the right activation, at gradient flow on the population loss, and at a bound that no longer describes the weights once their error is as small as the error of the fit. It has no second feature that competes with the first, and no example that is outside the training distribution.

**An interventional account in a deep linear network.** [[kleinman2024critical]] gates one pathway of a multi-pathway deep linear network over windows of training and derives the scalar equations of each singular mode in the continuous-time limit of SGD, showing that only early windows change what is learned and that the singular values are learned in order of their magnitude. It stops at the window: its deficits are interventions on the run rather than a statement about the gradient that remains on its own, and its model is linear in its inputs, so the feature it measures is a singular mode of the data rather than a predictive structure of a nonlinear task.