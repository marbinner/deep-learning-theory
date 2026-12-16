---
type: concept
summary: "Why methods that provably speed up finite-sum optimization bring little in the training of deep networks."
home: "[[Optimization]]"
prerequisites: ["[[Stochastic gradient descent (definition)]]", "[[Stochastic variance reduced gradient]]", "[[SAGA]]"]
frameworks: []
models: []
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
explains: []
status: contested
review: draft
---

> [!claim]
> Variance reduction methods such as [[Stochastic variance reduced gradient|SVRG]] and [[SAGA]] are proved to speed up finite sums whose losses are strongly convex and smooth; on the larger convolutional image classifiers tested SVRG fails to reduce the gradient variance and is a little slower than SGD, though it reduces variance and converges slightly faster on LeNet, while more recent variance-reduced adaptive methods report faster training of language models.

**Variance reduction in deep learning** is the question of whether the variance-reduction techniques that provably accelerate finite-sum optimization help in training deep neural networks, and of why they do little in the settings where they were first tested. The methods replace the noisy single-example stochastic gradient by an estimator that uses a control variate built from earlier gradients — a snapshot in [[Stochastic variance reduced gradient|SVRG]], one stored gradient per example in [[SAGA]], or a scaled difference of consecutive gradients in [[MARS optimizer|MARS]] — to cancel common noise; the SVRG and SAGA updates are unbiased. The theory of these methods is developed for strongly convex finite sums, and its guarantees do not carry over to the non-convex losses of deep networks; the measurements on convolutional networks of [[defazio2019ineffectiveness]] found little or negative practical effect, whereas the experiments of [[yuan2024mars]] report a benefit on transformer language models, so the wiki records the subject as contested.

The wiki has no figure that plots the variance ratio or training curves of these methods, so the page shows none.

## Intuition

A finite sum $\mathcal{L}(\theta) = \frac{1}{n}\sum_{i=1}^{n}\ell_i(\theta)$ can be evaluated exactly at the cost of a full pass over the data. A single-example stochastic gradient $\nabla_\theta \ell_i(\theta)$ is much cheaper and unbiased, but its variance slows the progress of [[Stochastic gradient descent (definition)|stochastic gradient descent]] near a minimizer. Variance reduction uses a correlated quantity whose expectation is zero — in SVRG, the control variate $\nabla_\theta \ell_i(\tilde\theta) - \nabla_\theta \mathcal{L}(\tilde\theta)$ — to cancel part of that noise. Under the strongly convex smooth per-example conditions of the theorem for SAGA below, the SAGA update is unbiased and its expected squared distance to the minimizer decreases geometrically.

The reason the same mechanism can fail in a deep network is that the control variate is only as good as the point where it was computed. When the iterate moves far from the snapshot within an epoch, or the per-example gradients change rapidly with the parameters, the correlation between the current stochastic gradient and the snapshot correction weakens; the correction then adds variance rather than removing it. The source of the negative results also reports that the variance of the SVRG estimator is not reduced for most of an epoch on the larger convolutional models, whereas some variance reduction is seen for smaller networks; it attributes this to the iterate becoming far from the snapshot rather than to a larger measured curvature, and reports a small improvement with the smoother ELU activation, though still no significant variance reduction on DenseNet ([[defazio2019ineffectiveness]], Sections 3 and 5). The other structural obstacles the source lists are data augmentation, batch normalization and dropout, which change the per-example function between steps and so disrupt the finite-sum structure that the control variate relies on; [[yuan2024mars]] notes that these are rarely used in language-model training, which is where it reports gains.

## The smallest model that shows it

The smallest setting in which variance reduction is proved to work is a finite sum of strongly convex, smooth per-example losses, such as an empirical-risk objective with a quadratic regulariser ([[defazio2014saga]], Section 1). In that setting the finite sum structure is exact: every example's loss is a fixed smooth function of $\theta$, its gradient has a fixed Lipschitz constant, and the objective has a positive lower curvature so a unique minimizer exists. The SAGA update is unbiased, and Theorem 1 proves a geometric contraction of its Lyapunov function under the stated conditions ([[SAGA converges linearly on strongly convex finite sums]]).

A deep network's training objective is a finite sum of per-example losses formed by composition with a network, but its loss is not convex in the parameters, it does not have the strongly convex lower curvature the theorem assumes, and operations such as batch normalization and data augmentation make the per-example terms depend on the rest of the batch or on a fresh random draw. The experiments below measure what happens to the variance and to training speed when the finite-sum structure is not the benign one of the theorem.

## Formal statement

The statements below are what the page shows. First, the convergence theorem that motivates variance reduction on strongly convex finite sums:

![[SAGA converges linearly on strongly convex finite sums]]

The next statements measure whether the variance reduction and the speed-up appear when SVRG is applied to convolutional networks:

![[SVRG does not reduce gradient variance on high-capacity networks]]

![[SVRG does not converge faster than SGD on larger networks]]

A further experiment turns on SVRG only after a fixed number of epochs of training:

