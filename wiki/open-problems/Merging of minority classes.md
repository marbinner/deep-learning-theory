---
type: open-problem
summary: "At what degree of imbalance do distinct minority classes become indistinguishable to a trained classifier with a finite feature dimension?"
home: "[[Open problems]]"
prerequisites: ["[[Neural collapse]]"]
status: open
review: draft
---

> [!open]
> Fix the number of classes, the training set — $K_{\mathrm A}$ majority classes with $n_{\mathrm A}$ examples each and $K_{\mathrm B}$ minority classes with $n_{\mathrm B}$ examples each, imbalance ratio $\rho=n_{\mathrm A}/n_{\mathrm B}$ as in [[Two groups of classes with different sample counts]] — the feature dimension, the loss, the penalty and the training procedure. As $\rho$ grows, is there a finite threshold $\rho^\star$ — a function of the minority class size, the numbers of classes, the feature dimension and the regularization — such that for $\rho>\rho^\star$ the classifier can no longer tell two minority classes apart?

> [!notation]
> - $\rho$ — the imbalance ratio $n_{\mathrm A}/n_{\mathrm B}$ between the two class sizes, as in [[Two groups of classes with different sample counts]]; this page uses that meaning wherever a result it embeds writes the ratio another way.
> - $\rho^\star$ — the threshold imbalance ratio of the question: the value above which the minority classes become indistinguishable, once the quantity that says so is fixed.

## The question

No paper states this question as a conjecture, so this page states no conjecture of its own. What is missing for a precise statement is a choice of the quantity that says two classes are told apart. This page reads the known results as two attempts at one question, measured in two different ways; no paper frames them this way, and this page's answer is that neither yet answers the question.

The first is the geometry of the last-layer classifier. [[fang2021exploring]] measure the average cosine of the angles between the minority classifier rows of their [[Layer-peeled model|layer-peeled model]], and their numerical solution of the model shows a phase transition: below a threshold $R_0$ that depends on the class sizes and on the norm bounds the minority classes are distinguishable, and above it the rows coincide and the network predicts equal probabilities for all minority classes regardless of the input. Their theorem, however, proves only the limit as $\rho\to\infty$; they write the proof that the rows become exactly equal at a finite ratio up as a question for future work.

The second is the equality of the minority classes' mean predictions. [[hong2024neural]] minimize penalized [[Cross-entropy loss|cross-entropy]] over free features and give a sharp finite threshold, but for the mean score vectors of the classes at a global optimum, with the penalty in place of norm constraints. As far as this page can tell, the two quantities — classifier rows under norm constraints, mean predictions under penalties — are different variables of different models, and no paper it cites says when equality of one forces equality of the other. By this page's framing, a precise statement of the question would have to fix the quantity, the model — trained network or free features — and the meaning of "cannot be told apart": identical classifier rows, identical mean predictions, or predictions that a test example cannot distinguish.

## What is known

**The limit is proved for classifier rows under norm constraints.** In the layer-peeled model with cross-entropy, as the imbalance ratio tends to infinity with the numbers of classes in the two groups fixed, the classifier rows of any two minority classes of any global minimizer coincide:

![[Minority classifiers collapse to a single vector when the imbalance ratio is large]]

The same paper's convex relaxation, solved numerically, shows the collapse arriving at a finite ratio: the average between-minority cosine reaches one once $\rho$ passes a threshold $R_0$ that decreases as the norm bounds or the number of minority classes decrease. The proof of exact equality at a finite ratio is left open by the source, which attributes the phenomenon to the norm constraints, or equivalently to weight decay.

**A finite sufficient bound exists in the bias-free layer-peeled model.** The wiki's own result [[A finite imbalance ratio forces exact equality of minority classifiers in the layer-peeled model]] proves that in the bias-free layer-peeled model two equally frequent rare classes must have identical classifier rows at every global optimum once enough other classes are sufficiently frequent. Its bound is sufficient, not sharp: it does not determine the smallest ratio that forces equality, and it asks that the two minority classes have the same count.

**A sharp finite threshold exists for mean predictions under penalties.** With two class sizes and penalized cross-entropy on free features, the mean score vectors of all minority classes coincide once the total sample size times the effective penalty reaches the square root of the minority class size:

![[Minority mean predictions coincide above a finite imbalance threshold]]

The source's experiments on ResNet18 trained on CIFAR10 confirm that the threshold $\lambda_Z=\sqrt{n_{\mathrm B}}/n$ for minority collapse matches the measurement, while its threshold for complete collapse overestimates ([[hong2024neural]], Section 4.3).

