---
type: open-problem
summary: "At equal compute, when does presenting easy examples first change final test error even after both training orders reach zero training error?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> Fix a model, an optimizer and a step budget, and two presentations of the same training set that differ only in the order of the examples — one easy first, one shuffled. Both runs reach zero training error within the budget. Does the order in which the examples were presented change the final test error, and if so, under what conditions on the task, the model and the optimizer?

## The question

No paper states this question as a conjecture, so the page states no conjecture of its own. What is missing for a precise statement is a setting in which both orders are known to reach zero training error — an interpolating setting — and a measurement of final test error there; every source below measures something else. The empirical sources measure when generalization arrives, not the error at the end of a run that has already interpolated: [[kotte2026order]] reports transition times, and most of the runs it censors do not fit the training set either (Section 5.6). The analytical sources measure the whole trajectory and the endpoint of a run that reaches it: in a solvable online teacher-student model the final accuracy of the curriculum and of no curriculum differ little, and both beat an anti-curriculum ([[saglietti2022analytical]], Section 3), and in batch learning of a convex model the final minimum is fixed by the last slice alone (Section 4). The proved source bounds one step of stochastic gradient descent and says nothing about the final minimum ([[weinshall2020theory]], Theorem 3.3). The question asks for the one measurement none of them makes: the final test error of two runs, both of which have driven the training error to zero, presented with different orders.

## What is known

The partial results below answer pieces of the question in the settings where they are proved or measured. None of them measures final test error after both orders reach zero training error, and the page's table of them by setting sorts them by model and architecture, not by that measurement.

**Order alone changes when generalization arrives, at equal exposure.** The closest controlled evidence is on delayed generalization in six algorithmic tasks with small transformers, where the source reserves the name grokking for the runs that fit the training set first and reports that only three of the six tasks are grokking in that strict sense (Section 4, Limitation 4): with every example of the training set seen equally often and only the order of the stream differing, a single global sort of the training set by difficulty blocks the transition within the step budget on four of six tasks, and delays it $7.5\times$ to $61\times$ on the other two, in either direction,

![[A difficulty sort blocks grokking at fixed exposure]]

The delay is a dose response in the length of the sorted stretches: at fixed exposure the transition time rises with the length of the sorted stretches on every task, setting in on modular addition modulo 97 at stretches of about 22 steps,

![[The delay of a difficulty sort grows with the length of the sorted stretches]]

and the effect is not of fine-grained order: when every epoch is one full pass over the data, sorting within each epoch costs at most $1.9\times$ with the main difficulty keys,

![[A curriculum applied within epochs costs little on six algorithmic tasks]]

The source reads the difference as follows: what separates the global sort from the epoch sort is not the order within any stretch, which is sorted in both, but whether each stretch covers the whole difficulty range (Section 5.2). It reads the delays as the recent support of the stream — which examples the optimizer has seen recently — acting on the transition, and its replay experiment supports that reading: replacing a fraction of the slots of every batch by examples from a shuffled pass over the whole training set restores the transition in every task and direction,

![[Random and difficulty-selected subsets delay the transition, and replay from the whole training set restores it early]]

These four results are empirical and are about the transition time, not about the final test error of a run that has interpolated: the source reports that at the end of the budget most censored runs do not fit the training set either, with a median final training accuracy of $0.09$ over the censored cells, so for most of them the delay is not memorization without generalization (Section 5.6), and its runs do not reach the setting the question asks about.

**In solvable models the order changes when the accuracy arrives, and the endpoint little or not at all.** In a sparse one-layer teacher-student model trained online in the high-dimensional limit, with each protocol's parameters optimized separately, a curriculum of easy examples first reaches a higher test accuracy throughout training than no curriculum, and an anti-curriculum that presents the hard examples first is worst, but the advantage is mainly a speed-up and the final accuracy of the curriculum and of no curriculum differ little,

![[Curriculum learning speeds up online learning in a sparse teacher-student model]]

In batch learning of a convex teacher-student model, where each phase minimizes its slice exactly, the final minimum is the minimizer of the last slice alone, so the order of the earlier slices changes nothing unless the loss couples the phases,

![[A curriculum has no effect in batch learning of a convex teacher-student model without a coupling between phases]]

Both are derived in the high-dimensional limit by the replica method rather than proved at finite size, as far as this page can tell from Sections 3 and 4 of the source, which state no theorem; the second is about the minimum exact optimization reaches, not about the path of a finite run.

