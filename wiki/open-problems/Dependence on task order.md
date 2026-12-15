---
type: open-problem
summary: "Can pairwise measurements of transfer predict the best order for learning three or more tasks, or do higher-order interactions dominate?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For a fixed learner and three or more tasks learned once in sequence, can a scalar measurement of transfer for each pair of tasks determine the order that minimizes final error or maximizes final average accuracy, or do interactions among three or more tasks change which order is best?

## The question

None of [[li2025optimal]], [[nguyen2025sequence]], [[min2024data]] or [[garcia2026multitask]] states this question as a theorem or as an open conjecture. What is missing is a precise condition on a matrix of pairwise transfer measurements under which it determines the best permutation of three or more tasks, together with either a proof that interactions beyond pairs cannot change the best permutation or a task set on which they do.

The scenario is continual learning: a learner trains on a fixed set of tasks, one after another, and is evaluated on all of them at the end, as in [[Catastrophic forgetting|continual learning with forgetting]]. The order can change the final result: [[li2025optimal]] report that three binary image tasks are learned better in one order than another (Section 1, Figure 1), and that the analytical error of a linear latent-factor model depends on the task order (Theorem 3.1). A pairwise measurement is a scalar attached to each pair of tasks, such as the [[Zero-shot transfer task similarity]] or a base transferability score between a model trained on one task and another task's data; a method that uses only pairwise measurements computes or predicts task quality from these scores and the pairs they belong to. By a higher-order interaction of three or more tasks this page means a contribution to the final error that is not fixed by those pairwise measurements, such as a change in the effect of two tasks when a third is present. Whether higher-order interactions dominate the choice among orders is what the sources below do not decide.

## What is known

What is known is of two kinds. In the solvable linear model of [[li2025optimal]] the dependence of the final error on order is written explicitly, and its first-order perturbation is a weighted sum over pairs. In deep networks, [[li2025optimal]] uses pairwise scores to build task orders that beat the core-to-periphery and min-path orders and random orders, while [[nguyen2025sequence]] and [[min2024data]] use pairwise scores to build task orders that beat random-order baselines; none of these experiments compares the orders with the best of all orders or tests whether higher-order interactions change which order is best.

**The final error of a linear latent-factor model depends on the ordered correlation matrix.** [[li2025optimal]] train a linear network on tasks generated from a shared latent factor by correlated Gaussian mixing matrices, each task learned to convergence by gradient descent. They prove that the average final error is a function of the target correlation matrix and the input correlation matrix with its strictly upper-triangular part:

![[Task order changes the final error in a linear teacher-student model through the upper-triangular correlation matrix]]

The theorem of [[li2025optimal]] shows that order is not a symmetry of the linear model: permuting the tasks changes the strictly upper-triangular part and therefore the final error. It does not say that a scalar transfer measurement for each pair determines the optimal order: the formula uses the full input correlation matrix, and the source's ordering rules below are derived from a further first-order approximation.

**To first order in a perturbation, the order dependence is a sum over task pairs.** [[li2025optimal]] perturb a constant off-diagonal correlation matrix by a small matrix and obtain a contribution from each pair weighted by a coefficient that depends on the positions of the two tasks in the sequence:

![[To first order the order dependence of the final error is a weighted sum of pairwise task correlations]]

In [[li2025optimal]] the pairwise sum is exact only to first order in the perturbation, with a quadratic remainder whose size the source states only as $O(\delta_m^2)$. The source reads the position dependence of the coefficients as two ordering rules: a periphery-to-core rule, which puts less typical tasks earlier, and a max-path rule, which makes adjacent tasks dissimilar on the graph of task correlations (Sections 4.2–4.3). The perturbation theorem of [[li2025optimal]] does not state whether the quadratic remainder can change which of two orders has the smaller final error.

**Pairwise zero-shot transfer is enough to build orders that beat the core-to-periphery and min-path orders and random order on image classification.** [[li2025optimal]] estimate similarity between two tasks from the error of a network trained on one task when evaluated on the other, averaged over the two directions and normalized by the shuffled-label error:

![[Zero-shot transfer task similarity]]

Using this similarity to place tasks by the periphery-to-core and max-path rules, [[li2025optimal]] report on Fashion-MNIST, CIFAR-10 and CIFAR-100 that the periphery-to-core rule outperforms the core-to-periphery order and the max-path rule outperforms the min-path order, both against the average over random orders:

![[Zero-shot transfer task similarity orders image classification tasks by the periphery-to-core and max-path rules]]

The tests of [[li2025optimal]] are against the core-to-periphery and min-path orders and against random order, not against all $P!$ orders of the tasks; the source therefore shows that the pairwise rule points in a useful direction, not that it selects the optimal order.

**A greedy order from pairwise transferability scores beats random order on Split CIFAR-100.** [[nguyen2025sequence]] compute pairwise base transferability scores from simple models trained on subsets of tasks and choose at each step the remaining task with the smallest total score to the other remaining tasks:

![[A greedy order chosen from pairwise transferability scores outperforms random order on Split CIFAR-100]]

The comparison in [[nguyen2025sequence]] is with random ordering, and the source itself notes that its sequence-transferability measures require running the continual-learning algorithm to compute exactly, so HCTOS uses pairwise scores of simple models as a proxy (Section 3.3). It reports that total forward and reverse transferability, computed by a continual learner, correlate with average accuracy across random sequences and algorithms (Results 1 and 2, Section 5.1.4, Table 1), but it does not test whether pairwise scores determine the optimal order or whether three-way interactions alter the ranking.

**A traveling-salesman objective over pairwise representation similarities orders sentence-representation tasks.** [[min2024data]] assign each task a cell mean query representation from the pre-trained INSTRUCTOR model, define the interference risk of a pair as proportional to minus the cosine similarity of their mean representations, and minimize the sum of risks over adjacent tasks, including the last and the first, by simulated annealing:

![[Data-CUBE improves instruction-based sentence representations on MTEB]]

In [[min2024data]] the task-level objective is by construction additive over adjacent pairs, and the source does not test whether interactions among non-adjacent tasks or among triples change the best order. It also finds that ablating the task-level curriculum reduces the average STS score from 84.41 to 83.94, against 83.42 without either curriculum (Table 3), so the pairwise task order contributes to the gain. The direction of the heuristic differs from the max-path rule of [[li2025optimal]]: the max-path rule makes adjacent tasks dissimilar in their task correlations, while Data-CUBE maximizes similarity among adjacent task representations; the two results are not compared on a common setting.

**Pairwise transfer is not uniformly positive, and joint implementation can require more capacity than individual tasks.** [[garcia2026multitask]] evaluate pairwise transfer between all ordered pairs of individually trained recurrent networks on a battery of 100 cognitive tasks and report that pretraining helps relative to random initialization in about 70% of source-target pairs, while some targets learn better from scratch than from most pretrained sources; source quality is modestly predicted by task isolation in two of the learned task-similarity spaces (Section 4.4, Appendix A.2). They also report that combining individually linearly solvable tasks requires more nonlinear units as more tasks are trained jointly (Section 4.2, "Individual vs. joint solvability"). These are observations about pairwise transfer and joint training, not a sequential task-order experiment.

## What a solution would have to show

Given the results of [[li2025optimal]], [[nguyen2025sequence]], [[min2024data]] and [[garcia2026multitask]], a solution would have to make precise both what information the pairwise measurements contain and how the final error depends on order beyond it. Concretely, it would have to reach one of the following.

