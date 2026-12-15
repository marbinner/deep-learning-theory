---
type: open-problem
summary: "Which weights can be removed while preserving a transformer's accuracy on lengths far beyond those used to choose the pruning mask?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For a next-token prediction task trained on sequences of at most $T$ tokens, how much of a trained transformer's weights can be removed — by a mask chosen without looking at any input longer than $T$ — while the model still predicts as accurately at test lengths far beyond $T$ as it does at the training length?

## The question

A transformer that has learned a task's algorithm is expected to keep working when the inputs grow: that is what [[Length generalization (definition)|length generalization]] means, and the wiki's evidence ties it to properties of the task, such as the sparsity of the dependency structure of [[Task sparsity (definition)|task sparsity]]. Separately, the lottery-ticket line of work says that much of a trained network's weights can be removed and the subnetwork still trains to the dense network's accuracy, and the compression-bounds line says that a short description of a trained model controls its test error. The two bodies of evidence have never been joined in one experiment, on the evidence of the papers this page cites: none of them measures the accuracy of a pruned transformer on inputs longer than those used to choose the pruning mask, and none that measures length generalization prunes the weights of the trained model.

The question asks for that join, stated precisely enough that an answer could be recognized. Fix a task and a training length $T$; the mask may be chosen from the trained network and from inputs of at most $T$ tokens — the setting in which every pruning procedure of the lottery-ticket literature runs. The question is how large a fraction of the weights can be removed by such a mask while the pruned model, retrained within that mask, still satisfies [[Length generalization (definition)|length generalization]]: its accuracy on inputs of length far beyond $T$ stays close to its accuracy at the training length. This page's framing is that a positive answer would say that the algorithm the network has learned survives compression of its weights, and a negative answer would say that the weights carrying the long-range part of the algorithm are not identifiable from short inputs.

No paper states this question as a conjecture, and the wiki holds no conjecture that states it. What is missing for a precise statement is a single setting that carries both halves: a length-generalization task with a measure of accuracy at lengths beyond training, and a pruning procedure that chooses its mask without seeing long inputs. The results below each hold in one half: the pruning results measure accuracy on the task's own inputs at the training length, and the length-generalization results vary no weights. This page's framing is that a task family and a mask-selection rule named together would make the question precise, so that the largest removable fraction becomes a function of the two.

## What is known

Three results bear on the question, from the two sides it names: the grokking results on the side of the mask, and the task-sparsity result on the side of the task. The first is the only experiment among the results below that trains a pruned subnetwork of a network that generalizes, and it is about the timing of generalization on the task's own inputs, not about longer inputs:

![[A pruning mask taken after generalization begins removes most of the grokking delay]]

The second result tests one explanation of the first — that the mask works because it is sparse — and rejects it:

![[Sparsity alone does not remove the grokking delay]]

The third is the length-generalization side: what makes a transformer generalize to longer lengths is a property of the task's dependency structure, and no weight pruning enters it:

