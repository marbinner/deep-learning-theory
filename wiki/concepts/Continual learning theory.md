---
type: concept
summary: "What can be guaranteed when tasks arrive one after another and the data of earlier tasks is gone."
home: "[[Generalization]]"
prerequisites: ["[[Catastrophic forgetting]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Continual learning theory asks what a learner can promise when tasks arrive one after another: with tasks that share an optimum, forgetting is avoidable in principle and a bounded amount of stored data is enough; with arbitrary tasks, the PAC model's memory lower bound says memory must grow with the number of tasks in the worst case; and in the solvable models, what a learner keeps is set by the geometry of the tasks, not by the amount of data alone.

**Continual learning theory** is the study of what can be proved about learning a sequence of tasks in the order they arrive, with the data of the earlier tasks gone or nearly gone. Its subject is the guarantee, not the phenomenon: [[Catastrophic forgetting]] is what happens to a network trained by plain stochastic gradient descent, and this page collects what the theory says about when the erasure can be prevented, what it costs, and how much of it is forced. The page sits with the other pages of the Generalization hub that score a learner by the tasks it has seen: [[Meta-learning theory]] trains on many tasks at once, [[Task arithmetic and model merging]] combines finished tasks after the fact, and this page asks what survives the order of the tasks.

## Intuition

The setup is a sequence of tasks $1,\dots,T$ with their own data distributions, learned in order, and a learner that carries a finite memory from one task to the next; the data of a task may be drawn as many times as the learner likes while it is there, and only the memory state survives the next task ([[Continual PAC learning of a sequence of realizable tasks]], [[chen2022memory]]). Three questions decide what can be proved, and the three answers below are the three parts of the claim above.

> [!notation]
> - $T$ — the number of tasks in the sequence.
> - $\alpha$, $\beta$ — the rotated-subspace fraction and the overparameterization proxy of the two-task rotation model, as [[A random orthogonal task rotation gives an exact worst-case forgetting that depends on the rotated subspace dimension]] declares them.

**Is there a setting where forgetting is avoidable in principle?** Yes, and it is the setting in which the tasks are not in conflict: if every task's objective has a global minimizer in common with all the others ([[All tasks share a global minimizer]]), then a learner that fits each new task exactly but only inside the settings that already fit all the earlier ones never leaves an earlier task's optimum. [[peng2023ideal]] call this learner the [[Ideal Continual Learner]], prove that it solves every task optimally, and prove that what it stores is minimal: stored information that does not reveal every common minimizer forces either the conclusion that no common minimizer exists or forgetting.

**What does it cost to keep every task?** Without the shared-minimizer condition the cost is unavoidable and grows with the sequence. In the PAC model of [[chen2022memory]], where the tasks are arbitrary realizable binary tasks over a finite universe and the learner's memory is a finite string of bits, any continual learner, even an improper one, needs memory growing linearly in the number of tasks. The rehearsal theory of [[peng2023ideal]] shows the other side: when the tasks have a shared population minimizer and the parameters and losses are bounded and Lipschitz, storing $s_t$ samples per task and retraining on them bounds the sum of the all-task population losses by the sum of the per-task optima plus a uniform-convergence term that grows with the number of tasks and shrinks with each $s_t$, and the bound depends only on the stored counts, not on which samples are stored.

**What decides how much is forgotten in the settings in between?** The geometry of the tasks. In the solvable linear models — two tasks that differ by a random rotation of a subspace ([[goldfarb2024joint]]), many tasks that share a latent factor with correlated mixings ([[li2025optimal]]) — the forgetting is computed in closed form and depends on how the tasks overlap and on the order they arrive in. In the wide-network theory of [[shan2024order]], what predicts forgetting is not the overlap of the tasks' inputs but the interaction between the tasks' rules and the features relevant to them: two tasks that share the relevant features but use different rules on them are the ones that conflict, and the conflict measures the forgetting.

## The smallest model that shows it

The smallest setting in which forgetting appears as a theorem is the two-task linear model of [[goldfarb2024joint]]: two regression tasks with shared labels, the second task's data matrix the first multiplied by a random orthogonal transformation that rotates a random $\rho$-dimensional subspace and fixes its complement, squared loss, and each task fitted to its least-squares solution from zero. The worst-case expected forgetting has a closed form in the rotated-subspace fraction $\alpha$ and the overparameterization proxy $\beta$ of the source (its $\beta$ in that note's notation), and the form says what the phenomenon depends on: at high overparameterization the normalized forgetting is largest at intermediate similarity, while near the interpolation threshold it increases with the rotation. Task similarity and forgetting are not monotonically related in general, and which way they relate depends on the regime of the model. The source checks the closed form against simulations of its own average-case data model (Section 2.4) and on partially permuted MNIST and EMNIST with a 2-layer MLP (Section 3), with the cap-shaped forgetting strongest at intermediate permutation size at width 400 and weaker at width 20 or 40.

