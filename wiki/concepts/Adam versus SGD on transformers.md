---
type: concept
aliases: [The Adam-SGD gap on transformers, The optimizer gap on language models]
summary: "Adaptive methods train language transformers where plain stochastic gradient descent makes slow progress, and the explanations offered for the gap."
home: "[[Optimization]]"
prerequisites: ["[[Gradient descent (definition)]]", "[[Stochastic gradient descent (definition)]]", "[[Adam]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
explains: []
status: contested
review: draft
---

> [!claim]
> On transformer language models, [[Adam]] reaches a lower training loss than [[Stochastic gradient descent with momentum|SGD with momentum]] at the batch sizes in common use, and no account of the gap is complete: the gap does not shrink when the minibatch noise is removed, shrinks when the batch size is reduced, is narrowed by updates that use only the sign of the gradient, and is separated by the [[Directional sharpness]] of the update, while each explanation the literature offers leaves part of the evidence unexplained.

**Adam versus SGD on transformers** is the name for the empirical finding that, on the same transformer language model, the same data and the same number of tokens, [[Adam]] reaches a lower training loss than [[Stochastic gradient descent (definition)|SGD]], and for the question why. The finding is the reason adaptive methods are the default for transformer pre-training: [[Adam]] is used pervasively in deep learning, especially when training large language models and vision Transformers at scale, while SGD with momentum, the workhorse of computer vision, is reported to train the transformers of modern language models poorly ([[sreckovic2025batch]], Section 1; [[kunstner2023noise]], Section 1). The question is open: every account the literature offers — heavy-tailed noise, the similarity of Adam to [[Sign descent (definition)|sign descent]], [[Directional sharpness|directional sharpness]], heavy-tailed class imbalance, the batch size itself — explains part of the evidence and leaves the rest, and the open problem [[Why adaptive methods beat SGD on transformers]] collects what would be needed of an answer. This page states the measurements an answer has to fit, the statements each account rests on, and where each account stops; the sibling page [[Adaptive gradient methods]] collects what is proved about the methods themselves.

The wiki has no figure that plots a training curve of a transformer or the directional sharpness of an update along a run, so the page shows none.

## Intuition

The two optimizers differ in what they do with the size of the gradient in each coordinate. SGD takes one step for the whole vector: the step is proportional to the gradient, so a coordinate with a large gradient dominates it. An adaptive method sets the step of every coordinate by a running average of that coordinate's own gradient and of its square, so a coordinate whose gradient is large is scaled down and a coordinate whose gradient is small is scaled up; at the extreme, [[Sign descent (definition)|sign descent]] discards the magnitude entirely and moves every coordinate by the same amount. The measurements below say that the gap is not primarily due to robustness to the noise of the gradient estimate — it grows when the noise is removed — and which component of Adam carries it is the question the papers disagree about, each offering a different property of the update or of the problem.

The three properties of the problem that the accounts isolate are:

- **the curvature is uneven across coordinates.** A trained transformer has a small fraction of the coordinates with both large gradient and large curvature, and the SGD update points along them, so its step is limited by the sharpest of them ([[pan2023toward]], Section 3.2 and Section 4.2). Clipping keeps the gradient on the sharp coordinates from being large, so a larger learning rate can be used although the Hessian is unchanged ([[pan2023toward]], Section 4.2).
- **the gradient of a class is proportional to the frequency of the class.** In text, token frequencies are heavy-tailed, and a gradient step scales the progress on a rare token by its frequency, while a sign step is blind to it ([[kunstner2024heavytailed]], Sections 2 and 3).
- **the batch size changes the mean update of signed methods but not that of unclipped SGD.** At fixed parameters and learning rate, the mean update of SGD does not depend on the batch size, while the mean update of a signed method grows with the signal-to-noise ratio of the batch, so a larger batch accelerates the signed method and not SGD ([[sreckovic2025batch]], Section 5).

Each of these is a property of the update direction or of the data, and each is silent on why the other two are not the explanation; the accounts each leave part of the evidence unexplained, so no one of them is complete.

## The smallest model that shows it

The smallest model is the diagonal quadratic of [[pan2023toward]], Section 1. Let the training objective be

$$f(\theta) = 100\,\theta_1^2 + \sum_{i>1} \theta_i^2 ,$$

whose gradient is $200\,\theta_1$ in the first coordinate and $2\,\theta_i$ in every other, and whose Hessian has spectral norm $200$. [[Gradient descent (definition)|Gradient descent]] with a step size above $1/100$ diverges along the first coordinate, and with a smaller one it moves along the others by a factor $1 - 2\eta$ close to $1$: the step size that the worst coordinate allows is the step size every coordinate has to take, and the minimum is reached slowly. An update that scales each coordinate by its own gradient — adaptive algorithms, signSGD, or clipping the first coordinate — can use a much larger learning rate and converge in a few steps.

![[Adam reduces the loss faster than SGD on a diagonal quadratic with uneven curvature]]

The quadratic says what coordinate-wise scaling buys when the curvature is uneven across coordinates. What plays the part of the first coordinate in a trained transformer is what the measurements below are about: [[pan2023toward]] find that a small fraction of the coordinates carries both large gradient and large curvature, and state the positive correlation between the two as a conjecture (Section 4.2).

## Formal statement

The statements below are what the page shows; each names its source and where in the source it stands, and its conditions are in its note. They are ordered as the evidence: first the measurement of the gap, then the accounts.

The gap does not shrink when the minibatch noise is removed, which is the measurement every account has to fit first:

![[The gap between SGD and Adam on a transformer does not shrink in full batch]]

The gap is not a property of the full batch alone: over a sweep of more than a thousand training runs of transformer language models it is large at the batch sizes in common use and shrinks when the batch size falls, while Adam's own performance is barely affected:

![[Reducing the batch size shrinks the gap between SGD and Adam on a transformer language model]]

The first account replaces noise by the update. In full batch, sign descent with momentum closes most of the gap, and normalized gradient descent — which divides the step by the gradient norm — closes less of it:

![[Sign descent closes most of the gap between SGD and Adam in full batch]]

The second account replaces noise by the curvature along the update. The directional sharpness of the SGD update is much larger than that of the adaptive updates at the same point of the same run:

![[The SGD update on a transformer has a much higher directional sharpness than adaptive updates]]

The theorem behind the coordinate-wise account bounds one step of clipped gradient descent under a condition on the Hessian:

![[Clipped gradient descent reduces the loss more than gradient descent when a small fraction of the coordinates carries the curvature]]

The account in terms of noise has a theorem behind it, which says what clipping buys when the noise may have no finite variance:

![[Clipped stochastic gradient descent converges under heavy-tailed noise]]

and the experiment that tests the practical claim finds that global clipping alone does not close the gap:

![[Global gradient clipping does not close the gap between SGD and Adam on a transformer language model]]

The account in terms of class imbalance has a theorem behind it, in a stripped-down continuous-time setting: gradient flow decreases the loss of a class at a rate proportional to the inverse of its frequency times time, while sign descent decreases it exponentially fast in time, whatever the frequency:

![[Under heavy-tailed class imbalance gradient descent is slow on the low-frequency classes while sign descent is not]]

## Evidence and limits

The measurements are of three kinds, and each has a limit that the sources state themselves.

The full-batch measurement of [[kunstner2023noise]] is on a small transformer on PTB with a constant step size tuned by a grid search at each batch size, and the source states that warmup or a decaying schedule might change the behaviour of SGD, and that the two image tasks of the paper show the trend less clearly (Section 5.1). The sweep of [[sreckovic2025batch]] is at academic scale — models up to 1B parameters on SlimPajama and FineWeb — and its ranking is at a fixed token budget: at a fixed number of steps, large-batch SGD keeps improving with more steps (Section 2.3). The sweep varies the depth and the size of the transformer, 12 and 24 layers and up to 1B parameters, but not the family, and [[pan2023toward]] report that on ResNet classification the directional sharpness of adaptive methods can be worse than that of SGD (Appendix E), so the measurements are about transformers and not about deep learning in general.

The accounts each stop at a place the sources name:

- **Heavy-tailed noise and clipping.** [[zhang2020adaptive]] prove the rate of clipped SGD under an $L$-smooth objective and a moment condition on the noise, and design a coordinate-wise clipping rule that surpasses Adam on BERT, but the theorem is about an arbitrary smooth objective and the noise condition is assumed, not derived from the transformer; and the source's own PTB experiment finds that global clipping speeds SGD up without closing the gap (Section 5.1). The measurement of the noise itself is on [[Heavy-tailed gradient noise]], which also records the measurements that disagree with the heavy-tailed picture at large batch sizes.
- **Sign descent.** [[kunstner2023noise]] state that there is limited theory explaining the benefits of sign descent in deep learning, and that why sign descent works in the deterministic setting has not been explored (Section 5); the source also reports that sign descent can be worse than SGD at small batch sizes, so the account has to explain a behaviour that changes with the batch size.
- **Directional sharpness.** [[pan2023toward]] measure the curvature at points of a run and prove a worst-case statement about one step; the positive correlation between the coordinates of the gradient and of the Hessian is stated as a conjecture (Section 4.2), and the paper gives no convergence rate for Adam.
- **Class imbalance.** [[kunstner2024heavytailed]] prove their separation for gradient flow and continuous-time sign descent on a problem in which every sample of a class is the same vector; the source calls the setting oversimplified and biased towards sign descent, and its theorem is about sign descent as a proxy for Adam, not about Adam with momentum and bias correction.
- **The batch size.** [[sreckovic2025batch]] show that the accounts above do not explain why increasing stochasticity shrinks the gap, and propose a mechanism — the batch-dependent mean update of signed methods — supported by a stochastic differential equation approximation and finite-time bounds for signed methods without momentum; the bounds rest on symmetry assumptions on the noise, and the source states that its measurements of directional sharpness do not by themselves explain why the diagnosis changes with the batch size (Sections 3 and 5).

What is proved on the advantage is the imbalance result, in its stripped-down setting; what is measured is the gap and the quantities above; neither of the two sources that prove a theorem on this topic — [[pan2023toward]] and [[sreckovic2025batch]] — proves a rate for Adam. The open problem [[Why adaptive methods beat SGD on transformers]] states what an answer would have to show.

## Relation to other ideas

- [[Adaptive gradient methods]] is the page on the methods themselves: the factorization of Adam's update into sign and variance-adaptation factor, the convergence results and the counterexamples. This page is about the gap between the two families on transformers, and the factorization is the algebraic fact that connects them: [[balles2018dissecting]] write Adam's update as the sign of the momentum times a variance-adaptation factor, but the sources do not treat the sign-descent measurements as evidence about Adam's behaviour — [[kunstner2023noise]] points out that Adam outperforms sign descent at small batch sizes, so the difference between the two algorithms is what is left to explain.
- [[Sign descent]] collects the convergence theorem for sign descent on smooth non-convex objectives and the stochastic-quadratic comparison of [[balles2018dissecting]], on which the expectation that the sign helps on noisy, ill-conditioned problems rests.
- [[Directional sharpness]] is the quantity the second account measures; it is the curvature of the loss along the update direction, and unlike [[Sharpness]] it is a property of the algorithm's step and not only of the landscape.
- [[Gradient clipping]] and [[Heavy-tailed gradient noise]] are the noise account's two sides: the theorem on clipped SGD under heavy-tailed noise and the measurements of the tails of the gradient noise itself, which the page records as contested.
- [[Critical batch size]] and [[Batch size and learning rate scaling]] are the neighbouring questions about the batch size: the critical batch size is where larger batches stop reducing the number of steps for a given algorithm, and the gap above is one of the reasons the two optimizers have different critical batch sizes.
- [[Learning rate schedules and warmup]] and [[Momentum]] are the recipe the measurements condition on: the full-batch measurement uses a constant step size, and the source states that warmup or decay might change the behaviour of SGD; momentum is what makes SGD competitive with Adam at small batch sizes, where its gap to Adam falls from 102.280 to 2.184 perplexity points ([[sreckovic2025batch]], Table 1).
- [[Convergence of Adam]] is where the convergence theorems for Adam live; none of them compares Adam with SGD on a transformer loss, which is the gap this page records.
- [[Optimizer-dependent implicit bias]] is the planned page on what the choice of optimizer does to the solution training selects; the measurements here are about training loss, and the one source that reports held-out loss states that the optimizers which reach a lower training loss also reach a lower test loss faster, before over-fitting ([[kunstner2023noise]], Section 5.1).
