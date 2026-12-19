---
type: result
summary: With ResNet18 on MNIST and CIFAR10, all four neural-collapse metrics collapse under SGD, Adam and L-BFGS.
rigor: empirical
provenance: published
source: "[[zhu2021geometric]]"
locator: "Section 4.1 and Figure 3"
assumes: ["[[CIFAR-10]]", "[[MNIST]]", "[[Cross-entropy loss]]", "[[L2 regularization (definition)]]", "[[Trained by stochastic gradient descent, Adam or L-BFGS]]"]
architectures: ["[[Convolutional networks]]"]
uses: ["[[The four properties of neural collapse]]"]
about: ["[[Neural collapse under end-to-end training]]"]
unreported: [initialization]
review: draft
---

Train ResNet18 on MNIST and on CIFAR10 with the cross-entropy loss and weight decay, once each with SGD, Adam and L-BFGS. Then the four measured quantities of [[The four properties of neural collapse|neural collapse]] — the within-class to between-class covariance ratio, the distance of the classifier from a simplex ETF, the distance of the classifier from the centred class means, and the collapse of the bias — all decrease toward zero during the terminal phase of training, under all three algorithms.

## Method

This is the recipe of Section 4.1 of the source: the networks are trained for 200 epochs on each of the two datasets, with weight decay $5\times10^{-4}$ and no data augmentation; Sections 4.2 and 4.3 use the same 200 epochs and the same weight decay, with data augmentation and a modified ResNet50 in Section 4.3. SGD uses momentum $0.9$ and initial learning rate $0.05$; Adam uses moments $\beta_1 = 0.9$ and $\beta_2 = 0.999$ and initial learning rate $0.001$; L-BFGS uses memory size 10 and initial learning rate $0.1$ with a strong Wolfe line search. The learning rates of SGD and Adam are divided by ten every 40 epochs. The measurements are made on the last-layer features and classifier of the training set: the trace of the within-class covariance times the pseudoinverse of the between-class covariance, divided by the number of classes; the Frobenius distance between the normalized classifier Gram matrix and a normalized simplex-ETF Gram matrix; the Frobenius distance between the normalized product of the classifier and the centred class means and the same target; and the norm of the bias plus the classifier times the global mean.

## Remarks

This is a measurement, not a theorem. It shows that the pattern does not depend on the optimizer in these two settings; it does not show that every optimizer reaches it, and the authors report that the three algorithms produce different test accuracies even though all of them collapse. [[papyan2020prevalence]] report the same phenomenon for SGD with momentum on a larger set of datasets and architectures.

- On [[Neural collapse under end-to-end training]]: In ResNet18 networks trained end-to-end by SGD, Adam and L-BFGS on MNIST and CIFAR10, all four measured quantities of [[The four properties of neural collapse|neural collapse]] decrease toward zero as training proceeds — the first property of the open problem, the vanishing of within-class variability relative to the separation of class means, included — under all three algorithms, and the paper reads this as neural collapse happening regardless of the choice of training methods. That all three algorithms reach the same end state along the same run is what the open problem asks about; the source states no such question. The measurement covers only this architecture, these two datasets and these three algorithms, as a trend and not as a proof.