![[A random orthogonal task rotation gives an exact worst-case forgetting that depends on the rotated subspace dimension]]

At the other end, the smallest setting in which forgetting is forced is [[chen2022memory]]'s PAC model: realizable binary tasks over a finite universe, a learner with a finite bit memory, and a hard sequence of tasks chosen from the constructed hypothesis class (Theorem 1.1 of the source). The memory lower bound there is about the number of bits, not about retained examples; the rehearsal bound of [[peng2023ideal]] is about samples, not bits, and the two are stated in different models, so the page reads them side by side rather than as one complement: a learner that must keep every task of an arbitrary sequence needs memory growing with the sequence, while [[peng2023ideal]] bounds what rehearsal can guarantee when the tasks share a minimizer.

## Formal statement

The guarantee, when the tasks share an optimum, is the sufficiency of the ideal learner:

![[Peng's ideal learner never forgets when the tasks share a minimizer]]

It holds under the empirical shared-minimizer condition [[All tasks share a global minimizer]]; its population counterpart is [[Tasks have a shared population minimizer]], and the generalization theorems of [[peng2023ideal]] that turn the recursion into a learner with bounded population error are [[Rehearsing stored examples per task bounds the all-task population error by a uniform-convergence term]] and the bound of its Theorem 1 for the empirical learner.

The cost of the guarantee, when the tasks are arbitrary, is the memory lower bound:

![[Memory must grow linearly with the number of tasks for a continual PAC learner]]

It holds under [[Continual PAC learning of a sequence of realizable tasks]] and says that no finite memory budget is uniform in the number of tasks.

Between the two, the solvable models say what forgetting is made of. In the wide-network Gibbs theory of [[shan2024order]], under [[Sequential training with a weight-change penalty]] and in the strong-penalty limit, the short-term forgetting of two tasks equals twice their conflict, built from the relevant-feature and rule similarities and not from the overlap of their inputs:

![[Task conflict through the shared features predicts short-term forgetting in a wide network]]

In the linear teacher-student model of [[li2025optimal]], with tasks that share one latent factor and are fitted sequentially to their least-squares solutions from zero, in the limit where the latent dimension is much smaller than the input dimension the final error depends on the task order through the strictly upper-triangular part of the input correlation matrix, so permuting the order changes it:

![[Task order changes the final error in a linear teacher-student model through the upper-triangular correlation matrix]]

And replay, the intervention the theory of [[peng2023ideal]] justifies, has an exact answer in the terminal-phase feature model of [[lanzillotta2026heads]]: any non-empty buffer keeps the past-task feature signal-to-noise ratio positive, while the classifier fitted to a finite buffer remains under-determined until the buffer approaches the full dataset.

![[A non-empty replay buffer keeps past-task feature separability positive in the sequential neural collapse model]]

## Evidence and limits

The evidence is of three kinds, and each has a limit the others do not share.

- **The proofs are about models.** The rehearsal bound assumes a shared population minimizer, bounded parameters and Lipschitz losses, and i.i.d. samples per task; the memory lower bound is about bits in a PAC model with arbitrary finite tasks; the two-task rotation result is about two tasks, a training loss and one random transformation; the wide-network formula is a replica calculation in an infinite-width limit with a strong weight-change penalty, which its own source calls a simplification of its full theory. None of the four is a theorem about a network trained by stochastic gradient descent on real data, and none says what happens when the assumptions break: tasks that conflict in the rehearsal bound, more than two tasks in the rotation model, finite width in the wide-network theory.
- **The theory and the experiments meet on benchmarks, and not exactly.** [[zhang2022feature]] show on synthetic regression tasks that a shared feature is corrupted while it is absent from the current task — feature-level forgetting, which the page reads alongside the wide-network theory rather than as its test; [[lanzillotta2026heads]] show that the feature-level and classifier-level kinds of forgetting separate empirically, small buffers keeping the representation separable while the readout still collapses; and [[goldfarb2024joint]] check the cap-shaped dependence of forgetting on permutation size on partially permuted MNIST and EMNIST, at width 400 and weaker at width 20 or 40. The checks are on the models' own terms, at sizes far from practice.
- **The interventions are empirical.** Elastic weight consolidation and synaptic consolidation keep permuted-MNIST and split-MNIST tasks from being forgotten ([[kirkpatrick2017overcoming]], [[zenke2017continual]]), and gradient-based buffer selection does so in the online setting ([[aljundi2019gradient]]), but none of these is a guarantee the theory proves; the penalty scaling factors of [[kirkpatrick2017overcoming]] and [[zenke2017continual]] are set by hyperparameter search on each benchmark, and [[kirkpatrick2017overcoming]]'s own perturbation experiment suggests the Fisher-based estimate of parameter importance can be wrong. The theory's reading of these interventions is the page's own: a reason to expect the shared-minimizer setting to be the easy one and the conflicting one to be hard, and a formula for what the conflict is made of.

The open questions are collected on the pages this wiki keeps for them: [[Memory needed for continual learning]] asks how many examples must be retained over a rotating latent subspace, and [[Dependence on task order]] asks whether pairwise measurements of transfer can order three or more tasks.

## Relation to other ideas

- [[Catastrophic forgetting]] is the phenomenon this theory explains in part: the theory says when it is forced, when it is avoidable, and what it is made of in the solvable models. The phenomenon page holds the experiments; this page holds the guarantees.
- [[Meta-learning theory]] is the companion in the Generalization hub: there the learner is trained on many tasks at once and scored by adaptation to each, here the tasks arrive in order and the question is what survives between them. Both ask how the relation between tasks decides what a learner can do.
- [[Task arithmetic and model merging]] combines finished tasks by arithmetic on their weights; its theory of when addition works is the same question as this page's in the language of task vectors — whether the moves of the tasks interfere — and its failure on interfering tasks is the shared-minimizer condition of [[peng2023ideal]] seen from the other side.
- [[Linear mode connectivity]] asks whether the solutions of different tasks are joined by low-loss paths; the empirical finding that a multitask solution is linearly connected to the continual solution it continues ([[A multitask solution is linearly connected to the continual solution it continues]]) is evidence that the region of low error of an old task can survive the learning of a new one, which is what the shared-minimizer condition says in the language of sets.
- [[Loss of plasticity]] is the limit of the same story in the other direction: a network trained long on a changing task loses the ability to learn new ones, so the cost of continual learning is not only forgetting the old but becoming unable to take in the new.
- [[In-context learning as Bayesian inference]] and the other pages on in-context learning are the setting in which the sequence of tasks is given as demonstrations instead of as a stream of datasets: there the learner never revisits its parameters, and the question of what survives between tasks becomes the question of what the context carries.
