---
type: concept
aliases: [Distillation, KD]
summary: Training a student on a teacher's softened outputs transfers more than the labels do in practice, and in linear models the student provably recovers the teacher's decision boundary.
home: "[[Feature learning]]"
prerequisites: ["[[Cross-entropy loss]]", "[[Gradient flow (definition)]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A small model trained to generalize in the way of a well-generalizing large ensemble typically does better on test data than one trained on the ensemble's training set [[hinton2014distilling]]; in linear models the student provably recovers the teacher's weight vector once the transfer set has at least $d$ inputs [[phuong2021towards]].

**Knowledge distillation** trains a student classifier on the outputs of a teacher classifier instead of, or in addition to, the labels of the training set. The teacher may be a single large network or an ensemble, and the student is the model trained on its outputs, often a smaller one. The reason to expect this to work is that the teacher's whole distribution over the classes carries more than the one-hot label does: it says which classes the teacher confuses and with how much confidence, and those ratios are a summary of how the teacher generalizes [[hinton2014distilling]].

The procedure is widely used, and its theory is recent and narrow. The exact statements are for binary classification with a linear teacher and a linear student, where the student's weight vector can be written in closed form and the transfer risk can be bounded [[phuong2021towards]]. For deep networks the statements on this page are measurements rather than theorems, and they say that a distilled student often improves on the labels while still falling well short of matching its teacher [[stanton2021does]]. This page keeps the two apart: what is proved about linear models, and what is observed in trained networks.

## Intuition

A hard label names the correct class and says nothing about the others. The teacher's distribution gives a number to every class, and for a teacher that almost always gives the correct answer with high confidence, much of the information about how it generalizes resides in the ratios between the small probabilities. Hinton, Vinyals and Dean illustrate it with an image of a 2 that a teacher may give a probability of $10^{-6}$ of being a 3 and $10^{-9}$ of being a 7, while another image of a 2 gives the two the other way round; the hard label of both images is the same, and the pair of probabilities says which 2 looks like a 3. The paper also says that logits much more negative than the average could be noisy, since the cost of training the teacher leaves them almost unconstrained, and that which effect dominates is an empirical question [[hinton2014distilling]]. A student trained on the distributions can learn that structure, and the paper argues that soft targets therefore carry more information per example and less variance in the gradient between examples than hard labels do.

The temperature of the softmax sets how much of that structure the student sees. A temperature of one leaves the teacher's distribution as the softmax gives it, and a higher temperature gives a softer distribution over the classes [[hinton2014distilling]]. The definition below makes the temperature part of the procedure.

## The smallest model that shows it

The smallest setting in which distillation can be solved is binary classification with a linear teacher and a linear student. Each is a linear classifier: the teacher has a fixed weight vector $w^\star$ and predicts the label one when $w^{\star\top} x \geq 0$, and the student has a weight vector $w$ that training chooses. The transfer set is a set of inputs drawn independently from the input distribution, each paired with the teacher's probability of the label one, which is the logistic function of its margin. There are no hard labels in the objective, and no label noise: the teacher is the target [[phuong2021towards]].

![[Knowledge distillation (definition)]]

![[Linear teacher]]

The student is trained by [[Gradient flow (definition)|gradient flow]] on the cross-entropy of these soft labels, from a weight vector of zero. Two facts make the outcome explicit. The loss is convex, so the flow decreases it monotonically, and on the sublevel set of the initial loss it is strongly convex along the span of the transfer inputs; with the gradient-gap inequality that the source states, the flow converges to the minimum. The second fact is that the gradient of the loss at any $w$ is a combination of the transfer inputs, so the flow never leaves the span of those inputs: from zero, the student can only reach points of that span. The minimum of the loss over the span is the projection of the teacher's weight vector onto it, and the projection is what the student converges to [[phuong2021towards]].

That gives the whole picture in one sentence. If the transfer set has at least $d$ inputs, its span is the whole input space almost surely, and the student's weight vector becomes the teacher's: the student has learned the teacher's decision boundary exactly, from a finite sample. If it has fewer, the student learns the best approximation to the teacher that its data can express, the orthogonal projection of $w^\star$ onto the span of the transfer inputs [[phuong2021towards]].

How good that approximation is as a classifier is a separate question, and it is measured by the transfer risk: the probability that the student predicts a different class from the teacher on a fresh input [[phuong2021towards]].

![[Transfer risk]]

## Formal statement

The closed form of the student's weight vector is the first theorem. It holds for every sample size and every input dimension, and its two cases meet at $n = d$ [[phuong2021towards]].

![[A distilled linear student recovers the teacher's weight vector]]

The transfer risk of that student is bounded by the geometry of the data relative to the teacher. Write $\bar\alpha(w^\star, x)$ for the angle between the teacher's weight vector and an input, and $P(\theta)$ for the probability that a fresh input makes an angle of at least $\theta$ with it. If the data is concentrated near the direction of $w^\star$, $P$ falls quickly and the student learns the teacher from few inputs; if the data lies near the decision boundary, $P$ falls slowly and more inputs are needed [[phuong2021towards]]. The next theorem turns this into a bound on the expected risk.

![[The transfer risk of a distilled linear student is bounded by the angle of the data to the teacher]]

The proof rests on a monotonicity that the paper isolates and names. Adding an input to the transfer set enlarges its span, so the projection of the teacher's weight vector can only move closer to it in angle. The student's direction therefore never turns away from the teacher's when more data is added [[phuong2021towards]].

![[Adding inputs never increases the angle between the distilled student and the teacher]]

Together the three statements give an account of linear distillation: the student's limit, the rate at which its risk falls, and the reason the rate cannot get worse with more data — the paper's Lemma 1, strong monotonicity: including additional data in the transfer set can never harm the transfer risk, only improve it [[phuong2021towards]]. The paper also states the first for a deep linear student, under three conditions it calls technical: weight matrices that are balanced, an initialization small enough that its norm is bounded as the theorem states, and an initial loss below the loss at the origin, which keeps the flow off the point where all gradients vanish [[phuong2021towards]]; the second is for that student from an infinitesimally small initialization [[phuong2021towards]].

## Evidence and limits

The theory above is for linear models, and it is where the certainty ends [[phuong2021towards]]. For networks the evidence is experimental, and it points in two directions at once [[stanton2021does]]. On the one hand, a student trained with soft targets can be much better than the same student trained on the labels alone: Hinton, Vinyals and Dean report that a small MNIST network whose only regularizer is the task of matching the soft targets of a large regularized network reaches 74 test errors, against 146 for the same small network trained on the hard labels [[hinton2014distilling]].

![[Soft targets train a small MNIST network almost to the accuracy of a large one]]

On the other hand, the student does not become a copy of the teacher, even when it has the capacity to be one. Stanton, Izmailov, Kirichenko, Alemi and Wilson measure the agreement between student and teacher, separately from the accuracy of the student on the task, and find a gap that persists on the data the student is trained on [[stanton2021does]].

![[A distilled student does not match its teacher on the distillation data]]

The two findings do not contradict each other: the first, of Hinton, Vinyals and Dean, is about the test errors of a small network on MNIST, and the second, of Stanton et al., about the agreement of a student with its teacher on CIFAR-100 [[hinton2014distilling]][[stanton2021does]]. Stanton et al. write that knowledge distillation often fails to live up to its name, transferring very limited knowledge from teacher to student: in the networks they measured, the student's predictions stay far from the teacher's even when the student has the capacity to match it [[stanton2021does]]. The paper reports that in self-distillation, where teacher and student have the same architecture, better agreement with the teacher can go with worse test accuracy, so that the gain from distillation comes partly from not matching the teacher [[stanton2021does]].

The linear theory does not apply to those networks, and no statement on this page bounds the transfer risk of a distilled deep network. The bounds of the theorems are for the expected risk over the transfer set at a fixed sample size, with the student trained to convergence by gradient flow; the experiments are runs of a fixed length, not limits of gradient flow. The paper that proves the bounds says that the extension to nonlinear models is future work [[phuong2021towards]].

## Relation to other ideas

Distillation sits between several ideas the wiki treats separately. It is a form of training on soft targets, so its objective is the [[cross-entropy loss]] against a distribution that is not the label distribution, the [[Knowledge distillation loss]], and its analysis is an analysis of that loss. It is also a form of model compression: the teacher may be an ensemble, and the student a single network of the size of one member, which is how Hinton, Vinyals and Dean motivate it [[hinton2014distilling]]. The wiki's page on [[deep ensembles]] is about why independently trained networks disagree, and an ensemble of such networks is one of the teachers that Hinton, Vinyals and Dean distill [[hinton2014distilling]].

The linear analysis shares its tools with the wiki's other exact results on linear models: a convex loss, gradient flow from zero, and the projection onto the span of the training inputs, each of which the paper states. What it adds is a target that is a function rather than a label, which is why the student can recover the teacher exactly from $d$ inputs and why the risk depends on the angle between the data and the teacher's weight vector rather than on the noise of the labels [[phuong2021towards]].

The open question the linear theory cannot answer is the one the paper names: it considers the extension to nonlinear models its main direction for future work [[phuong2021towards]]. The measurements of Stanton et al. separate fidelity from generalization and locate part of the difficulty in optimization, but they do not give a theorem [[stanton2021does]].
