---
type: concept
summary: "What gradient training does to rare classes, and the adjustments of the loss that correct it."
home: "[[Generalization]]"
prerequisites: ["[[Cross-entropy loss]]"]
aliases: [Long-tail learning, Class imbalance]
frameworks: []
models: []
architectures: ["[[Convolutional networks]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A classifier trained by minimizing plain cross-entropy on imbalanced data is biased towards the majority classes: the rare classes are learned slowly and their classifier rows can collapse together, while the misclassification error still looks low; the fixes that theory supports are to measure the balanced error and to offset the scores by the log class frequency, in the loss or after training.

> [!notation]
> - $C$ — the number of classes.
> - $q$ — the number of classes in the continuous-time setting of [[Under heavy-tailed class imbalance gradient descent is slow on the low-frequency classes while sign descent is not]], as [[Classes of one shared input vector with a linear softmax model]] declares it.
> - $\rho$ — the imbalance ratio $n_{\mathrm A}/n_{\mathrm B}$ between the two class sizes of [[Two groups of classes with different sample counts]].

**Learning under class imbalance** is what happens when the labels of a training set are far from uniform — most examples come from a few classes and a long tail of rare classes makes up the rest — and how training can be adjusted to keep accuracy on the rare classes. The setting matters because natural data are imbalanced: an object detector sees a thousand background patches for every foreground one ([[lin2017focal]], Section 3), and real-world classification datasets have many labels with only a few samples ([[menon2021longtail]], Section 1). The imbalance does not only make the rare classes hard to learn: it makes the *plain* misclassification error a poor measure of what was learned, since a classifier that assigns every input to the majority class has a low misclassification error and a balanced error of $1 - 1/C$ ([[menon2021longtail]], Equation 2). This page states what gradient training does to the rare classes, the small models in which the effect can be computed, the loss adjustments that correct it and where each of the statements stops.

## Intuition

A training set has two numbers per class: how many examples it has, and how the loss weights them. Plain training weights the classes by their frequency, and this is where the bias enters. The loss of a class is averaged over its examples, so a class of frequency $0.1\%$ contributes one ten-thousandth of the gradient of a class of frequency $10\%$: under gradient descent its weights move a hundred times slower. [[kunstner2024heavytailed]] prove this separation in a continuous-time limit, and the mechanism is the one Adam was invented to remove — sign descent is blind to the frequency, which the source takes as a proxy for Adam ([[Adaptive gradient methods]]).

The second effect is geometric rather than dynamic. The rows of the classifier of a network trained on imbalanced data need not merely be under-trained: [[fang2021exploring]] show that in a solvable model, the rows of the minority classes *coincide* as the imbalance ratio grows, so the network cannot tell the minority classes apart at all. Their experiments on trained networks find the collapse at finite imbalance ratios and show that it lowers minority test accuracy.

The third effect is in the measurement. When the classes are imbalanced, the misclassification error is dominated by the majority classes, so a classifier can look good while predicting nothing correctly on the tail. The balanced error — the average of the per-class error rates, each class weighted equally — is the measure the fixes are written against.

The fixes the sources support come in three kinds, all of them the source's own three streams ([[menon2021longtail]], Section 2): resample the inputs so the classes are balanced; reweight the outputs — post-hoc, after training; or change the loss so that a rare example counts more. This page states the last two as the theory-backed ones: post-hoc logit adjustment and the logit adjusted loss of [[menon2021longtail]], the focal loss of [[lin2017focal]], which reshapes the loss by how well the model already classifies an example, and the class-balanced reweighting that the logit adjusted loss recovers as a special case ($\delta_y = 1$ in its consistency theorem).

## The smallest model that shows it

The smallest setting that shows the dynamic effect is [[kunstner2024heavytailed]]'s: $q$ classes with frequencies $\omega_1, \ldots, \omega_q$, every sample of class $k$ the same vector — the $k$-th standard basis vector — and a linear softmax map trained on the cross-entropy loss, whose continuous-time limits are gradient flow and sign descent:

![[Classes of one shared input vector with a linear softmax model]]

The setting is stripped down — one large step solves it — and its source calls it biased towards sign descent, but the separation of the two update rules is already visible in the dynamics of the weights: under gradient flow the weight of class $k$ moves at a speed proportional to $\omega_k$, under sign descent at a speed that does not depend on $\omega_k$ ([[Under heavy-tailed class imbalance gradient descent is slow on the low-frequency classes while sign descent is not]], Proof).

The smallest setting that shows the collapse effect is the layer-peeled model of [[fang2021exploring]], in which the layers below the last are peeled away and the last-layer features and classifier are the free variables:

![[Layer-peeled model]]

With cross-entropy, $K_{\mathrm A}$ classes of $n_{\mathrm A}$ examples each and the rest of $n_{\mathrm B}$ examples each, $n_{\mathrm A}>n_{\mathrm B}$, the theorem says the rows of the minority classes coincide as the ratio $\rho = n_{\mathrm A}/n_{\mathrm B}$ tends to infinity. The same model with penalties instead of norm constraints gives a finite threshold for a related quantity ([[Minority mean predictions coincide above a finite imbalance threshold]]).

The smallest setting that shows the loss effect is the Bayes-optimal classifier itself. For the balanced error the optimal rule is the one that maximizes the class-conditional probability, so a classifier trained on the imbalanced posterior must have its logits shifted by the log class priors to be optimal ([[menon2021longtail]], Section 3, Equation 8); the logit adjusted loss bakes that shift into the training loss, and the post-hoc adjustment applies it after training. Both are exactly computable in the binary Gaussian setting the source uses to test them, where the Bayes-optimal separator passes through the origin ([[menon2021longtail]], Section 6.1, Equation 12).

## Formal statement

The statements below are what the page shows; each names its source and where in the source it stands, and the conditions it holds under are in its note.

The dynamic effect, proved in the continuous-time limit:

![[Under heavy-tailed class imbalance gradient descent is slow on the low-frequency classes while sign descent is not]]

The geometric effect, proved in the layer-peeled model:

![[Minority classifiers collapse to a single vector when the imbalance ratio is large]]

The same effect at a finite imbalance ratio, proved for a related quantity:

![[Minority mean predictions coincide above a finite imbalance threshold]]

The effect in trained networks, observed:

![[Minority collapse occurs in trained networks and lowers minority test accuracy]]

The bias at test time, in the in-context setting:

![[Test-time label imbalance biases in-context multiclass classification toward majority classes]]

The measure the fixes are written against:

![[Balanced error (definition)]]

The loss that offsets the scores by the log class frequency:

![[Logit-adjusted cross-entropy (definition)]]

The theorem that says when the offset is the right one:

![[The logit adjusted loss is Fisher consistent for the balanced error]]

The loss that reshapes the loss by how well an example is already classified, for the extreme foreground–background imbalance of dense detection:

![[Focal loss]]

The measurement that the offset works:

![[The logit adjusted loss lowers the balanced error below plain training on long-tailed datasets]]

## Under which conditions

| Statement | data | target | architecture | objective | algorithm | regime |
| --- | --- | --- | --- | --- | --- | --- |
| Under heavy-tailed class imbalance gradient descent is slow on the low-frequency classes while sign descent is not | every sample of a class is the same vector | the loss of a class | linear softmax map | cross-entropy | gradient flow / sign descent | continuous time |
| Minority classifiers collapse to a single vector when the imbalance ratio is large | two groups of class sizes | not reported | not reported | cross-entropy | not reported | $\rho \to \infty$ |
| Minority mean predictions coincide above a finite imbalance threshold | two groups of class sizes | not reported | not reported | penalized cross-entropy | not reported | finite ratio |
| Minority collapse occurs in trained networks and lowers minority test accuracy | FashionMNIST, CIFAR10 | not reported | VGG, ResNet | cross-entropy | not reported | finite ratio |
| Test-time label imbalance biases in-context multiclass classification toward majority classes | realizable in-context tasks | not reported | transformers | cross-entropy | one self-attention layer | not reported |
| The logit adjusted loss is Fisher consistent for the balanced error | measurable scorers, skewed labels | not reported | not reported | the loss with margins | not reported | not reported |
| The logit adjusted loss lowers the balanced error below plain training on long-tailed datasets | long-tailed versions of the four datasets | not reported | convolutional networks | the loss with margins | SGD with momentum | not reported |

## Evidence and limits

The dynamic theorem is proved on a setting its own source calls oversimplified: every sample of a class is the same vector, the problem is solvable in one large step, and the loss of every class decreases monotonically, which fails once a bias term is added. It is about gradient flow and continuous-time sign descent, not about Adam with its momentum and its second-moment average; the source uses sign descent as a proxy for Adam, and its experiments show the gap across class frequencies already with full-batch deterministic gradient descent, so the gap is not caused by minibatch noise ([[kunstner2024heavytailed]]).

The collapse theorems are stated for the layer-peeled model with cross-entropy. The limiting result says the rows coincide as the imbalance ratio tends to infinity, not at a finite ratio; the source leaves open whether the rows become exactly equal at a finite ratio. The finite threshold of [[hong2024neural]] concerns mean predictions under penalties, not the rows under norm constraints, so it does not answer that question. The measurements are on VGG and ResNet on FashionMNIST and CIFAR10 at a finite ratio, and they confirm the pattern rather than prove it ([[fang2021exploring]]).

The consistency theorem of [[menon2021longtail]] is about the minimizer of the expected loss over all measurable scorers, not about what an optimizer finds in a network in finite samples; its binary analysis gives a necessary and sufficient condition, but the multiclass theorem is only sufficient and does not say that other choices of weights and margins are inconsistent. The source also shows that the assumption behind post-hoc weight normalisation — that the weight norm tracks the class frequency — fails under Adam, whose weight norms are anti-correlated or independent of frequency ([[menon2021longtail]], Section 2, Figure 1). The source contrasts the two corrections: weight normalisation divides the logits by $\nu_y^{\tau}$, a multiplicative update, while logit adjustment adds the log-frequency, an additive update; the multiplicative correction cannot lift a rare class with a negative score above a dominant class with a positive one, which is why it is not consistent for the balanced error (Section 4.2).

The measurement of the loss effect is on four long-tailed image datasets with ResNet backbones trained with SGD with momentum, and the comparison rows for the adaptive and equalised margin losses mix the source's runs with numbers quoted from [[menon2021longtail]]'s predecessors; the source reports no other architectures and no theory that predicts the ordering. The focal loss is measured on dense detection with RetinaNet, where the imbalance between foreground and background reaches 1:1000, and its source states that the exact form of the modulating factor is not crucial and that the $\gamma=2$ setting is what works there, not a universal constant ([[lin2017focal]], Section 3.2 and Appendix A).

What none of the statements says is what happens in a network that learns its own features at a finite imbalance ratio: the theorems are about the layer-peeled model and about continuous-time limits, and the measurements about trained networks are observations. The open problems [[Margins under class imbalance]] and [[Merging of minority classes]] collect what would be needed of an answer.

## Relation to other ideas

- [[Memorization and the long tail]]: the same long-tailed data seen from the side of generalization — that a good algorithm must memorize the rare examples, priced by the frequency prior.
- [[Neural collapse]]: the end-state geometry of training; the minority-collapse results above are its class-imbalance form, in which the classifier rows of the minority classes coincide.
- [[Adaptive gradient methods]]: the dynamic theorem above is one mechanism of Adam's advantage on language — a sign step is blind to the class frequency that a gradient step is proportional to.
- [[Cross-entropy loss]]: the loss that plain training minimizes and that every adjustment on this page modifies; the balanced error definition and the logit adjusted loss are built on it.
- [[Generalization puzzle]]: the puzzle asks why networks that fit random labels generalize; [[feldman2020does]] argue that on long-tailed data, fitting the tail is what close-to-optimal error requires. The link to the puzzle is this page's own; the paper does not name it.
- [[Long-tailed mixture model]]: the model that states the memorization theory of [[Memorization and the long tail]].
- [[Margins under class imbalance]] and [[Merging of minority classes]]: the open problems that the statements above leave open — which statistic predicts the error on the rarest classes, and at what degree of imbalance distinct minority classes become indistinguishable.

## References

The loss adjustments are [[menon2021longtail]] (logit adjustment, balanced error) and [[lin2017focal]] (focal loss); the dynamic theorem is [[kunstner2024heavytailed]]; the collapse theorems are [[fang2021exploring]] and [[hong2024neural]]; the test-time bias is [[yoon2026transformers]]; the memorization side is [[feldman2020does]].