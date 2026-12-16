---
type: open-problem
summary: "When does a teacher's distribution over incorrect classes let a smaller student generalize to class pairs rarely seen together?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> When a teacher assigns probability to every incorrect class, under what conditions does the student distilled from it classify inputs of a class pair that the transfer set never contained, at least as well as a student trained on the labels of the classes it did contain?

## The question

The Open problems hub poses the question: when does a teacher's distribution over incorrect classes let a smaller student generalize to class pairs rarely seen together? No paper states it as a theorem or a conjecture, and this page states no conjecture of its own. What is missing for a precise statement is a measure of "rarely seen together" that can be computed from the transfer set and a teacher, and a class of students for which the question has an answer: the empirical evidence below is one experiment each, on one architecture pair per dataset, with no statement that says what a pair of classes must satisfy for the transfer to carry.

The question reads the mechanism of distillation as the claim it is. Hinton, Vinyals and Dean write that the relative probabilities that a trained classifier assigns to its incorrect classes "tell us a lot about how the cumbersome model tends to generalize", and that a small model trained to match those probabilities "will typically do much better on test data". On this page's reading, the mechanism they claim, with their hedge, is about the objective, not a measured fact. They give it one direct test: on MNIST, with every example of the digit $3$ omitted from the transfer set, the distilled model still classifies test $3$s, once its output bias for the class is corrected. The question asks when that happens, and asks it for the harder case the experiment does not reach: a class *pair* that co-occurs rarely or never in the transfer set, where the student has no input of the pair at all and only the teacher's distribution over the pair tells it what the pair looks like.

The wiki's own theory of distillation says nothing about this. The theorems of [[phuong2021towards]] are for a linear teacher and a linear or deep linear student, where the student recovers the teacher's weight vector once the transfer set has at least $d$ inputs and its transfer risk is zero: the question there is a *span* question, whether the transfer set spans the input space, not a *class-pair* question, and the theorems do not distinguish a class that is rare from a class that is absent. The measurements of [[stanton2021does]] separate fidelity from generalization and locate the difficulty partly in optimization, but they do not give a theorem and they do not measure a class pair that the transfer set never contained.

## What is known

The empirical evidence for the mechanism is direct but small. Hinton, Vinyals and Dean omit a digit from the transfer set and the distilled model classifies it anyway; [[muller2020subclass]] recover a subclass structure a binary teacher invented, without the student ever seeing a subclass label; and [[nayak2019zero]] show that a student distilled on inputs crafted from the teacher alone reaches 98.77% on MNIST, below distillation on the real training data but far above the data-free baselines it is compared with. None of the three compares itself with the others; what the three have in common, on this page's reading, is that the transfer set is not the teacher's training distribution and the student still learns distinctions the teacher holds, and what separates them is how the transfer set is replaced — a whole class removed, a label grouping, or the samples themselves.

![[A distilled student classifies a digit class absent from its transfer set]]

![[A distilled student recovers the subclass structure of a teacher trained on binary labels]]

![[Data-free distillation on teacher-crafted inputs approaches full-data distillation on MNIST]]

The linear theory gives the shape of an answer for a model where the question is exactly solvable, and shows where the question changes. In the setting of [[A distilled linear student recovers the teacher's weight vector]], the student's weight vector is the projection of the teacher's onto the span of the transfer inputs: a transfer set of $n \ge d$ inputs recovers the teacher exactly, and below $d$ the student is the best approximation its data can express. The expected transfer risk is zero for $n \ge d$ and bounded by the tail probability of the angle between the data and the teacher's weight vector for $n < d$. This is a statement about the expected risk of the converged student in the linear binary case — the paper proves it for binary classification with a linear teacher and a linear or deep linear student trained by gradient flow to convergence — and it says nothing about the rate at which a student approaches its teacher during training, nor about the deep networks the empirical evidence lives in.

![[The transfer risk of a distilled linear student is bounded by the angle of the data to the teacher]]

Adding inputs to the transfer set never turns the student's weight vector away from the teacher's, which is the reason the risk cannot get worse with more data.

![[Adding inputs never increases the angle between the distilled student and the teacher]]

The theorems measure how far the student is from the teacher in the limit of gradient flow on a transfer set drawn from the same distribution as the data, and they are proved for binary classification with a linear teacher and a linear or deep linear student. On this page's reading, they do not measure a class pair that the transfer set never contained, and they are not theorems about the deep networks in which the empirical evidence lives; where the two bodies of work meet is left open. On those networks the fidelity of the student is measured and stays low even when the student has the capacity to match its teacher.

![[A distilled student does not match its teacher on the distillation data]]

## What a solution would have to show

A solution would state, for a class of teachers and students and a class of transfer sets, a condition under which the distilled student classifies inputs of an unseen class pair as well as it classifies inputs of the pairs it did see, and a condition under which it does not. The condition has to be about the transfer set and the teacher's distribution, not about the size of the transfer set: the linear theory already says that the transfer risk is zero once the transfer set spans the input space, and a solution for class pairs must explain what the span theorem misses, which is that a class pair can be rare in the joint distribution of inputs and labels while every input of the transfer set still lies in the span.

This page reads the empirical evidence as giving the shape of what such a condition must cover. The omitted-digit experiment shows that a class the student never saw can be recovered after a bias correction chosen on the test set; the subclass experiment shows the same recovery when the teacher is made to say more per example than its labels do; and the data-free experiment shows that the transfer set need not contain any real sample for the transfer to work, so long as the crafted inputs carry the teacher's distinctions. None of the three papers states a condition of this kind; the reading above is the wiki's. A solution would have to say which of these three features of a transfer set — the absence of a class, the richness of the teacher's distribution per example, or the coverage of the input space — is the one that decides the generalization to an unseen class pair, and why the others do not.

## Approaches tried

The evidence comes from three directions, and on this page's reading none of them gives a condition: none of the three papers states a theorem, or a condition on the teacher or the data, under which the transfer works.

Hinton, Vinyals and Dean test the mechanism by removing data. On MNIST they omit a whole class from the transfer set and find that the distilled model still classifies it, after a bias correction chosen on the test set; the numbers are for a temperature-20 distillation of a two-hidden-layer 800-unit student from a two-hidden-layer 1200-unit teacher, and they also report a transfer set of only two classes, where the same correction takes the test error from 47.3% to 13.2%. They read this as evidence that the relative probabilities of incorrect answers carry the teacher's generalization. The experiment stops at one dataset, one temperature and one architecture pair, and the correction is an oracle choice, not a learned one.

[[muller2020subclass]] and [[nayak2019zero]] test it by changing what the transfer set is. Müller, Kornblith and Hinton force a teacher trained on binary labels to invent subclasses and distill the subclass probabilities: the student closes the gap between binary and ten-class training without ever seeing a subclass label. Nayak, Mopuri, Shaj, Babu and Chakraborty synthesize a transfer set from the teacher alone, by sampling softmax vectors from a Dirichlet whose concentrations come from the teacher's class-similarity matrix, and distill on the crafted inputs: the student reaches 98.77% on MNIST with no original data in the transfer set, after a finetuning stage on crafted and augmented crafted inputs that the paper does not say whether real samples join. Both change the transfer set and measure what the student learns; on this page's reading, neither states when the change works.

[[stanton2021does]] measures the fidelity of the student and finds that it stays low on the distillation data itself, which locates part of the difficulty in optimization rather than in the data; and [[phuong2021towards]] solves the linear case, which shows that a span condition can be enough for a linear student and suggests what the missing condition for a deep one might look like. On this page's reading, neither gives a statement about a class pair the transfer set never contained, which is what the question asks.