**The proved speed-up is about one step.** For linear regression with a symmetric data distribution, stochastic gradient descent on an example of smaller ideal difficulty score has an expected convergence rate at least as large,

![[The expected convergence rate of SGD decreases with the ideal difficulty score in linear regression]]

The theorem is about one step and a fixed current hypothesis; it does not by itself say that a full curriculum reaches a better minimum or a better final test error.

**In deep networks the gain in generalization error is confined to hard tasks.** With a curriculum ranked by the margin of a transfer classifier on CIFAR-100 subsets and STL-10, the paper reports that learning at the beginning of training was always faster, while a lower generalization error was seen only when the task was relatively difficult: the small network on a hard CIFAR-100 subset improved and the same held on STL-10, while the large network on that subset converged to the same performance as regular training, and across the three CIFAR-100 subsets the improvement in final accuracy was larger for the harder ones,

![[Curriculum learning by transfer learning speeds up early training and helps generalization on harder tasks]]

The empirical curriculum is an observation on two image data sets and two convolutional architectures, and neither run is run to zero training error under both orders.

## What a solution would have to show

A solution would be one of two statements, and the results above leave out exactly what each needs. A negative statement would say that at equal exposure and equal compute, once both orders reach zero training error, the final test error of the two runs differs by no more than a quantity the setting fixes, and it would have to hold in a setting where both orders actually interpolate. The [[kotte2026order]] results leave this out because their censored arms do not fit the training set within the budget (Section 5.6). The convex batch result reaches the endpoint — the last slice fixes the minimum — but only for exact minimization of a convex loss, and it says nothing about a finite run of a non-convex model that interpolates. A positive statement would name the conditions under which the final test error does differ after interpolation. What the sources give is the mechanism on the delayed-generalization side — the support of the recent stream, measured by its difficulty bias, ranks transition times, and replay from the whole training set undoes the effect ([[kotte2026order]], Sections 5.5 and 5.7) — but no source the page lists measures an interpolating regime at all: the word does not appear in [[kotte2026order]] as a property of a run, and the source's own test of the simple form of its support account fails on some tasks (Section 6, Limitation 8).

Which property of the two runs would carry the difference is not settled by any source, and the page names no candidate of its own. What the sources do say is where the measurement is missing from: the convex batch result reaches the endpoint and reports that the network converges to a minimum uniquely determined by the final slice of data, with no memory of the progress made at intermediate steps ([[saglietti2022analytical]], Section 4), and says nothing about a finite run of a non-convex model that interpolates; the online result reports a speed-up with minimal impact on asymptotic performance (Section 3); and the empirical results measure the transition time and their censored arms do not fit the training set within the budget ([[kotte2026order]], Section 5.6). An experiment would have to run both orders to zero training error on the same task and model, hold the budget equal, and compare the final test error across seeds; a proof would have to say, in a solvable model that interpolates, which property of the solution the order changes.

## Approaches tried

[[kotte2026order]] separated order, exposure and recent support on six algorithmic tasks with small transformers, at matched exposure on a stated grid, and found that order at the resolution of the whole run blocks the transition on four of six tasks while order within epochs costs little; it went as far as a dose response in the length of the sorted stretches, a replay experiment that restores the transition, and a stream statistic that ranks transition times, and stopped at the transition time: most of its censored runs do not reach zero training error, so it does not measure the final test error of two interpolating runs. [[saglietti2022analytical]] solved a sparse teacher-student model in the high-dimensional limit and found the curriculum a speed-up online with little change in final accuracy, and no effect at all in batch convex learning without a coupling between phases; it went as far as the whole trajectory of a solvable model in that limit and found the advantage dynamical: the online result optimizes each protocol's parameters separately and reports little change in final accuracy, and the batch result is about exact minimization of a convex loss, not about a finite non-convex run that interpolates. [[weinshall2020theory]] proved the one-step monotonicity of the expected convergence rate in the ideal difficulty score for linear regression and hinge-loss classification; it went as far as a theorem about the direction of one step and stopped before the final minimum, as the paper itself notes. [[weinshall2018curriculum]] ranked examples by the margin of a transfer classifier and trained convolutional networks on CIFAR-100 subsets and STL-10; it went as far as a lower generalization error confined to the harder tasks and stopped at two image data sets, two architectures and a curriculum whose ranking is a proxy for the ideal score. None of the four runs two orders to zero training error and compares the final test error there; that measurement is the question.