![[Length generalization holds while the task's sparsity stays at the training sparsity]]

Read together, on this page's reading, these results leave the join between the halves unmeasured. The pruning results say that a mask taken after a generalizing solution is found preserves the solution's function, but they evaluate it only on the task's own inputs; whether that mask also preserves accuracy at longer lengths is not reported. The sparsity result says that the mask's sparsity alone is not what reduces the delay. The length-generalization result says the property that survives to long lengths is a property of the task, and no result says that magnitude pruning of a trained transformer preserves it; whether a pruned model that length-generalizes must still compute the task's sparse dependency is this page's inference, not a result any paper states.

The wiki holds two further results that bound what a mask can do at all, on the side of mask choice. Score-based selection at initialization falls below random selection at high compression, so a mask chosen without training data is not known to beat a random one:

![[Score-based pruning is worse than random pruning at high compression]]

And a lottery ticket found by [[Iterative magnitude pruning]] retrains into the basin of its pruning solution rather than reaching the dense solution independently, so what a ticket preserves is the pruned model's own region of parameter space:

![[Lottery tickets retrain to the region of the pruning solution]]

## What a solution would have to show

A solution would have to reach one of two statements, in a setting both halves of the question name.

The positive statement: for a task family with the task sparsity of [[Task sparsity (definition)]] fixed as the length grows, and a mask-selection rule that sees only inputs of at most $T$ tokens, there is a fraction of the weights — independent of the test length — that can be removed while the retrained pruned model satisfies [[Length generalization (definition)|length generalization]] to lengths far beyond $T$. The result above on task sparsity suggests where to look: the guarantee of Theorem 4.3 of [[golowich2025role]] holds for an idealized attention class whose heads select the planted tokens, so a mask that keeps the heads computing the sparse dependency is a candidate; but that theorem is for a population-risk minimizer over an idealized class, and nothing proves it for a transformer trained by gradient descent and then pruned.

The negative statement: there is a task family and a training length for which every mask chosen from short inputs removes, at some fraction of the weights, the accuracy at lengths beyond the training length — the long-range part of the algorithm being carried by weights that short inputs cannot identify. The sparsity result is evidence that the relevant property is not the count of kept weights but their arrangement, which is what such a statement would have to exploit.

What the results above leave out of either statement: the mask-selection rule is unnamed in all of them; the grokking results choose the mask after generalization has begun, which no length-generalization experiment has yet done; and no result measures the accuracy of a pruned model beyond its training length, so the join is open in both directions.

## Approaches tried

The lottery-ticket approach trains the dense network, prunes a mask by [[Iterative magnitude pruning|magnitude]], and retrains the subnetwork from the initialization. It reached winning tickets on fully-connected and convolutional feed-forward networks for MNIST and CIFAR-10, at 10-20% or less of the original size ([[frankle2019lottery]]), and the ticket was later shown to retrain into the basin of its pruning solution ([[evci2022gradient]]). Where it stopped for this question: every measurement is at the task's own input distribution; no paper in this line evaluates the ticket on inputs longer than those it was trained or pruned on, and the sanity-check literature finds that under a rigorous definition the tickets do not beat random reinitialization on standard vision networks ([[ma2021sanity]]).

The score-based approach chooses a mask at initialization from a score computed on the weights or a mini-batch, without training the dense network first. It stopped at high compression: below the compression level `r < 0.3` (the source's symbol `r` is the fraction of data kept after pruning) on CIFAR-10/100 with ResNet-18/34, the score-based methods GraNd, DeepFool and Uncertainty perform consistently worse than random pruning, though DeepFool competes with random when selection is done at training epoch 1 ([[ayed2023data]]), and no score-based algorithm is consistent for a rich model class (the same paper, Section 3). For this question it has not been run on a length-generalization task at all.

The grokking approach of [[minegishi2023bridging]] takes the mask from the trained network at the onset of generalization and retrains the subnetwork, removing most of the grokking delay on modular addition and other small tasks. It is the closest published experiment to the question — a mask taken from a network that has found a generalizing solution — but it measures the timing of generalization on the task's own pairs, and the source does not report accuracy on any input beyond the task's pairs; whether that mask preserves accuracy at longer lengths is unmeasured.

The task-sparsity approach of [[golowich2025role]] varies no weights: it proves that an idealized attention class length-generalizes when the task's dependency sparsity stays fixed, and shows on sparse parity that a trained transformer's length generalization to 500 tokens deteriorates rapidly once the test sparsity passes the training sparsity. It prunes nothing, and its guarantee is for a population-risk minimizer over an idealized class, not for a trained and pruned transformer. The companion compression bound of [[zetzsche2026length]] compresses training words into power words, not the weights of a trained network, and so bounds the sample size for length generalization.

No paper this page cites runs any of these approaches on a pruned transformer evaluated beyond its training length. On the evidence of the papers cited here, the join the question asks for is untried.