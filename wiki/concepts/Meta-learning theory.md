---
type: concept
summary: "Bounds for learning a learner from many related tasks."
home: "[[Generalization]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A meta-learner trains one initialization on many tasks so that a few gradient steps from it fit each new task; the wiki holds proved rates for a min-max reformulation of that training, one heuristic reading of what its gradient does, and the empirical evidence that the procedure learns few-shot classifiers.

**Meta-learning theory** is the theory of learning from a distribution over [[Task|tasks]] rather than from one task: the learner is scored by how well it adapts to each task after a few steps from a shared initialization, and it is trained on many tasks at once. The procedure itself is old — the wiki's [[Model-agnostic meta-learning (definition)|MAML]] paper of [[finn2017model]] states it and reports its few-shot results — and its theory is recent and thin. Three statements are collected here: the min-max reformulation of [[collins2020task]], which proves convergence rates and a generalization bound for an algorithm built on it; the leading-order analysis of [[nichol2018first]], which says what the meta-gradient of MAML, of first-order MAML and of Reptile does; and the empirical finding of [[finn2017model]] that the procedure learns state-of-the-art few-shot classifiers.

## Intuition

The setup is the one [[finn2017model]] states: a distribution over tasks, each with its own loss and input distribution ([[Task]]), and a learner that is scored by the loss it reaches after adapting to a task. The quantity to minimize is the [[Meta-objective]], which [[nichol2018first]] writes with the inner loop on a task's train points and the loss on its test points,

$$\min_{\theta}\; \mathbb{E}_{\tau_{\mathrm{task}}}\left[ \ell_{\tau_{\mathrm{task}},\mathrm{test}}\left(U_{\tau_{\mathrm{task}},\mathrm{train}}(\theta)\right) \right].$$

Two things follow from the two levels. The outer level moves the initialization $\theta$ across tasks, and its gradient passes through the inner-loop update: it is a gradient through a gradient, which is what makes MAML cost an extra backward pass. The inner level adapts to one task: [[finn2017model]] aim to optimize the parameters such that "one or a small number of gradient steps on a new task will produce maximally effective behavior on that task" (Section 2.2), and the source of the min-max formulation says its assumptions on the per-task losses are needed "due to the nested structure of $\hat{F}_{i}$".

The three papers answer three different questions. [[collins2020task]] replaces the average meta-objective by the min-max objective — minimize the maximum task loss over the meta-training tasks, with the task weights as the maximizer — because the solution of the average objective "may perform arbitrarily poorly on tasks that differ significantly from the average task instance", and it proves rates for its algorithm on the min-max objective. [[nichol2018first]] ask what the meta-gradient of MAML actually does, and answer: to leading order it is the gradient of the expected loss minus a term that maximizes the alignment of the gradients on different minibatches of one task. [[finn2017model]] ask whether the procedure works in practice, and answer on two few-shot benchmarks.

## The smallest model that shows it

The smallest setting in which the mechanism is visible is the one [[nichol2018first]] build: one-dimensional sine-wave regression, in which a task is described by two numbers alone. A task is a pair of amplitude and phase, $a$ and $b$, giving the wave $f(x) = a \sin(x + b)$, with $a$ and $b$ drawn uniformly; the loss is the squared error on the whole interval. The expected function over tasks is the zero function, so training on the expected loss is useless, and the tasks differ from one another by an amplitude and a phase. The source reports that MAML and Reptile give an initialization that outputs approximately zero before training on a task, but whose internal feature representations are such that after training on the sampled datapoints the network closely approximates the task's function (its Section 4). The source uses the case study to show MAML and Reptile adapting to a sampled wave, against a randomly initialized network (its Section 4). Its Section 5 gives the three meta-gradients with different coefficients on the alignment term, and its Section 6 reports that MAML, first-order MAML and Reptile have very similar performance on [[Omniglot]] and Mini-ImageNet.

## Formal statement

The proved statements are of [[collins2020task]], which reformulate meta-training as the min-max problem of minimizing the maximum task loss over the meta-training tasks, over the parameters and the task weights:

![[The min-max meta-training solution reaches an epsilon-accurate duality gap at the optimal rate in the convex setting]]

![[TR-MAML converges to an stationary point of the min-max objective at a rate of epsilon to the minus five in the nonconvex setting]]

