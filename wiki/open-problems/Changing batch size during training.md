---
type: open-problem
summary: "When does the batch size that gives the most loss reduction per unit of compute change abruptly during a run?"
home: "[[Open problems]]"
prerequisites: ["[[Critical batch size]]", "[[Batch size and learning rate scaling]]", "[[Learning rate schedules and warmup]]"]
status: open
review: draft
---

> [!open]
> The batch size that buys the most loss reduction per unit of compute grows over a training run, and the measurements recorded here show it growing by an order of magnitude or more, but no source says when or how fast it does so, nor whether the growth is a smooth drift or a jump at a particular point of the run.

The batch size is the one knob of a run that trades wall-clock time against total compute: a larger batch splits across more workers and takes fewer steps, and each step reads more data. [[Critical batch size]] is the point of that trade beyond which a larger batch stops buying steps, and the two quantities that set it are measured, not derived: the [[Gradient noise scale|gradient noise scale]] of [[mccandlish2018empirical]] predicts it at the order-of-magnitude level across eight tasks, and [[merrill2025critical]] measure it directly on OLMo 1B and 7B by branched training from checkpoints. Both say that it changes over a run. What is missing is any statement of how: whether the change is a drift that a smooth schedule can follow, a jump at a point that a schedule cannot anticipate, or an artifact of the window in which it is measured. This page collects what is measured about the change, and then proposes what a precise answer would have to say: the proposal is the page's own, and no cited source states the question or answers it.

## The question

> [!notation]
> - $B^\star(s)$ — the batch size at point $s$ of a run that buys the most loss reduction per unit of compute; not the same symbol as the $B^\star$ of [[The critical batch size grows with the data size and is nearly invariant in the model size]] or of [[The critical batch size of minibatch SGD on least squares grows with the data size]], which is the 20%-overhead critical batch size at a whole run.
> - $s$ — a point of a training run, counted in optimizer steps or in tokens, as the source counts them.
> - $r$ — the factor by which the batch size is set from the measured noise scale, $B = \sqrt{r \mathcal{B}_{\mathrm{simple}}}$, as in [[mccandlish2018empirical]], Appendix D.
> - $\gamma$ — the factor of [[mccandlish2018empirical]] that measures how much the noise scale varies over a run, written `$\gamma$` in the source and `$\gamma_{\mathrm{run}}$` in [[A batch size schedule is optimal when the batch is proportional to the square root of the noise scale]]; the letter appears here only in that reading.

Fix a target loss and a compute budget, and let $B^\star(s)$ be the batch size at time $s$ of the run that reaches that loss with the least compute, $s$ counted in optimizer steps or in tokens, as the source counts them. The question is what $B^\star$ does as a function of $s$, and in particular whether it is continuous. A run whose $B^\star$ jumps at a token count $s_0$ needs a schedule that knows $s_0$; one whose $B^\star$ drifts can be followed by a schedule read off a measurement taken along the way, which is what [[Batch size warmup trained an OLMo model to a slightly better loss with fewer gradient steps]] does.

The question has three parts that a solution has to keep apart, and the measurements recorded below answer a different one of them. The first is the shape of $B^\star(s)$: smooth, drifting, or jumping, and if it jumps, at what point and by how much. The second is what sets that shape. Of the sources cited here, [[mccandlish2018empirical]] state one dependence of their own: "Note that the noise scale can vary significantly over the course of a training run, so the critical batch size also depends on the level of performance to which we train the model" (Section 2.3). The data, the architecture and the optimizer are parts of the setup that the measurements below hold fixed or vary across runs, and no source here says how each enters the shape of $B^\star(s)$. The third is whether $B^\star$ is a property of the run at all or of its measurement, because the three measurements recorded here are of three different quantities — a fitted ratio of minima, a directly measured largest batch that recovers its loss within a window of $2$B tokens, and a proxy computed from the gradient and its covariance — and two of them, the directly measured one and the proxy, disagree by orders of magnitude on the same OLMo checkpoints ([[merrill2025critical]], Section 3.3); the fitted ratio of minima is measured on the image tasks of [[mccandlish2018empirical]] and not on those checkpoints.

No cited source states the question as a conjecture, and this page states none of its own. [[mccandlish2018empirical]] measure the noise scale and the critical batch size and say that both "increase by at least an order of magnitude during training" (Appendix D), and that the noise scale "must vary quite a bit during training for adaptive batch sizes to provide efficiency benefits via these effects" (footnote 16, where the words run on from a clause about the variation of the square root of the noise scale); neither sentence says whether the growth is abrupt. [[merrill2025critical]] measure the shape directly and report that the critical batch size "starts near 0, grows rapidly within the first 50k tokens, and then plateaus around 4096" documents, which is a shape with a fast initial rise and no jump, but the measurement is of one quantity at checkpoints of two models of one family. What is missing for a precise statement is a definition of the optimal batch size at a point of the run that does not depend on a window or on a fitted hyperbola, and a measurement of it fine enough to tell a drift from a jump.

## What is known

### What the batch size does to the cost of a step

