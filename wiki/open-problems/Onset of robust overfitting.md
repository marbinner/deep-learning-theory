---
type: open-problem
summary: "Which changes in the margins of individual training examples predict when robust test error will start rising?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> During adversarial training, which measurable changes in the margins of individual training examples predict the point at which the robust test error on unseen data begins to rise?

## The question

In [[adversarial training]], the robust test error usually falls for a time and then rises while the robust training loss keeps falling. This is [[Robust overfitting (definition)|robust overfitting]], and the rise is tied to the learning-rate schedule in the experiments that named it: on CIFAR-10 and CIFAR-100 it begins shortly after the first discrete decay of the learning rate, and on SVHN it begins before the decay ([[rice2020overfitting]], Section 3.1 and Appendix A).

The question is whether the moment of the turn can be read from the training examples themselves. A classifier assigns each example a margin, and the word is used for two different quantities. The logit margin is the gap between the output for the correct class and the largest other output; the decision-boundary margin is the distance from the input to the decision boundary in the input space ([[xu2023exploring]], Section 3). The question asks for a measurable change in such a per-example margin, or in a statistic of these changes over the training set, that precedes and predicts the checkpoint at which the robust test error starts to rise — not merely a condition that is present after the rise has begun.

No paper states this question as a precise conjecture; the closest measurements are those of [[xu2023exploring]] for per-example margins and of [[yu2022understanding]] for per-example losses. To make it precise one needs a fixed choice of margin, a stated training setup (dataset, architecture, adversary, optimizer and learning-rate schedule), and a rule from the sequence of training margins to the onset time. What is missing is a test of whether the sequence of per-example margins, or a statistic of it, predicts the onset time before the rise is visible on test data.

## What is known

The phenomenon and its timing are established by experiment. The definition fixes robust overfitting by the shape of the learning curves, and the source reports the same shape on four image datasets and against two perturbation models ([[rice2020overfitting]], Section 3.1 and Table 1).

![[Robust overfitting (definition)]]

![[Robust overfitting occurs across datasets and threat models]]

The timing changes with the learning-rate schedule, but the rise still occurs under smoother schedules ([[rice2020overfitting]], Section 3.1 and Figure 2).

![[Smoother learning-rate schedules still show robust overfitting]]

One line of work measures the movement of the decision boundary for individual training examples, and defines the input-space margin and its rate of change, the speed of the boundary relative to one example ([[xu2023exploring]], Sections 3 and 4.1).

![[Decision-boundary margin]]

![[Speed of the decision boundary]]

At two fixed pretrained checkpoints, adversarial training moves the boundary closer to a substantial fraction of the vulnerable training examples, whose margins are smaller than the perturbation radius, even though the update is computed on those examples ([[xu2023exploring]], Section 4.2).

![[Some vulnerable training examples lose margin under adversarial training]]

A second line of work locates the cause in a subset of the training examples selected by their loss. In data-ablation experiments on CIFAR-10, removing small-loss adversarial examples eliminates robust overfitting while removing large-loss examples does not, and the effect is traced mainly to examples that enter the small-loss range after the first learning-rate decay ([[yu2022understanding]], Section 3.2).

![[Removing small-loss adversarial data eliminates robust overfitting]]

A third line of work locates the trigger in the learning-rate schedule rather than in any per-example quantity. In a controlled experiment on CIFAR-10, robust overfitting appears immediately after any learning-rate decay and does not appear until the end of training without decay ([[wang2023balance]], Section 1).

![[Learning-rate decay triggers robust overfitting immediately]]

A fourth line of work treats the label of each adversarial example as noisy, because the perturbation distorts the true label distribution while the clean label is inherited. The source lower-bounds this label noise in terms of the perturbation radius and the data quality, and reports that robust overfitting is the early part of an epoch-wise double descent in adversarial training ([[dong2022label]], Sections 1, 4.1 and 4.2).

None of these results tests whether a per-example margin statistic predicts the epoch at which robust test error turns. The margin and speed measurements of [[xu2023exploring]] in Section 4.2 are at two fixed pretrained checkpoints and one update, and Appendix D.4 of the same paper computes the proportion of negative speed among vulnerable training points at each iteration throughout a training run without testing whether that proportion predicts the onset epoch; the loss-based ablation of [[yu2022understanding]] uses a loss range rather than a geometric margin, and the schedule experiment of [[wang2023balance]] does not record margins ([[xu2023exploring]], Section 4.2 and Appendix D.4; [[yu2022understanding]], Section 3.2; [[wang2023balance]], Section 1).

## What a solution would have to show

A complete answer would give a per-example margin of the kind defined for the decision boundary by [[xu2023exploring]] and a rule computed from the margins of the training examples that predicts the onset of robust overfitting in a stated setting. Concretely, it would show one of two things.

