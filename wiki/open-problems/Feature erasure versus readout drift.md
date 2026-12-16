---
type: open-problem
summary: "After learning a second task, when can retraining only the output layer recover performance on the first with very few examples?"
home: "[[Open problems]]"
prerequisites: ["[[Catastrophic forgetting]]", "[[Linear probing (definition)]]"]
status: open
review: draft
---

> [!open]
> After learning a second task, when can retraining only the output layer recover performance on the first with very few examples?

> [!notation]
> - $\gamma_{\mathrm{sim}}$ — the task-similarity order parameter of the theory, in $[-1,1]$.

## The question

Continual learning usually measures forgetting through the accuracy of the model's trained head after a sequence of tasks. That measurement does not say where the loss of performance came from: the representation may have changed so that the old-task information is gone, or the representation may still contain the information in a form the old head no longer reads out. The question asks when the second case holds up under the strictest recovery test: freeze the representation after learning a second task, retrain only the output layer, and recover performance on the first task from very few examples. It is the distinction between feature erasure and readout drift named in the title of this page.

No cited paper states this question as a precise conjecture, so this page states no conjecture of its own. A precise answer would have to fix four choices that the question leaves open.

First, the output layer. For a classifier the output layer is a linear map from the representation to class scores; for a language model it is the language-model head, an output embedding over the vocabulary. Retraining it may be a linear probe fitted on frozen features, a nearest-class-mean classifier built from a few examples, or gradient fine-tuning of the head. These procedures use different amounts of data and optimize different objectives, as the results below make clear.

Second, very few examples. The sources measure this as roughly one example per class for post-hoc head re-alignment in a language model ([[kim2026revisiting]], Appendix F.2) and as five examples per class for a nearest-mean-of-exemplars classifier in an image sequence ([[davari2022probing]], Section 4.3), while the task-adaptive head intervention uses each task's training split and measures recoverability with an oracle ([[kim2026revisiting]], Section 6, Appendix F.1). A condition would have to say how many labelled examples per class, and whether they come from the task's full training distribution or a rehearsal buffer.

Third, the meaning of learning a second task. The sources study task-incremental image classification ([[davari2022probing]], Section 4), class-incremental language-model streams ([[kim2026revisiting]], Section 2.1), and synthetic regression tasks with alternating features ([[zhang2022feature]], Section 4.2). The kind of task change and whether the old and new tasks share classes or feature subspaces determine how much interference the second task can cause.

Fourth, the measure of recovery. The sources measure accuracy of the trained head, linear-probe accuracy on frozen features, nearest-mean-of-exemplars accuracy, and representation-level diagnostic scores. An answer would have to state the metric and the reference: the old task's accuracy before the second task, its accuracy under joint training on both tasks, or an oracle probe accuracy.

The phenomenon behind the question is [[Catastrophic forgetting]], and the main tool for testing it is a new readout on a frozen representation, a [[Probing classifier|probing classifier]] in the wide sense or [[Linear probing (definition)|linear probing]] when the readout is linear.

## What is known

Three interfaces disagree about where forgetting is. In class-incremental experiments across encoder and decoder language backbones, the trained head suggests severe forgetting, a linear probe trained on the frozen backbone suggests near-complete recoverability, and a classifier-free backbone diagnostic lies between them and indicates partial representation drift:

![[Three evaluation interfaces disagree about forgetting in language models]]

The result shows that the answer depends on the evaluation interface: a head-only retraining test can recover task information that the sequentially trained head has lost, while the backbone diagnostic shows that the representation is not unchanged. The source also reports that the probe-level backward transfer remains close to zero while the trained-head backward transfer is strongly negative for sequential fine-tuning, and that the negative relation between backbone-level stability and plasticity holds across clustering and clustering-free diagnostics ([[kim2026revisiting]], Sections 5.1–5.3). This is evidence for readout drift as a large part of apparent forgetting, not for the absence of feature change.

Head-only re-alignment recovers most of the gap to joint training in the task-adaptive oracle setting, and part of the forgetting in a deployable post-hoc setting with about one example per class. With the backbone frozen, re-optimizing only the language-model head recovers 96–99% of the gap to joint training for replay- and distillation-based methods and about three quarters for plain sequential fine-tuning, with the residual of the latter concentrated on FewRel:

![[Re-aligning the output head recovers most of the forgetting gap of continual language models]]

The task-adaptive variant adapts the head on the training split of each evaluated task, so it measures recoverable information in the backbone rather than standard class-incremental performance ([[kim2026revisiting]], Section 6, Limitations). The post-hoc variant instead re-aligns the head once per checkpoint with a small rehearsal buffer of roughly one example per class, restores the head after evaluation, and never sees future tasks:

![[Post-hoc head re-alignment with one example per class recovers part of forgetting on Llama 3.2 1B]]

The post-hoc result is still partial recovery: average accuracy rises from 35.92 to 59.72 over four dataset–method pairs on Llama-3.2-1B, and backward transfer remains $-17.10$; the head is restored after evaluation and the method uses a replay buffer under the same rehearsal assumption as Experience Replay ([[kim2026revisiting]], Appendix F.2, Table 19). The source does not report a sweep over the number of examples per class or a condition that predicts when this post-hoc recovery will be large.

In vision, linear probes show that the trained head overstates representation forgetting. On a two-task SplitCIFAR10 sequence, observed accuracy falls from 85% to 63.64% for a ResNet after task 2, while the optimal linear probe on the last block falls by 5.72 points and early blocks are nearly unchanged or improve:

![[Linear probes show less representation forgetting than observed accuracy after a two-task sequence]]

The paper reports similar gaps between observed and linear-probe accuracy on ImageNet transfer, SplitCIFAR100 and SplitMiniImageNet, and reports linear-probe accuracy on a 200-task ImageNet32 sequence. It finds in the offline setting that larger models, especially wider ones, reduce representation forgetting more clearly under the probe lens than under observed accuracy; in the online setting deeper models have degraded linear-probe accuracy ([[davari2022probing]], Sections 4.1–4.2). These experiments are task-incremental and measure an optimal linear probe trained on task-1 training data ([[davari2022probing]], Sections 3.1 and 4).

A small number of examples per class can suffice to recover old-task accuracy when the representation is maintained. On a ten-task SplitCIFAR100 sequence, sequential supervised contrastive fine-tuning followed by a nearest-mean-of-exemplars classifier built from five samples per class reaches 48.0% task-1 accuracy and 53.9% average accuracy, against 20.8% and 35.5% for cross-entropy fine-tuning:

![[A supervised contrastive representation with five exemplars per class recovers task 1 after ten tasks]]

This result is about constructing class means from a few examples on a fixed representation, not about gradient retraining of an output layer, and the exemplars are used at evaluation rather than as rehearsal during training ([[davari2022probing]], Sections 3.4 and 4.3). It bears on the question because it demonstrates few-example recovery on top of a representation with low representation forgetting; it does not give a condition for when that happens.

Feature erasure does occur in settings where a feature is temporarily absent from the task sequence. In synthetic regression tasks whose shared linear feature alternates between two values, a four-layer network's first-layer feature similarity rises while the feature is present and falls while it is absent, plateauing around 0.8:

![[Features absent from a task are corrupted in continual learning of synthetic regression tasks]]

The synthetic result isolates feature-level drift rather than output-layer forgetting: the source measures similarity of learned first-layer weights to the ground-truth feature subspace and does not retrain an old output layer from few examples ([[zhang2022feature]], Section 4.2, Figure 4). It shows that a representation can change in ways that corrupt a previously learned feature ([[zhang2022feature]], Section 4.2, Figure 4).

A theoretical account separates readout-only and representation-changing continual learning. The statistical-mechanics theory of [[shan2024order]] studies wide networks with a shared readout and weight updates, which show task-conflict-dependent forgetting, and networks with task-dedicated readouts, which in the strong-penalty limit $\lambda\to\infty$ have a fixed-representation regime at network load below one in which the hidden weights stay fixed, old-task forgetting is zero, and a new readout learns the new task (with generalization error diverging as the load approaches one from below); above that load, hidden weights change, and at low task similarity the theory predicts catastrophic anterograde interference in an overfitting regime, which is followed by a generalization regime when $\gamma_{\mathrm{sim}}>0$ but persists for all loads above one when $\gamma_{\mathrm{sim}}<0$ (Sections 3–4, Figures 5–6). This theory studies an L2 penalty on weight changes in wide networks with shared or task-dedicated readouts ([[shan2024order]], Sections 2–4).

## What a solution would have to show

A solution would state a condition on the setup — the representation, the two tasks, the optimizer or training method, and the number of examples available for retraining — that predicts how much old-task performance is recovered by retraining only the output layer from very few examples, and how that recovery compares with joint training or with a probe given unlimited old-task data.

The task-adaptive result of [[kim2026revisiting]] shows that much of the gap to joint training is recoverable for some methods and task streams, and the post-hoc result shows that about one example per class recovers part of it on one model; neither varies the number of examples systematically or gives a predictive criterion. The linear-probe results of [[davari2022probing]] measure recovery by an optimally trained linear probe with access to task-1 training data (Sections 3.1 and 4). The nearest-mean-of-exemplars result uses five examples per class on a representation trained with a supervised contrastive loss, and measures class-mean classification rather than output-layer gradient training. The synthetic result of [[zhang2022feature]] shows feature drift without a head-retraining test, and the theory of [[shan2024order]] identifies a zero-forgetting fixed-representation regime under strong weight regularization ([[shan2024order]], Sections 2–4).