**The pattern occurs in trained networks, with a cost in accuracy.** In VGG and ResNet training on FashionMNIST and CIFAR10 with ten classes split into a majority and a minority group, the average cosine of the minority classifier rows rises to one as the imbalance ratio grows (Figure 4), and the minority test accuracy at $R=1000$ is lower than at $R=1$ (Figure 5, which contrasts the two ratios rather than tracing accuracy along the ratio); oversampling the minority classes enlarges the between-minority angles and improves minority test accuracy for some oversampling rates:

![[Minority collapse occurs in trained networks and lowers minority test accuracy]]

**Tempering changes what the collapse leaves open.** Under extreme imbalance in the layer-peeled model, the vanilla loss gives the minority collapse solution when the global solution has a limit; a temperature on the last-layer features gives neural collapse, and a temperature on the classifier, when the global solution has a directional limit, gives minority class means at the angles the source derives — the largest an equiangular frame allows:

![[Importance tempering extricates minority collapse when the temperature goes on the classifier]]

## What a solution would have to show

A solution, by this page's framing, would have to name the quantity — the classifier rows, the mean score vectors, or the predicted probabilities on a test distribution — and then either prove or measure a finite threshold for it in terms of the imbalance ratio, the minority class size, the number of classes, the feature dimension and the regularization. No paper prescribes this; it is what the page's own reading of the results above asks for. Concretely, this page sees three things missing, each visible in the results above:

- **A finite threshold for classifier rows under norm constraints.** [[fang2021exploring]] prove the limit and their numerics show a finite $R_0$; the wiki's own result [[A finite imbalance ratio forces exact equality of minority classifiers in the layer-peeled model]] gives a sufficient finite bound for equally frequent rare classes. What is missing is the sharp threshold: the smallest $R_0(K_{\mathrm A},K_{\mathrm B},n_{\mathrm B},E_W,E_H)$ at which the rows of any global minimizer coincide, with or without the equal-count restriction.
- **A bridge between the two quantities.** No paper this page cites says whether equality of minority classifier rows forces equality of mean predictions or of predicted probabilities, or the reverse — this is the page's observation, not a claim of the sources. [[Minority mean predictions coincide above a finite imbalance threshold]] and [[Minority classifiers collapse to a single vector when the imbalance ratio is large]] concern different variables of different regularizations, and the page [[Neural collapse]] notes that the finite threshold for mean predictions leaves the question about classifier rows under norm constraints unanswered.
- **A threshold for a network that learns its features.** Every theorem above is about free last-layer features. The measurements of [[Minority collapse occurs in trained networks and lowers minority test accuracy]] locate a finite transition in trained VGG and ResNet networks, but no theorem connects the threshold of a free-feature model to the ratio at which a trained network's minority classifiers become indistinguishable, and [[hong2024neural]] report that their predicted and measured thresholds differ for complete collapse.

## Approaches tried

- **Numerical solution of the layer-peeled model through its convex relaxation** ([[fang2021exploring]], Section 4). Solve the semidefinite relaxation of the model for two class sizes, read off the average between-minority cosine as a function of $\rho$, and prove the infinite-ratio limit. It exhibited the two-phase behaviour and the finite threshold $R_0$, and it located the phenomenon in the norm constraints: a larger weight decay makes the collapse occur earlier, though no penalty removes it for arbitrarily large $\rho$. It stopped at the limit theorem and numerics: the finite-ratio equality is left as future work, and only two-valued class sizes are treated.
- **Exact characterization of the penalized free-feature model** ([[hong2024neural]], Sections 3 and 4). Convexify the unconstrained features model into a nuclear-norm problem, characterize the block structure of its global minimizer for two class sizes, and read the minority-collapse threshold off it. It gave the sharp threshold for mean predictions and confirmed it on ResNet18/CIFAR10 runs, while its complete-collapse threshold overestimates the measured one. It stopped at free features and at the training optimum: no test error, no training time, and no statement about classifier rows under the norm constraints of the layer-peeled model.
- **Oversampling and tempering as fixes** ([[fang2021exploring]], Section 5; [[lu2022importance]], Section 3). Oversampling restores the minority class size in the model's terms and enlarges the between-minority angles, with an optimal rate beyond which test performance degrades; importance tempering with temperatures proportional to the square root of the group sizes moves the extreme-imbalance solution away from the minority collapse, but only when the temperature is placed on the classifier rather than on the features. Both were tested in the simplified models and in the experiments the sources report; by this page's assessment, neither gives a threshold in terms of the quantities the question asks about.