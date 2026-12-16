---
type: concept
summary: "When and how a network learns a symmetry of the data that its architecture does not impose."
home: "[[Feature learning]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A network whose architecture imposes no symmetry can still learn one from the data: a deep ensemble trained with full augmentation over a finite group is exactly equivariant in the infinite-width limit, a learned canonicalization makes a compositional model universal for the group's equivariant maps, and measurements on trained image classifiers show which training choices increase the equivariance of the learned features.

**Learned equivariance** is the symmetry that a trained network carries without its architecture imposing it. An [[Equivariant network (definition)|equivariant network]] is built so that transforming the input transforms its activations by a fixed rule; nothing forbids a network that is built without that rule from learning the rule anyway, from the data it is trained on. The subject asks when this happens, how much of the symmetry a trained network carries, and what in the training — the augmentation, the architecture, the width — makes it carry more. It sits under [[Feature learning]]: the symmetry is a structure of the learned representation, and the wiki studies it beside the two ways a symmetry can enter a model, built into the function class by an equivariant architecture, or averaged into the objective by augmentation, which [[Data augmentation theory]] studies.

## Intuition

A transformation of the input either changes the answer or does not. When it does not — a rotated digit is still the same digit — the labels are constant along the orbit of each input, and every model that fits the training data well is free to give the whole orbit the same answer: the data does not force the model to track the transformation, and a model trained on enough of the orbit has no reason to. The learned equivariance of a feature is the measurable trace this leaves: a layer has learned equivariance when transforming the input moves its features by permuting or mixing the channels, so that the network represents the transformed input with the same features in transformed positions, rather than relearning the features from scratch.

Three mechanisms make this happen. The first is averaging: training on the whole orbit of every example makes the training set closed under the group, and in the infinite-width limit the ensemble prediction is then exactly equivariant at every training time, even though its individual members are not — the symmetry is emergent, a property of the average rather than of any single network. The second is composition: a canonicalization network that maps every input to a representative of its orbit, followed by any prediction function, gives a model that is equivariant in so far as the canonicalization is, and a learned canonicalization beats a frozen or heuristic one on a rotated-digit benchmark. The third is the inductive bias of the architecture itself: convolutions carry translation equivariance by construction, and the measurements show the trained convolutional networks keep more of it in their intermediate features than transformers do, while the augmentation, not the task, is what moves the score.

## The smallest model that shows it

The smallest setting in which the phenomenon is proved exactly is the deep ensemble of [[A large-width deep ensemble trained with full data augmentation is equivariant]]: an architecture with convolutional, fully-connected, flattening or local-aggregation layers, a finite group acting on the inputs and the outputs, the training set closed under the whole group, and the widths of the hidden layers infinite. There the ensemble prediction is exactly equivariant for every input and every training time, and the individual members are generically not: the equivariance exists only in the average over initializations. No smaller exact statement is known — at finite width the symmetry holds only approximately, and the source's experiments show finite ensembles approaching the exact behaviour as their size grows.

## Formal statement

The measure of the phenomenon is [[Learned equivariance of a feature map]], the correlation the source computes between the features of a transformed input and the transformed features of the original one. The exact statement is the ensemble theorem:

![[A large-width deep ensemble trained with full data augmentation is equivariant]]

The compositional construction has its own universality:

![[A learned canonicalization makes a compositional model of a group universal for equivariant maps]]

What a trained network does without either construction is measured, not proved, by three empirical results:

![[Making the task rotation-invariant does not increase learned equivariance of intermediate features]]

![[Data augmentation, reduced capacity and convolutions increase learned equivariance in image classifiers]]

![[Training a canonicalization network beats frozen and heuristic ones on Rotated-MNIST]]

## Evidence and limits

The proved result is exact only in its limits. The ensemble theorem needs a finite group, augmentation over the whole group, and infinite width; a continuous group enters only through a discretization bound for a finite subgroup, random draws from the group instead of the whole orbit are not controlled, and finite-width corrections to the kernel limit are outside it. The statement is about the symmetry of the predictor, not its accuracy: the source's comparison with an equivariant architecture is empirical only. The universality theorem says the compositional model can represent every continuous equivariant map; it says nothing about training or sample complexity, and its equivariance is exact only in so far as the learned canonicalization is itself equivariant, which the experiments do not check.

The empirical results are measurements on particular trained networks. The rotation-task null result is on three constructions of a digit set that this wiki has no note for; the augmentation and capacity findings are on CIFAR-10 at four widths of one architecture family; the architecture comparison is over six published ImageNet checkpoints, and the same paper's correlation between learned translation equivariance and ImageNet accuracy over those six models is weak. The measure itself covers only affine transformations that map a discrete grid to itself — integer shifts and multiples of ninety degrees — and not continuous rotations or general scalings. None of the three reports its initialization or loss beyond the optimizer named, so the setup is only partly recorded for each.

## Relation to other ideas

- [[Equivariant networks]] build the symmetry into the function class; learned equivariance is what a network does when nothing is built in. The two are compared on [[Rotated MNIST]] by [[Training a canonicalization network beats frozen and heuristic ones on Rotated-MNIST]], where a learned canonicalization reaches group-convolution-level errors on a plain CNN.
- [[Data augmentation theory]] studies augmentation as an objective — orbit averaging, its bias and variance — while this page studies what augmentation does to the symmetry of the learned predictor. [[Full data augmentation over a finite group]] is the condition under which the ensemble theorem holds.
- [[Universality of invariant and equivariant networks]] asks which symmetric functions an architecture that respects a symmetry can represent; the compositional result answers the same question for a model built by canonicalization instead of by constraint.
- [[Sample complexity of invariance]] asks what a built-in symmetry saves in data; the open problem "Learning unknown symmetries" asks when a network can discover a symmetry it was not built with at the same cost.
- [[Approximate equivariance and sample size]] is the open problem on the other side: when enforcing an imperfect symmetry costs more than it saves. Learned equivariance is one way the imperfect symmetry arrives — from training rather than from design.