A positive answer is a statistic of the per-example margins — for instance the fraction of training examples with shrinking decision-boundary margin, or the fraction whose margin lies below the perturbation radius — whose change at the onset time coincides with the turn of the robust test error and predicts it before the turn is visible on test data. As criteria for a solution rather than claims from the sources, the writer takes the rule to have to be computable from training data alone, since early stopping already uses a validation set to pick the best robust checkpoint ([[rice2020overfitting]], Section 3.2), and to be distinguished from the learning-rate schedule, since the schedule alone already predicts onset in the controlled experiment above ([[wang2023balance]], Section 1). The writer also takes it to have to be tested across datasets, architectures and perturbation radii, and against the loss-based account, which identifies small-loss adversarial examples as the cause ([[yu2022understanding]], Section 3.2). Since robust overfitting is an empirical regularity rather than a theorem, a proof in a model would have to show why the same margin change accompanies the turn there.

A negative answer is a setting in which two training runs have the same changes in the margins of their individual training examples but different onset times of robust overfitting, or in which no per-example margin statistic predicts the turn beyond the schedule of [[wang2023balance]] or the small-loss account of [[yu2022understanding]]. Either would bound what margin changes can explain.

No cited paper tests whether a per-example margin statistic predicts the epoch at which robust test error begins to rise. The decision-boundary margin has been measured in Section 4.2 of [[xu2023exploring]] at two fixed pretrained checkpoints and one update, and Appendix D.4 of the same paper measures the proportion of negative speed among vulnerable points throughout the training run while leaving the connection between that decreasing proportion and robust overfitting for future research ([[xu2023exploring]], Section 4.2 and Appendix D.4). The small-loss account classifies examples by loss rather than margin ([[yu2022understanding]], Section 3.2); the schedule account does not measure margins ([[wang2023balance]], Section 1); and the label-noise account gives a lower bound on label noise and relates it to data quality and perturbation radius, not a per-example margin at the onset epoch ([[dong2022label]], Section 4). Because [[dong2022label]] views robust overfitting as the early part of an epoch-wise double descent, in which the robust test error rises and later falls again over longer training, an onset measurement must specify the first rise ([[dong2022label]], Section 1 and Figure 2).

## Approaches tried

**Measure the motion of the decision boundary per example** ([[xu2023exploring]]). The paper defines the margin as the distance to the decision boundary and its speed as the time derivative of the margin, derives a closed-form expression for the speed, and measures margins and speeds on a training batch for a ResNet-18 with group normalization on CIFAR-10 against a ten-step projected gradient descent adversary of radius $8/255$ ([[xu2023exploring]], Section 4.2). On both a naturally pretrained and a partially adversarially trained model, $28.8\%$ and $29.4\%$ of the examples with margin below $8/255$ have negative speed ([[xu2023exploring]], Section 4.2 and Figure 3). The paper then uses this picture to design Dynamics-Aware Robust Training, which increases small soft margins directly, and reports lower proportions of negative speed among small-margin points ([[xu2023exploring]], Section 6.2). The main experiment measures one update from two pretrained models, while Appendix D.4 also measures the proportion of negative speed among vulnerable points throughout training; the paper leaves the connection between the decreasing proportion and the onset of robust overfitting for future research ([[xu2023exploring]], Section 4.2 and Appendix D.4).

**Remove or reweight examples by their loss** ([[yu2022understanding]]). The paper compares the loss distributions of adversarial training with weak and strong adversaries, removes examples from chosen loss ranges in data-ablation experiments, and finds that removing small-loss adversarial examples eliminates robust overfitting whereas removing large-loss examples does not; it also reports that the effect is mainly due to examples that enter the small-loss range after the first learning-rate decay ([[yu2022understanding]], Sections 3.1 and 3.2). It proposes minimum-loss-constrained adversarial training, which raises the loss of small-loss examples, and reports that it eliminates robust overfitting on CIFAR-10 and SVHN ([[yu2022understanding]], Sections 3.3, 4 and 5). The example selection is by loss under the current model, not by geometric margin, and the result is an empirical ablation, not a predictive rule for the onset epoch.

**Break and restore the minimax balance with the learning-rate schedule** ([[wang2023balance]]). The paper reports that without a learning-rate decay robust overfitting does not occur until the end of training, while any decay triggers it immediately, and that a stronger decay factor increases the degree of robust overfitting ([[wang2023balance]], Sections 1 and 3.3). It explains the onset by saying that the smaller learning rate strengthens the trainer's fitting ability and lets it memorize non-robust features of the adversarial examples, creating shortcuts for the test-time attacker ([[wang2023balance]], Sections 3.1 and 3.2). Its remedy rebalances the trainer and the attacker by regularizing the trainer or strengthening the attacker ([[wang2023balance]], Section 4). The approach predicts the onset from the schedule rather than from any per-example margin.

**Treat the labels of adversarial examples as noisy** ([[dong2022label]]). The paper argues that inheriting the clean label for a perturbed input introduces label noise, lower-bounds that noise in terms of the perturbation radius, the model's Hessian and the data quality, and reports that robust overfitting is the early part of an epoch-wise double descent and depends on the perturbation radius and data quality ([[dong2022label]], Sections 4 and 1). It proposes calibrating the labels with temperature scaling and interpolation to reduce the noise and mitigate robust overfitting ([[dong2022label]], Section 5). The per-example quantity is the discrepancy between the inherited label and the distorted label distribution, not the margin of the example, and the framework does not give a rule for the onset epoch.
