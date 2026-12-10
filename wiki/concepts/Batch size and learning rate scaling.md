---
type: concept
summary: "The ratio of the learning rate to the batch size sets the noise scale of SGD, so that scaling both by the same factor leaves the training curve nearly unchanged while the batch is small."
home: "[[Training dynamics]]"
prerequisites: ["[[Stochastic gradient descent]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> In the experiments recorded here, multiplying the learning rate and the batch size by the same factor leaves the training curve and the test accuracy of SGD and its variants nearly unchanged, because the two enter the noise of the trajectory through their ratio. The equivalence holds while the batch is much smaller than the training sample and below a size that the measurements put at about eight thousand on ImageNet; above the gradient noise scale, a larger batch no longer shortens training.

**Batch size and learning rate scaling** is the practice of changing the batch size and the learning rate together, by the same factor, instead of changing either alone. The batch size is what makes training parallel — a large batch can be split across many workers — and the learning rate is what sets the length of a step, so a large-batch run that keeps the learning rate of a small-batch run takes fewer, longer steps and often ends at a worse test accuracy. The rule the wiki records is linear: when the batch size is multiplied by $\kappa$, multiply the learning rate by $\kappa$. The rule is measured, not proved, and the measurements are on image classifiers; the related noise scale is measured on a range of other tasks; the quantity behind it is the noise of the stochastic gradient, which depends on the learning rate and the batch size mainly through their ratio. The page sets out the two noise scales that make this precise, the linear rule and its measurements, and the alternative square-root rule.

## Intuition

A step of [[Stochastic gradient descent|SGD]] at parameters $\theta$ with a batch of size $B$ moves them by minus the learning rate $\eta$ times the average gradient on the batch. That average is an estimate of the gradient on the whole sample, and its error has covariance equal to the covariance of one example's gradient divided by $B$ ([[mccandlish2018empirical]], Section 2.2, Equation 2.2). A smaller batch therefore makes the direction of each step noisier, and a smaller learning rate makes each step shorter, so a schedule can trade one against the other.

The [[Noise scale of the SGD trajectory|noise scale of the SGD trajectory]] makes the trade precise: it is $\eta(n/B - 1)$ for $n$ training examples, so when $B \ll n$ it is approximately the learning rate times the number of examples over the batch size. Halving the learning rate then halves the noise scale, and doubling the batch size at a constant learning rate halves it too, so a schedule that decays the rate can be replaced, step for step, by one that grows the batch ([[smith2018decay]], Section 2).

> [!intuition] One dial, two hands
> The ratio of the learning rate to the batch size is the dial that sets how much the trajectory fluctuates. A schedule can turn it down by lowering the rate or by raising the batch, and the measurements of [[smith2018decay]] find that the two turn it down in the same way, as far as the training and test curves can tell. The dial has a floor: as the batch approaches the number of training examples the noise scale tends to zero.

The second half of the picture is that the dial cannot be turned down for free. Below a batch size of the order of the [[Gradient noise scale|gradient noise scale]], increasing the batch size shortens training almost in proportion; above it, the gradient estimate is already close to the true gradient, and a larger batch spends computation without shortening training ([[mccandlish2018empirical]], Section 2.2).

## The smallest model that shows it

The smallest setting in which the ratio appears alone is the quadratic model of [[mccandlish2018empirical]] (Appendix C). Take a loss that is quadratic near its minimum, with Hessian $H$, and per-example losses that are the true loss shifted by a random vector, so that the covariance of the per-example gradient is the same at every parameter value. Over long times the iteration visits parameters from a Gaussian distribution whose covariance solves an equation in which the learning rate and the batch size appear only as the ratio $\eta / B$. In that model both the full and the simplified noise scale are proportional to $B / \eta$: decreasing the learning rate or increasing the batch size raises the noise scale, and multiplying both by the same factor leaves it unchanged. The model is a toy, and the paper says so: it is tested against runs on SVHN and on a language model, where changing the learning rate and the batch size so that the ratio falls by a factor of 16 raises the measured noise scale by the same factor ([[mccandlish2018empirical]], Appendix C and Figure 15).

The two rules preserve different quantities: the model of [[mccandlish2018empirical]] is about the noise scale, the derivation of [[hoffer2017train]] about the covariance of a single update (Section 4). The gradient noise scale is a property of the loss at a point; the covariance of one update is a property of a single step. Keeping the first fixed calls for a learning rate proportional to the batch size; keeping the second fixed calls for a learning rate proportional to the square root of the batch size, as [[hoffer2017train]] derive (Section 4). Both rules are measurements or derivations about a model of the noise, and neither is a theorem about the loss that a deep network reaches.

## Formal statement

The quantity that the linear rule preserves is the noise scale of the trajectory.

![[Noise scale of the SGD trajectory]]

Two runs that differ by the rule are related by linear scaling.

![[Linear scaling of the learning rate with the batch size]]

On ImageNet the rule is measured against a small-minibatch baseline, with a warmup, up to a minibatch of about 8k.

![[Linear scaling of the learning rate with the batch size matches small and large minibatches on ImageNet]]

The same equivalence holds when a whole schedule is converted: a decay of the learning rate becomes a growth of the batch.

![[Increasing the batch size during training reproduces a decaying learning rate]]

The second scale is computed from the gradient, its covariance and the Hessian, and does not refer to the learning rate.

![[Gradient noise scale]]

In the experiments of McCandlish et al. the gradient noise scale depends on the learning rate and the batch size mainly through their ratio.

![[The gradient noise scale depends on the learning rate and the batch size through their ratio]]

The scale is also the batch size at which the returns from a larger batch begin to fall away.

![[The critical batch size is predicted by the gradient noise scale]]

An alternative rule keeps the covariance of the update fixed rather than the noise scale.

![[Scaling the learning rate with the square root of the batch size keeps the covariance of the weight update fixed]]

## Evidence and limits

The linear rule is measured on image classifiers. [[goyal2017accurate]] train ResNet-50 on ImageNet at minibatches from 64 to 64k with a learning rate proportional to the minibatch and, above the baseline, a gradual warmup, and find the validation error stable from 64 to about 8k, rising beyond 8k and diverging beyond 64k (Section 5.3). Without the warmup the scaled run ends about 1.2% higher in validation error, and a constant warmup makes the error spike when the rate jumps (Section 5.2). [[smith2018decay]] train a wide ResNet on CIFAR-10 and Inception-ResNet-V2 on ImageNet, with SGD, momentum, Nesterov momentum and Adam, and find the batch-size schedules match the decay schedules they replace: the training and test curves coincide for SGD with momentum on CIFAR-10, the test curves do for vanilla SGD, Nesterov momentum and Adam, and the ImageNet run's test curve does too, at the same number of epochs and with about 29,000 instead of 80,000 updates on CIFAR-10 (Sections 5.1 and 5.2); a ResNet-50 run that doubles the batch size after 30 of 90 epochs reaches 76.1% validation accuracy in under 30 minutes (Section 5.4).

The rule is a measurement at a fixed number of epochs and under the condition that the batch is much smaller than the training sample. [[smith2018decay]] cap the batch size at 5120 on CIFAR-10 in the experiments that raise the initial learning rate, and at 65536 on ImageNet, for this reason, and [[hoffer2017train]] state the condition for their derivation as a batch much smaller than the training set. Beyond the range that was measured the papers report failures rather than a law: the accuracy degrades beyond about 8k on ImageNet, and training diverges beyond 64k ([[goyal2017accurate]], Section 5.3).

The two rules for the learning rate are not the same. [[goyal2017accurate]] report that the square-root rule — a learning rate of $0.1 \cdot \sqrt{32}$ at a minibatch of 8k on ImageNet — works poorly in their experiments, and that keeping the rate fixed does too (Section 5.3). [[hoffer2017train]] derive the square-root rule as the one that keeps the covariance of the weight update fixed and use it in their experiments, while noting that the linear rule was preferred in earlier work for its empirical results (Section 4). The two papers measure different quantities: the covariance of one update, and the validation error at the end of training.

[[smith2018decay]] replace a decay schedule by a batch-size schedule at the same number of epochs and report that the test accuracies match. [[hoffer2017train]] report that a large batch with the original learning rate reaches a worse test accuracy, and that the gap closes when the learning rate is scaled by the square root of the batch ratio, ghost batch normalization is used, and the large-batch run takes as many weight updates as the small-batch one. [[mccandlish2018empirical]] say their account is about the training loss and says nothing about generalization, and cite work that found no gap when the hyperparameters were properly tuned (Section 2.4).

The noise scale is measured, and its relation to the loss is a model. [[mccandlish2018empirical]] list the assumptions of the derivation in Section 2.4: the picture is local and short-sighted, poorly conditioned problems can make it inaccurate, the simplified scale ignores the Hessian, the learning rate is assumed tuned, and the expansion is only to second order. The measured ratio of the simplified noise scale to the critical batch size varies by about an order of magnitude between tasks, and the paper says it lacks an explanation for the variation (Section 5). For Adam and RMSProp the optimal learning rate initially follows a power law in the batch size with an exponent between 0.5 and 1.0 depending on the task, then becomes roughly constant (Section 3.1).

## Relation to other ideas

The iteration itself, its definition and its other limits are on [[Stochastic gradient descent]]. The noise that this page scales is the subject of [[SGD noise]], and what that noise does to the solution that training reaches is the subject of [[Implicit regularization of SGD]] and of the generalization gap that [[hoffer2017train]] measure.

A learning rate schedule is the other way to turn the same dial. [[Learning rate schedules and warmup]] records the warmup that the linear rule needs early in training, when the gradient changes over the steps that the large step replaces, and the decay that [[smith2018decay]] read as a reduction of the noise scale. [[Momentum]] enters through the effective learning rate: the noise scale of [[smith2018decay]] divides the learning rate by one minus the momentum coefficient, so scaling the momentum while scaling the batch is a third way to hold it fixed (Section 4).

The [[Gradient noise scale|gradient noise scale]] is computed from the Hessian, and the Hessian also sets the stability of a step: a step is stable only while the sharpness stays below two over the step size ([[Edge of stability]]). The continuous-time model behind the noise scale is the [[Stochastic differential equation approximations of SGD|stochastic differential equation]] that [[smith2018decay]] integrate (Section 2); the large-width limits of the iteration are on [[Dynamical mean-field theory]] and [[Stochastic differential equation approximations of SGD]].

> [!open] What the page does not settle
> The measurements fix the linear rule in the range of batch sizes and tasks that were tried; they do not give a law for where the range ends, and the papers recorded here measure different comparisons and do not agree on what happens to test accuracy. The wiki has no statement that derives the linear rule from the loss of a deep network, and no figure that plots the noise scale, so the page shows none.
