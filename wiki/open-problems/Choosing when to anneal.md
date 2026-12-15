---
type: open-problem
summary: "Can the training trajectory reveal when lowering the learning rate will help more than continuing at its current value?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> Given the loss and gradient history of a run so far, can one decide — before the fact rather than by tuning after it — when lowering the learning rate will reduce the final loss more than holding it at its current value, as a function of the task's difficulty and the model's capacity?

## The question

No paper states this question as a single conjecture, so the page states no conjecture of its own. What the four sources below share is a schedule that holds a large rate for most of training and decays it at the end, and a partial answer to *why*: the decay reveals progress that a sustained rate obscures. What is missing for a precise statement is a rule that reads the trajectory and returns the moment to begin the decay, and a class of problems over which the rule is stated. The question is the *when* half of the question [[Step size and solution selection]] asks about the step size; the sources answer *that* a final decay helps, and *what* it does to the loss, but not *when* to start it from the data of the run itself.

## What is known

The partial results below each answer a piece of the question in one setting. [[wen2024river]] gives the mechanism on a river valley loss: at a constant rate the expected loss carries a hill term linear in the rate,

![[Under a river valley landscape the expected loss of SGD at a constant rate exceeds the river loss by a hill term linear in the rate]]

and a decaying schedule lowers that term linearly with the rate while the iterates keep progressing along the river,

![[Under a river valley landscape a decaying schedule lowers the hill term linearly with the rate]]

both proved for [[Stochastic gradient descent (definition)|SGD]] under the [[The loss is a river valley landscape]]. [[li2026optimal]] answers *when* in a model class: in power-law kernel regression the optimal schedule switches from power decay from the start to a delayed decay exactly when the task is hard relative to the capacity, at a critical source exponent,

![[In functional scaling law regression the optimal schedule switches from power decay to delayed decay at a critical source exponent]]

[[schaipp2025agreement]] answers *what the decay buys* in a bound: under the subgradient bound the constant schedule carries a logarithmic term in the horizon and the warmup-stable-decay schedule's bound does not, so the cooldown removes that term,

![[Under the convex subgradient bound the warmup-stable-decay schedule improves on the constant schedule by a logarithmic term that the cooldown removes]]

and [[dremov2025cooldown]] measures *which shape* works in practice: in pretraining a transformer, cooldown shapes differ in final loss through a bias-variance trade-off across data permutations,

![[Cooldown shapes in language-model pretraining trade bias against variance]]

The first four are proved theorems and the last is an empirical observation; the page's tables sort them by setting and by how they are known. None of them turns the trajectory into a decision rule, which is what the question asks for.

## What a solution would have to show

A solution would be a rule, stated over a named class of problems, that reads the loss and gradient history of a run and returns the fraction of the horizon at which to begin the decay, and that is shown to lose at most a bounded factor against the best schedule of that class — or a proof that no such rule can exist, by exhibiting two problems with the same trajectory segment up to that point but different optimal decay moments. What the results above leave out of it is exactly this: [[wen2024river]] and [[schaipp2025agreement]] show a decay helps and what it removes, [[li2026optimal]] places the transition at a critical exponent computed from the spectrum and the target, but in all three the decay moment is a property of the problem known in advance, not a quantity read off the running trajectory; [[dremov2025cooldown]] finds the best shape by trying shapes, not by reading the run. A rule would have to connect an observable — the hill term, the rate of progress along the flattest direction, the bias-variance balance — to the moment, and say how much it loses when the observable is noisy.

## Approaches tried

[[wen2024river]] analyses the schedule on a river valley loss and derives the decaying schedule that maximises the loss-decrease rate on a quadratic near the river; it went as far as showing the decay removes the hill term linearly in the rate, and stopped at a schedule chosen for a quadratic model rather than read from the run, with the length of the decay phase left to tuning. [[li2026optimal]] optimises the schedule over the functional scaling law for kernel regression and located the transition between immediate and delayed decay at a critical source exponent; it stopped at a problem-dependent boundary that the stability constraint decides, not at a trajectory-readable rule, and its experiments confirm the direction on small models. [[schaipp2025agreement]] matched a convex subgradient bound to language-model loss curves and showed the cooldown removes the bound's logarithmic term; it stopped at an upper bound for convex objectives whose match to non-convex training is empirical, and its simulations tune the cooldown fraction rather than predict it. [[dremov2025cooldown]] measured cooldown shapes across data permutations and read the ranking off a bias-variance trade-off; it stopped at a description of which shapes work for one model and dataset, with the shape chosen by comparison rather than by a rule from the trajectory.