- **A sufficiency statement.** A condition on the learner and the task set, stated in terms of a matrix of pairwise transfer measurements, under which a rule that uses only those measurements selects a task order whose final error is optimal among the $P!$ orders, or at least within a stated bound of optimal. In the linear latent-factor model of [[li2025optimal]] this would require controlling the quadratic and higher terms beyond the first-order perturbation expansion, or proving that the exact upper-triangular expression is determined by the scalar pairwise measurements used in practice.
- **A separation example.** A family of three or more tasks, or two task sets, with the same pairwise transfer measurements in the appropriate sense, for which the best order differs, or a measured interaction among three tasks that changes the sign of the comparison between two orders. In the linear model of [[li2025optimal]] this could be computed from the exact final error of Theorem 3.1 over all permutations of three tasks; in a neural network it would compare the exhaustive best order of triples with the order chosen from pairwise scores.
- **An experiment that separates the two hypotheses.** A benchmark with three to five tasks whose pairwise transfer scores are measured before training, and an evaluation of all or many task orders, reporting both the best order and the order selected by a pairwise rule. The existing results of [[li2025optimal]], [[nguyen2025sequence]] and [[min2024data]] stop short of this: the analytical ordering rules are first-order and the exact linear calculation enumerates all six orders only for three tasks without testing a pairwise rule, the image experiments compare their orders with core-to-periphery or min-path orders and random orders while the continual-learning experiment compares its order with random orders, and the sentence-representation objective assumes additivity over adjacent pairs.

The results of [[li2025optimal]], [[nguyen2025sequence]], [[min2024data]] and [[garcia2026multitask]] leave the question open because none states when the pairwise transfer matrix determines the best permutation, and none reports an exhaustive comparison of orders for more than three tasks on empirical data or tests whether a pairwise rule selects the best of the six orders for three tasks. In its linear model [[li2025optimal]] does evaluate all 120 orders of its five-task chain and ring structures (Section 4.4, Figure 4). The linear analysis of [[li2025optimal]] shows the order dependence is present at first order through pairwise coefficients, while leaving the remainder unquantified; the empirical methods of [[li2025optimal]], [[nguyen2025sequence]] and [[min2024data]] show pairwise scores contain useful signal, while showing only that their orders beat weaker baselines.

## Approaches tried

**Linear perturbation analysis and pairwise rules.** [[li2025optimal]] derive the exact final error of a linear teacher-student model with latent factors (Theorem 3.1) and its first-order expansion in a task-similarity perturbation (Theorem 4.1), then read off a periphery-to-core rule and a max-path rule. The method reached an analytical account of why pairwise similarities at certain positions help, and validated the two rules on image classification with pairwise zero-shot transfer similarity. It stopped at a linear model, an analytical ordering rule obtained to first order with a quadratic remainder, and image experiments comparing the orders against the core-to-periphery and min-path orders and random orders rather than against the optimal order.

**Greedy task-order selection from pairwise transferability.** [[nguyen2025sequence]] define total forward and reverse transferability for a sequence, relate them to average accuracy, and propose HCTOS, which uses pairwise base transferability scores from simple models to pick tasks greedily. It reached higher average accuracy than random order on Split CIFAR-100 for one batch of 20 tasks and four batches of 5 tasks, with robustness to sample size and base metric. It stopped at random-order comparisons, a greedy rule over pairwise scores, and sequence measures that are only proxies when computed from simple models.

**Traveling-salesman ordering on pairwise representation similarity.** [[min2024data]] estimate pairwise interference risk from negative cosine similarity of mean task representations and minimize its sum over adjacent tasks by simulated annealing, combining the task order with an easy-to-difficult instance order. It reached improved sentence representations on MTEB and an ablation showing that the task-level order contributes. It stopped at a pairwise additive objective over adjacent tasks, a similarity heuristic from a fixed pre-trained model, and a suboptimal annealing solution not compared with the best order.

**Representation-based task similarity, pairwise transfer and leave-one-out adaptation.** [[garcia2026multitask]] train a hierarchical recurrent network jointly on 100 cognitive tasks and compare three task-similarity spaces with pairwise transfer and leave-one-out adaptation. It reached evidence that pairwise transfer can be negative and that joint solvability can require more nonlinear capacity as tasks are added. It did not train tasks in sequence or measure how task order changes final performance.