The account that gives the question its shape is the one of [[mccandlish2018empirical]]. A step at batch size $B$ takes $1 + \mathcal{B}_{\mathrm{noise}}/B$ times as many steps as a full-batch step and reads $B$ times as many examples, where $\mathcal{B}_{\mathrm{noise}}$ is the gradient noise scale; increasing $B$ below the noise scale speeds training up almost in proportion and above it does almost nothing, so the switch is at $B \approx \mathcal{B}_{\mathrm{noise}}$ (Section 2.2). The critical batch size is the point of the fitted examples-steps hyperbola where the trade turns, and the source predicts it to be approximately the noise scale averaged over the run.

![[The critical batch size is predicted by the gradient noise scale]]

Over a whole run the same local model gives an optimal schedule. The exchange rate between examples and steps is $B^2/\mathcal{B}_{\mathrm{noise}}$, and the schedule that saves nothing by moving examples from one part of the run to another has a constant exchange rate, so the batch size tracks the square root of the noise scale; the tradeoff of the adaptive run is then shifted by a factor that measures how much the noise scale varies over the run, and is $1$ when the noise scale is constant.

![[A batch size schedule is optimal when the batch is proportional to the square root of the noise scale]]

One thing follows for the question from the source itself: a schedule is worth having when the noise scale varies a lot, and the source says, practically speaking, that it must — "practically speaking ${\cal B}$ must vary quite a bit during training for adaptive batch sizes to provide efficiency benefits via these effects" (footnote 16, where the sentence opens by noting that the factor of the tradeoff involves the variation of the square root of the noise scale). What the schedule does where the noise scale changes is not something the source states. This page reads Appendix D as saying that the batch size then tracks the square root of the noise scale and so inherits whatever abruptness the noise scale has, but that is a reading of the formula and not a claim of the paper, which states no theorem that the optimal schedule is the only one and says nothing about a noise scale that jumps.

### What has been measured of the change over a run

The measurements of the change come from three sources and three quantities, and none of them resolves the shape at a point.

[[mccandlish2018empirical]] fit the examples-steps tradeoff at checkpoints of a training run and report that the critical batch size "typically increases by an order of magnitude or more over the course of training" (Section 3.1), and that the noise scale tracks it, with both "increas[ing] by at least an order of magnitude during training" (Appendix D). On SVHN the fitted critical batch size of the fixed-batch runs is well described by a constant times the square root of the number of steps taken; the fit is a power law, but whether the growth it describes is smooth or abrupt is not something the source says. The same source tried the schedule that its own model recommends.

![[Adaptive batch size gave a modest measured gain on SVHN that the analysis underestimates]]

[[merrill2025critical]] measure the critical batch size directly, by branched training from checkpoints of OLMo 1B and 7B, and find that it starts near zero, grows rapidly within the first 50k tokens and then plateaus around 4096 documents of 4096 tokens, with a qualitatively similar curve at both model sizes. The gradient noise scale computed with the estimator of [[mccandlish2018empirical]] at the same checkpoints underestimates it by several orders of magnitude and, for OLMo 7B, does not follow its trend.

![[The measured critical batch size of OLMo grows over training and plateaus]]

Two further measurements fix the scale of $B^\star$ but not its shape over a run. Across autoregressive transformers from 85M to 1.2B parameters on C4 the critical batch size grows with the number of training tokens and is nearly invariant in the model size at a fixed token count, and for minibatch SGD on least squares the balancing batch size grows as a power of the number of samples.

![[The critical batch size grows with the data size and is nearly invariant in the model size]]

![[The critical batch size of minibatch SGD on least squares grows with the data size]]

A solvable model gives a power law for the critical batch size and says nothing about how it moves within a run. In a teacher-student perceptron on separable data trained on the hinge loss by SGD at a constant learning rate, the critical batch size grows as a power of the number of training examples, with an exponent set by the density of training points near the decision boundary.

![[The critical batch size of a perceptron grows as a power of the training set size]]

### The schedules that have been tried

Three kinds of schedule change the batch size during a run, and each follows a different quantity.

The first follows the noise scale of the trajectory. [[smith2018decay]] explain the scale of the random fluctuations of SGD as proportional to the learning rate over the batch size, so that decaying the learning rate decays that scale, and they read the decay as annealing; instead of decaying the learning rate they increase the batch size at the same steps, which they measure to reproduce the training and test curves of the decay schedule on CIFAR-10 and on ImageNet.

![[Increasing the batch size during training reproduces a decaying learning rate]]

The second follows the measured critical batch size, doubling the batch size wherever it has doubled, which is what [[Batch size warmup trained an OLMo model to a slightly better loss with fewer gradient steps]] does on OLMo 1B.

The third follows the noise scale directly, setting $B = \sqrt{r \mathcal{B}_{\mathrm{simple}}}$ with the noise scale measured periodically, which is the SVHN case study above.