A proof or experiment that settles the question would have to do three things.

First, it would separate representation-level recoverability from sample efficiency at the readout. A probe with unbounded old-task data measures whether old-task information is linearly or nonlinearly decodable, while a head retrained on a few examples measures how much of that information can be found from a small sample.

Second, it would separate readout drift from feature erasure rather than treating them as one number. The three-interface results of [[kim2026revisiting]] show that the measured forgetting depends on which interface is used ([[kim2026revisiting]], Section 5.1), and the synthetic result of [[zhang2022feature]] shows that features can drift when absent ([[zhang2022feature]], Section 4.2). Which measurable properties of the representation after task 2 distinguish readout drift from feature erasure, and can a few examples select among nonlinear or task-specific readouts?

Third, it would cover the settings that the question leaves open. The cited experiments differ in task incremental versus class incremental, language-model heads versus image classifiers, replay buffers versus task-specific training data, and one model versus several backbones. A solution would need to hold across at least some of these differences, or state the dependence explicitly — for example, on task relation, representation width or depth, regularization during task 2, or the size of the old-task gap left by the incremental learner.

## Approaches tried

**Three interfaces and head-only intervention in language models.** [[kim2026revisiting]] instantiate backward and forward transfer through a trained head, a newly trained linear probe on frozen features, and a classifier-free backbone diagnostic, and find that the three interfaces can support different conclusions about forgetting (Sections 2–5). Their task-adaptive Just LM-Head Tuning freezes the incrementally trained backbone and re-optimizes only the LM head, recovering 96–99% of the gap to joint training for replay and distillation methods and 74.6% for Base (Section 6, Finding 4, Table 3); their post-hoc variant uses a replay buffer of roughly one example per class, raises average accuracy by 23.8 points and backward transfer by 52.6 points on Llama-3.2-1B, and leaves a residual gap (Appendix F.2, Table 19). Their task-adaptive variant is oracle-style, their post-hoc variant is tested on one model and four dataset–method pairs, and the paper does not report a sweep over examples per class or show why the residual concentrates on FewRel for Base ([[kim2026revisiting]], Section 6, Appendix F.2).

**Linear probes and fast remembering in vision.** [[davari2022probing]] measure representation forgetting as the difference between optimal linear-probe accuracy on task 1 before and after each task, across several image sequences, and find that observed accuracy exaggerates forgetting and that forgetting concentrates in top layers (Sections 3.1, 4.1 and 4.4, Table 7). They also show that sequential fine-tuning with the supervised contrastive loss, followed by a nearest-mean-of-exemplars classifier built from five examples per class, recovers much of task-1 accuracy after ten tasks (Section 4.3, Table 6). The method is evaluated in the task-incremental setting, using a linear probe trained on task-1 data and a nearest-mean-of-exemplars classifier built from class means; the authors leave class-incremental continual learning and more distant task sequences for future work ([[davari2022probing]], Limitations and Future Work).

**Feature forgetting in synthetic regression tasks.** [[zhang2022feature]] design a synthetic task set with interpretable shared linear features that alternate across tasks, train a four-layer ReLU network, and show that learned features move toward the ground-truth feature when it is present and away when it is absent, with similarity plateauing near 0.8 (Sections 4.1–4.2, Figure 4). They propose gating adapters that reduce feature forgetting on synthetic tasks and image benchmarks (Section 5). The analysis is in a controlled synthetic regression setting and measures the similarity of learned first-layer weights to the ground-truth feature subspace; it does not test retraining an old output layer or vary an example budget for recovery, and the authors leave pretraining and other modalities to future work ([[zhang2022feature]], Section 4.2, Limitations).

**Statistical-mechanics theory of continual learning.** [[shan2024order]] analyze wide deep networks trained sequentially with an L2 penalty on weight changes, for a shared readout and for task-dedicated readouts, deriving order parameters and phase boundaries for forgetting and anterograde interference (Sections 2–4, Figures 3–6). The theory identifies a fixed-representation regime below network load one where hidden weights do not change and forgetting is zero with task-specific readouts, and an overfitting regime above one where forgetting can remain zero while generalization on the new task fails; when the task-similarity order parameter $\gamma_{\mathrm{sim}}$ is negative, the overfitting regime persists for all loads above one (Section 4.2, Figure 5). The theory characterizes when representation drift is absent or confined to directions that do not change old outputs, under an L2 weight-change penalty and shared or task-dedicated readouts ([[shan2024order]], Sections 2–4).
