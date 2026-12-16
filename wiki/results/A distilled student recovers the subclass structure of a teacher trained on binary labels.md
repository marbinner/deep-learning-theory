---
type: result
summary: On CIFAR-2x5, an AlexNet student distilled on the subclass probabilities of a binary teacher reaches 91.4% binary accuracy, above the 91.3% of a student trained with the ten true labels and the 89.1% of one trained on binary labels.
rigor: empirical
provenance: published
source: "[[muller2020subclass]]"
locator: "Section 4.1.2 and Table 2"
assumes: ["[[CIFAR-10]]", "[[Knowledge distillation (definition)]]", "[[Cross-entropy loss]]", "[[Rectified linear activation]]", "[[Nesterov momentum]]", "[[Weight decay (definition)]]"]
unreported: [initialization]
architectures: ["[[Convolutional networks]]"]
about: ["[[Knowledge distillation]]"]
review: draft
---

On [[CIFAR-10]] regrouped into a binary task, CIFAR-2x5, an AlexNet student distilled on the subclass probabilities of a ResNet-20 teacher that was trained only on binary labels, with a subclass head and an auxiliary loss that spreads examples across subclasses, reaches 91.4% binary accuracy against 89.1% for a student trained on the binary labels alone, 91.3% for a student trained with the ten true labels and 90.1% for a student distilled on the teacher's class probabilities: the 2.2% gap between the students trained with the ten true subclass labels and with binary labels alone is closed, and passed, without the student ever seeing a subclass label. The same student classifies examples into the ten original classes with 68.3% accuracy, slightly below the teacher's 70.2% on the same measure — the teacher's subclass logits, read by argmax over the subclass layer with the permutation that maximizes accuracy, on the best of 3 runs — which is not the teacher's accuracy as a ten-class classifier (93.5% when trained on CIFAR-10, Table 1 of the source).

```quote
We start by training the network on the two tasks without distillation, as a baseline. We observe a gap of 2.2% between a network trained with subclass labels (CIFAR-10) and a network without access to this extra information (CIFAR-2x5). Next, we train the student in two different situations. First we use conventional distillation.
We observe a 1.0% accuracy gain compared to the baseline student. Then we train the same student with penultimate layer distillation and we get similar gain to conventional distillation: 1.0% accuracy gain. Finally, we test subclass distillation, where we distill from a teacher that was trained to perform binary classification, but with the subclass head and auxiliary loss.
With subclass distillation, we observe a 2.3% accuracy improvement compared to the baseline student.
The subclass distillation student can also classify the examples over 10 classes with 68.3% accuracy which is slightly below the teacher (70.2% which was the best of 3 runs). Note that the student trained with subclass distillation can completely recover the 2.2% gap between the models trained with hard targets on CIFAR-10 and CIFAR-2x5 without ever seeing the “true” subclass labels.
```

## Method

Empirical. The teacher is a ResNet-20 trained on the binary grouping of [[CIFAR-10]] (CIFAR-2x5: airplane, automobile, bird, cat, deer in one class; dog, frog, horse, ship, truck in the other) with a subclass head of five subclasses per class and an auxiliary loss that makes the subclass predictions confident and diverse, for 64k steps with minibatch size 128, a cosine learning-rate schedule, Nesterov momentum 0.9, starting learning rate 0.1, weight decay 0.0003 and auxiliary-loss temperature 2.0 (Appendix A of the source). The student is an AlexNet trained for 100k steps to match the teacher's subclass probabilities with the subclass distillation loss (Eq. 3 of the source); the paper sweeps temperature (1.0, 2.0, 4.0, 8.0, 16.0) and task balance (0.0, 0.25, 0.5, 0.75) for the CIFAR-2x5 runs, does not say what the task balance of subclass distillation mixes with, and does not say which values the 91.4% run used. Results are averaged over 3 runs (Table 2). The ten-class accuracy of the student is measured by taking the argmax of its subclass layer and picking the permutation that maximizes accuracy.

## Remarks

- The transfer works because the teacher's subclass logits carry more information per example than its class logits: the information the hard labels carry is logarithmic in the number of classes, while the information about how the teacher generalizes is linear in it, provided the distillation uses the logits or a cross-entropy at high temperature; a teacher with few classes therefore transfers less, and inventing subclasses raises the number of outputs (Section 2 of the source).
- The subclass labels the student never sees are not needed: the student matches the teacher's distribution over the invented subclasses, and the gap to a student with the true labels closes.
- The paper does not state what limits the ten-class accuracy of the student below the teacher's; it attributes the advantage to more bits per training example, and reports the gain over conventional distillation as small where the transfer set is large (Section 4.3 of the source, on Criteo).