Each of the three papers sets the batch size from a rule, and the three rules read three different things. [[smith2018decay]] reads the steps of the decay schedule it converts: the batch grows by a factor of five at every step on CIFAR-10, and once, to $81920$, at the first step on ImageNet. [[merrill2025critical]] reads two token counts off preliminary critical-batch-size measurements on OLMo 1B, picked by hand, and doubles the batch at each. [[mccandlish2018empirical]] sets the batch from the noise scale measured periodically during the run, $B = \sqrt{r \mathcal{B}_{\mathrm{simple}}}$, so its rule takes an input measured along the way rather than fixed before it; the paper states no rule that changes the batch otherwise.

## What a solution would have to show

No source states this question, and so no source says what a solution to it would look like. The section is this page's own proposal, written so that a reader can judge it against the measurements above and not as a requirement of any of them.

This page proposes that a solution be a statement of $B^\star(s)$ for a named setting, with the abruptness in it. Concretely: a definition of the batch size that buys the most loss reduction per unit of compute at a point of the run, one that does not depend on a recovery window or on a fitted hyperbola, since the three measurements above depend on each of those; a function from the data, the architecture and the optimizer to that batch size along the run; and a claim, tested, about whether the function is continuous.

Three things the measurements above leave out are what such a statement would have to fill in. First, the level of performance: every measurement records $B^\star$ at a target loss, and [[mccandlish2018empirical]] state that the critical batch size depends on that target, so a statement of $B^\star(s)$ has to say at which loss it is taken, and the two senses — a batch size for the run and a batch size at a point of it — have to be kept apart. Second, the identity of the quantity: on the same OLMo checkpoints the branched measurement and the noise scale differ by orders of magnitude, and the fitted ratio of minima is measured on other tasks, so a statement about $B^\star$ has to name which of the three it means; what the source says of the gap between the branched measurement and the proxy is that "the noise scale cannot be used reliably as a proxy for the CBS" ([[merrill2025critical]], Section 3.3), and it does not explain the gap. Third, the growth within a run: [[sclocchi2024regimes]] derive a power law in the number of training examples for one algorithm on one model, [[zhang2024does]] derive a power law in the sample size for least squares, and neither derives the growth of $B^\star$ over a run at a fixed dataset, which is what the OLMo measurement and the SVHN fit are about.

An answer of the opposite kind would also settle the question, this page thinks: a demonstration that $B^\star(s)$ is smooth to within the resolution of any measurement made so far, with the resolution of each measurement stated, would say that the question of an abrupt change has no content at the scales that have been measured.

## Approaches tried

**The exchange rate and the adaptive schedule** ([[mccandlish2018empirical]], Appendix D) is the only approach that derives a schedule from a model of the cost of a step. It goes as far as an optimal batch size proportional to the square root of the noise scale and a formula for the efficiency gain in terms of how much the noise scale varies, which on SVHN predicts a modest gain of about 4% from the fit $\mathcal{B}_{\mathrm{crit}}(s) \approx 10\sqrt{s}$, and it measures a gain it says is larger than the analysis predicts. It stopped there: the predicted gain is small, the measured one is larger than the analysis accounts for, the source says so and names two candidates for the difference without choosing between them, the comparison carries a learning rate that changes with the batch size with no schedule tried, and the adaptive side is several runs at several values of $r$ on one dataset with one optimizer and one model class.

**Replacing a decay schedule by a growing batch** ([[smith2018decay]]) converts a learning-rate schedule into a batch-size schedule at the same number of epochs, on CIFAR-10 and ImageNet, with SGD, momentum, Nesterov momentum and Adam. It went as far as showing the training and test curves coincide and the number of parameter updates falls: from about 80,000 to about 29,000 on CIFAR-10, where the batch is raised by a factor of five at every step, and from just over 14,000 to below 6,000 on ImageNet, where the batch is raised once, to 81920, at the first step and the learning rate is decayed at the following two steps, while the noise scale is decayed by a factor of ten at the 30th, the 60th and the 80th of 90 epochs. It stopped without asking what sets the points at which the batch grows: they are the steps of the decay schedule it converts.

**Measuring the critical batch size and following it** ([[merrill2025critical]]) measures the quantity directly at checkpoints and builds a schedule from the measurement, doubling the batch size at two token counts read off it by hand. It went as far as a schedule that trains OLMo 1B to a slightly better loss than a small-batch control with 43% fewer gradient steps, and to a measurement of the shape of $B^\star(s)$ over a run. It stopped at two models of one family, at a measurement whose window it leaves untested, and at thresholds chosen by hand; the source says a systematic method for choosing them would be useful.

**A solvable model of the critical batch size** ([[sclocchi2024regimes]]) derives a power law in the training set size for a teacher-student perceptron on separable data, with the exponent set by the density near the decision boundary, and measures the same phenomenology on a five-layer fully-connected network on parity MNIST and a MobileNet on CIFAR-10. It went as far as an exponent, which it reads as consistent with the critical batch size being inversely proportional to the signal-to-noise ratio of the loss gradients across training samples, as [[mccandlish2018empirical]] proposed; it says that the relation is an estimate of the scale of the critical batch size, obtained by comparing the first step of SGD with the final value of the alignment. It stopped at a perceptron trained by SGD at a constant learning rate, without momentum, adaptive learning rates or weight decay, and it does not address how the critical batch size moves within one run.