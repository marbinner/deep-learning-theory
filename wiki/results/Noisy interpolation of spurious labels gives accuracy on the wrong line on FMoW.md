---
type: result
summary: On the FMoW-CS dataset with a spurious region–label correlation and label noise of 0.5, models that interpolate the noisy labels have inversely correlated in- and out-of-distribution accuracy, while without noise they stay positive.
rigor: empirical
provenance: published
source: "[[sanyal2024accuracy]]"
locator: "Section 2.2 and Figure 4"
assumes: ["[[Corrupted labels by region pairing on FMoW-CS]]", "[[Randomized label flipping]]", "[[Fine-tuning (definition)]]"]
shows: ["[[Accuracy on the line]]"]
about: ["[[Distribution shift]]"]
models: []
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, regime]
review: draft
---

The FMoW-CS dataset is the satellite imagery of the Functional Map of the World benchmark with a spurious correlation of level 0.9 between the geographic region and the label, and with label noise of probability 0.5 added to the training labels; the out-of-distribution test set is the original WILDS test set for FMoW, and the in-distribution split is by a timestamp: images before that timestamp are in distribution, images after it out of distribution. Over more than 400 ImageNet-pretrained ResNet and DenseNet models fine-tuned on FMoW-CS with varied learning rates, weight decays and widths, the models that fully interpolate the noisy labels have in- and out-of-distribution accuracies that are inversely correlated, "accuracy on the wrong line" (Figure 4a), while the models that interpolate the noiseless data are positively correlated (Figure 4b). When the noisy data is not fully interpolated — by early stopping, stronger regularization or smaller widths — the two accuracies are still positively correlated, though to a lesser degree than in the noiseless setting (Figure 4c).

```quote
Consistent with previous experiments on Colored MNIST, Figure 4(a) shows that when the data comprises label noise and training accuracy is $100\%$, ID and OOD accuracy are inversely correlated. In the absence of label noise, Figure 4(b) shows that the two are positively correlated. [...] To highlight that noisy interpolation is indeed necessary to break the Accuracy-on-the-line phenomenon, we also plot the experiments for those training runs where the data is not fully interpolated in Figure 4(c). [...] Our results show that in this case, the ID and OOD accuracy are still positively correlated but to a lesser degree than the noiseless setting.
```

## Method

The FMoW-CS dataset is built from the FMoW satellite imagery by sampling labels according to a fixed region–label pairing with spurious correlation level 0.9 (90% of the training set follows the pairing, 10% does not), selecting five of the thirty labels, and flipping 0.5 of the training labels. The out-of-distribution test data is the original WILDS test set for FMoW, which splits the two by a timestamp: images before it are in distribution and images after it out of distribution. More than 400 models were trained by fine-tuning ImageNet-pretrained ResNet-18/34/50/101 and DenseNet121 on FMoW-CS with varied learning rates, weight decays and convolution widths, and each model's in- and out-of-distribution accuracy was plotted (Figure 4), split by whether the model fully interpolates the training data. The source reports the loss only in a conjecture of its own about the case it does not fully explain: minimizing the cross-entropy loss on noisy labels may contribute to the behaviour, and be strongest when the minimisation leads to interpolation. The learning rates and weight decays are varied but not named; the optimizer and the epochs are not reported.

## Remarks

- The [[Conjecture 1 of Miller et al - ERM models have the approximate correlation property on common shifts|conjecture]] is about models trained with empirical risk minimization on the respective training distribution, and Miller et al. write the restriction to models trained on in-distribution data as important because zero-shot ImageNet models follow a different trend. The source of this result reports its training runs as fine-tuned ImageNet-pretrained ResNet and DenseNet models on the deliberately corrupted FMoW-CS dataset, and makes no statement about the conjecture; whether this setting bears on it is a reading of the two sources, taken up in the [[Accuracy on the line]] article.
- The source reports the two ingredients separately. Spurious correlations without label noise are insufficient to enforce Accuracy-on-the-wrong-line (its Section 2.2), and FMoW without the spurious correlation shows almost zero correlation between the two accuracies (Figure 10, Appendix B). The note claims neither more nor less.
- The source does not state that this theory is the mechanism of the FMoW measurement. Its Theorem 1 is a general statement: for any disjointness pattern of signal and nuisance features and any oblivious shift distribution with independent subgaussian coordinates, a classifier satisfying the paper's conditions C1–C3 misclassifies a correctly classified point under the shift with a probability the theorem bounds from below, the bound growing with the classifier's nuisance sensitivity and nuisance density. Its Proposition 3, labelled informal by the source, is the separate example of how label-noise interpolation makes C1 hold: the minimum-norm interpolator on a linear model with one signal feature and standard-Gaussian nuisance features has nuisance sensitivity bounded below, with a probability the proposition states. The paper presents its synthetic simulations as corroborating the theory; the two statements are not one Gaussian setting.