![[Fine-tuning with SVRG late in training does not improve test accuracy]]

Finally, the variance-reduced adaptive method MARS is reported to improve training of transformer language models:

![[MARS-AdamW reaches a lower validation loss with fewer tokens than AdamW on GPT-2 large]]

The statement below is a proved gain: on a finite-sum [[Mean-field Langevin dynamics|measure-valued objective]], the SVRG control variate of the first variation lowers the total gradient complexity of the discretized dynamics below the full-gradient method by a stated factor when the step size is at most the temperature, under convexity of the loss and of the regularizer and boundedness and Lipschitz continuity of the per-observation first variations:

![[SVRG mean-field Langevin dynamics beats the full-gradient method in total gradient complexity]]

## Evidence and limits

The evidence is of two kinds and comes from different settings, which is why the subject is recorded as contested.

- **The convex theory.** [[SAGA converges linearly on strongly convex finite sums]] assumes every per-example loss is strongly convex with a Lipschitz gradient, in the sense of [[Every per-example loss is strongly convex]] and [[Lipschitz gradient of the loss on every example]]. Those are conditions on the objective alone and do not depend on data, target, architecture, initialization or regime, but they are not satisfied by the training loss of a deep network. The source of SAGA notes that strong convexity can be supplied by a quadratic regulariser ([[defazio2014saga]], Section 1 and Section 4), and its experiments are on convex classification and least-squares problems, not neural networks (Section 6).
- **The convolutional-network experiments.** The negative results of [[defazio2019ineffectiveness]] are on LeNet, ResNet and DenseNet classifiers on [[CIFAR-10]] and [[ImageNet]], with batch normalization and data augmentation. In the variance measurement the variance was estimated using a pass over the full dataset and still contains some noise from data augmentation, and transform locking and batch-norm resets were used to give SVRG the most favourable chance (Section 3). The CIFAR-10 convergence comparison averages ten runs of each method with a standard-error band, while the ImageNet comparison uses a single run of each method (Section 8). The source states that its negative results do not rule out stochastic variance reduction on deep-learning problems, and suggests adaptive, meta-level or hybrid uses such as combinations with AdaGrad or Adam (Conclusion).
- **The language-model experiments.** The positive result of [[yuan2024mars]] is on GPT-2 models on [[OpenWebText]] with dropout disabled, biases disabled and GeLU activations, which differs from the convolutional image-classification setting in data, architecture and preprocessing. With the exceptions of Appendices E.2 and E.4, its empirical comparisons use the approximation [[The MARS experiments use MARS-approx|MARS-approx]] rather than the exact MARS update of the convergence analysis (Section 4, footnote 2). The source states that its convergence theorem (Theorem B.6) is for the variance-reduced [[AdamW]] algorithm, not for the approximate version used in the experiments. The source also does not report the initialization of the models.

The source of the negative results itself offers a mechanism for the failure: the snapshot becomes out of date as the iterate moves quickly on larger models, rather than the measured curvature being larger, and replacing the rectifier activation by the smooth ELU activation gives only little change ([[defazio2019ineffectiveness]], Section 5). The source of the positive results argues that data augmentation, batch normalization and dropout are rarely used in language-model training and so the finite-sum structure required by variance reduction is closer to holding there ([[yuan2024mars]], Section 1). The present page makes no claim that the two settings are otherwise comparable; the wiki records both sets of measurements and the limits each source states.

## Relation to other ideas

- [[Stochastic variance reduced gradient]] and [[SAGA]] are the two variance-reduction procedures this page is about: SVRG stores a snapshot at intervals, once per epoch in the experiments, and is the method tested on convolutional networks, while SAGA stores one past gradient per example and is the method whose strongly convex rate the page states.
- [[MARS optimizer]] is the variance-reduced adaptive framework that reports gains on language models, and [[AdamW]] is its preconditioned base and the baseline of the GPT-2 comparison.
- [[Convergence of SGD on nonconvex objectives]] and [[Lower bounds for nonconvex optimization]] state what is known about stochastic first-order methods on non-convex objectives without a finite-sum control variate; the lower bounds for non-convex optimization explain the role of the noise assumptions that variance reduction tries to avoid.
- [[Stochastic gradient descent with momentum]] is the optimizer used as the baseline in the convolutional-network comparisons; in those experiments SVRG was trained with momentum, and the source says the variance reduction comes at the cost of heavy correlation between consecutive steps ([[defazio2019ineffectiveness]], Section 8).
- [[Adaptive gradient methods]] and [[Adam versus SGD on transformers]] place MARS in the broader question of why adaptive methods are the default optimizer for transformers.
- [[Gradient noise covariance]] and [[Gradient noise scale]] define the quantities that describe the stochastic gradient noise whose reduction this page is about.
- [[Heavy-tailed gradient noise]] records measurements that challenge a purely Gaussian picture of stochastic gradient noise; the source of the negative results works with the variance of the SVRG estimator without assuming a noise distribution.