Both hold under the source's task-loss assumptions: the convex theorem under [[Per-task losses bounded, Lipschitz and with Hessian bounded below]] with each per-task meta-loss $\hat F_i$ convex (and the parameters in a ball), the nonconvex one under that assumption and [[Train-batch losses smooth and Hessian-Lipschitz]], with the parameters in all of $\mathbb{R}^d$ (Theorem 2) or in a compact convex set (Theorem 3). What the min-max solution does on tasks it has not seen is the question of the generalization theorem, which bounds the loss of a new task whose distribution is a mixture of the meta-training task distributions:

![[A new task inside the convex hull of the meta-training tasks has loss bounded by the min-max objective plus a Rademacher term]]

The reading of the meta-gradient is an expansion, not a theorem, and is stated as one:

![[The first-order meta-gradient of MAML is the average gradient minus a term that maximizes within-task gradient alignment]]

The definitions behind all of them are the ones the statements use:

![[Task]]

![[Meta-objective]]

![[Duality gap]]

## Evidence and limits

The evidence for the procedure is empirical and comes from [[finn2017model]]: on 5-way few-shot image classification the model MAML learns achieves results the source calls comparable to or outperforming the state of the art on held-out Omniglot characters and on MiniImagenet, with the source noting that the Omniglot comparison may not be strictly comparable because the prior work's splits were not available.

![[MAML matches or outperforms state-of-the-art few-shot classifiers on Omniglot and MiniImagenet]]

The limits of the wiki's theory are the limits of its sources, which are three and different.

- The rates are for the min-max objective and the TR-MAML algorithm of [[collins2020task]], not for the average objective of [[finn2017model|Finn et al. 2017]]; what the solution of the average objective does on new tasks is not bounded by this page. The convex rate is proved for convex per-task meta-losses; the nonconvex one reaches an $(\varepsilon,\delta)$-stationary point, which is the right notion without convexity but not a global minimum. The generalization bound is for a new task inside the convex hull of the meta-training task distributions: the source's own framing is that the average solution "may perform arbitrarily poorly on tasks that differ significantly from the average task instance", and the bound says only that the min-max solution covers the full convex hull.
- The meta-gradient expansion of [[nichol2018first]] is a Taylor approximation and holds only for small inner step sizes times the number of inner steps; the source states this where it derives it. It is a reading of what the meta-gradient does, not a statement about the loss of the learned initialization.
- The empirical finding is two benchmarks with the protocol their sources follow: the MAML numbers are table entries, the Omniglot results may not be strictly comparable since the prior work's splits were not available, and the source reports no theory. What the meta-objective does on tasks outside these two benchmarks is not measured here.

What this page does not hold is a bound on the meta-objective of the average objective itself, any statement about how the number of meta-training tasks, the number of inner steps or the inner step size enters the loss on a new task, and any theorem for the deep nonlinear models that the experiments use. The wiki has no figure of meta-learning, so the page shows none.

## Relation to other ideas

- [[Fine-tuning theory]] is the nearest subject: it asks what adapting a pretrained model with little data does, and [[tripuraneni2020theory|Tripuraneni et al. 2020]] bound what a representation learned from training tasks saves a new task, in a two-phase procedure that learns the shared representation from the first $t$ tasks and then estimates the new task's function from fresh samples based on the representation learned in the first phase.
- [[Representation learning for transfer]] is the wider question of when a representation learned on other tasks helps a new one; [[collins2020task]] bounds the loss of a new task whose distribution is a mixture of the meta-training task distributions, at the min-max solution of its meta-training objective.
- [[In-context learning as gradient descent]] is the computation that happens inside the prompt rather than across tasks: a layer whose weights implement one step of gradient descent on the in-context examples. [[vonoswald2023transformers]] construct explicit weights for a linear self-attention layer that induce an update identical to a single step of gradient descent on a mean squared error loss, and aim to bridge the gap between in-context and meta-learning, showing that in-context learning in Transformers can be an emergent property approximating gradient-based few-shot learning within its forward pass; the connection is the paper's own, and this page's meta-learning sources state no such relation. [[In-context learning as Bayesian inference]] gives the other account of in-context learning.
- **What is open.** A bound on the meta-objective of the average objective; a statement that puts the number of meta-training tasks, the number of inner steps and the inner step size into the loss on a new task; and any theorem that reaches the models the experiments use.

## Research on this topic

No original research on this page yet.