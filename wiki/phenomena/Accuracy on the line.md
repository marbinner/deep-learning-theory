---
type: phenomenon
aliases: [ID-OOD linear trend, Linear trend between in-distribution and out-of-distribution accuracy]
summary: "Across many models the accuracy under a shifted distribution is close to a fixed function of the accuracy on the original one."
home: "[[Phenomena]]"
prerequisites: ["[[Distribution shift]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> For a wide range of models and distribution shifts, a model's accuracy on a shifted test set is close to a fixed function — a line in the probit-transformed accuracies — of its accuracy on the unshifted test set, even though the two differ by many percentage points.

**Accuracy on the line** is the empirical regularity that [[miller2021accuracy]] named and measured across architectures and shifts: plot the accuracy of many models on a shifted test set against their accuracy on the original one, transform both axes by the probit transform, and the points fall near a single straight line that is a property of the shift, not of any one model. The line is not the diagonal: the shifted accuracies sit well below the in-distribution ones, yet they are almost perfectly predictable from them, with $R^2$ of the fitted line from 0.536 to 0.997 on the testbeds of the source. It matters because, when the correlation property holds, it would turn out-of-distribution performance from in-distribution performance: model selection on the original test set would rank models the way the shifted test set does, and a claimed robustness gain would have to lift a model above the line, not merely move it along it — the source draws these implications conditionally, and more research is needed to understand their extent (its Section 9.1). The regularity was first seen on dataset reproductions — [[New test sets from the same source cost CIFAR-10 and ImageNet classifiers accuracy| Recht et al. found it on new CIFAR-10 and ImageNet test sets]] — and the source extends it to shifts between benchmarks, synthetic corruptions, satellite and wildlife imagery, and a pose-estimation task, and to classical methods as well as deep networks.

## The phenomenon

The source's testbed assembled "more than 3,000 trained models" from logistic regression, nearest neighbours, random forests and kernel machines to convolutional networks, vision transformers and self-supervised models: Table 2 counts 1,895 models trained on CIFAR-10, 592 on FMoW-WILDS, 461 on Camelyon17-WILDS and 197 on iWildCam-WILDS, about 3,000 in all, and each model was evaluated on the original test set and on a range of shifted ones, with about 100,000 evaluations in all. Across dataset reproductions (CIFAR-10.1, CIFAR-10.2, ImageNet-V2), shifts between benchmarks with the same labels (CINIC-10, STL-10), synthetic corruptions (the fog and brightness shifts of CIFAR-10-C, perturbed lighting and texture on YCB-Objects) and shifts in the wild (FMoW-WILDS across years and regions, iWildCam-WILDS across camera traps), the probit-transformed accuracies lie near one line, with $R^2$ from 0.881 to 0.997.

![[Across many models the probit accuracy on a shifted test set lies on a line]]

The trend is invariant to how the models were trained. Changing model size, regularization or optimization algorithm, stopping at any epoch, or training on a random subset of the training data from 1% to 80% of its size moves a model along the same line rather than off it ($R^2 = 0.99$ in each case).

![[The linear trend of shifted accuracy is invariant to hyperparameters training duration and training set size]]

The source collects the key observations in its Section 6: the trend holds across model families, architectures, hyperparameters and training duration; it is more precise after a probit or logit scaling of both axes; changing the amount of in-distribution training data does not affect it, while pretraining on a different distribution can — but does not always — yield a different one; and some shifts show it only for subsets of models or not at all.

## The smallest model that shows it

A simple model in which the trend can be proved is a binary Gaussian classification task (Section 7.1). The label is uniform on $\{-1, 1\}$ and the input is an isotropic Gaussian whose mean is the label times a fixed signal, [[Balanced Gaussian binary classification with isotropic class noise]]; the shift rescales the noise by $\gamma$ and moves the signal by a random direction of length $\beta$, [[Mean shift with rescaled isotropic noise]]. For any linear classifier fitted from training data alone, so that it is independent of the shift direction, the probit-transformed accuracy on the shifted distribution lies within $\frac{\beta}{\gamma\sigma}\sqrt{2\log(2/\delta)/d}$ of $\frac{\alpha}{\gamma}$ times the probit-transformed accuracy on the original one, with probability at least $1 - \delta$ over the shift.

![[Under a mean shift with rescaled noise the probit accuracy of a linear classifier lies on a line]]

The deviation from the line is of order $d^{-1/2}$ and vanishes in high dimension, and the bound holds at once for every classifier that depends only on the training data: the probability is over the shift alone, and no property of the fitting rule enters. This is the model's version of the empirical fact that one line fits models trained with different losses and regularizations. In the source's simulation of the setting ($d = 10^5$, $\alpha = 0.7$, $\beta = 0.5$, $\gamma = 1$), logistic and ridge regression agree with the predicted line, and nearest neighbours and random forests follow the same probit trend although the theorem does not cover them (its main text and Appendix E.3; the caption of its Figure 6 writes "random features" where the main text and the appendix write "random forests").

> [!notation]
> - $\alpha$, $\beta$, $\gamma$ — the factors of the shift of [[Mean shift with rescaled isotropic noise]]: $\alpha$ scales the signal along its original direction, $\beta$ is the length of the random part, and $\gamma$ scales the noise. The [[Correlation property]] note uses $\alpha$ and $\gamma$ for its own quantities; where this page states the bound, these are the shift's.

## Explanations

The Gaussian model explains when a trend appears and, by its failures, when it does not.

- **A shift that rescales the signal and the noise gives a line.** The deterministic part of the shift, the factor $\alpha/\gamma$, sets the slope of the trend, and the random part contributes only a deviation that concentrates as the dimension grows. The model explains the trend for every classifier fitted independently of the shift at once, which is why one line fits whole families of models.
- **A shift that changes the covariance in direction breaks the line.** With a non-scalar signal covariance, additive isotropic noise breaks the trend, while a shift that scales a non-scalar covariance by a scalar keeps it. The source tests this on CIFAR-10: isotropic Gaussian corruption gives a weak correlation ($R^2 = 0.44$) and corruption with the covariance of the data gives a much better one ($R^2 = 0.93$), for the same models.

![[Isotropic Gaussian corruption of CIFAR-10 breaks the line but covariance-matched noise keeps it]]

- **A model that knows the shift leaves the line.** An adversary who chooses the shift direction with knowledge of the tested models makes the relation between the two accuracies highly non-linear, and a model pretrained on data that carries information about the shift can sit above the line of the from-scratch models. On iWildCam-WILDS, ImageNet-pretrained models follow a different trend from the from-scratch ones, and fine-tuning changes the trend there but not on CIFAR-10 reproductions or FMoW-WILDS; zero-shot prediction on CIFAR-10 follows a trend closer to, but below, the diagonal.

![[Fine-tuning keeps the line on some shifts and changes it on others]]

The source states the trend as a property of a pair of distributions and a family of models — the [[Correlation property]] — and conjectures that empirical risk minimizers satisfy an approximate version of it on common shifts.

![[Conjecture 1 of Miller et al - ERM models have the approximate correlation property on common shifts]]

The conjecture is open: the source's experiments "give evidence for these conjectures, but are not ultimate proof", and neither of the two later results below names the conjecture or claims to prove or refute it. Two later results bear on it, on this reading of them, from different sides. [[mania2021linear]] give a sufficient condition for the trend to occur at all: when a set of models is ordered on the original distribution and the two distributions are close on the correctness events of model triples, the accuracies under the shifted distribution lie near a line. They measure that condition on the 66 ImageNet models of Recht et al., where the dominance probabilities are below $0.09$, and their empirical evaluation suggests ImageNet and ImageNetV2 are $(0.31, 0.38, 0.005, 0.008)$-close — one of the shifts the conjecture names. The condition is a sufficient condition on a given set of models, not a proof about empirical risk minimizers, and the source states no connection to the conjecture.

![[An ordered set of models under a close shift has approximately collinear accuracies]]

The other result reports a setting in which the trend does not hold: on the FMoW-CS dataset, built with a spurious region–label correlation and label noise of $0.5$, models that interpolate the noisy labels have inversely correlated in- and out-of-distribution accuracy, "accuracy on the wrong line". The conjecture concerns models trained with empirical risk minimization on the respective training distribution, and Miller et al. stress the restriction to models trained on in-distribution data; the FMoW models here are fine-tuned from ImageNet checkpoints on deliberately corrupted labels. The source makes no statement about the conjecture, and this article reads the result as a setting the conjecture does not cover.

![[Noisy interpolation of spurious labels gives accuracy on the wrong line on FMoW]]

## How robust is it?

The trend is robust across the testbeds of the source and fragile across others.

- **It holds** on dataset reproductions, shifts between benchmarks, the fog and brightness corruptions of CIFAR-10-C, the YCB-Objects pose task, FMoW-WILDS and iWildCam-WILDS — where the ImageNet-pretrained models follow a separate trend line, $R^2 = 0.881$, from the from-scratch models, $R^2 = 0.536$ — with $R^2$ from 0.536 to 0.997 across the testbeds, and it is invariant to hyperparameters, training duration and training-set size.
- **It fails** on Camelyon17-WILDS, where models with 95% in-distribution accuracy have out-of-distribution accuracies from about 50% to 95%, and the variation persists after averaging over ten independent training runs.

![[On Camelyon17-WILDS the accuracy on unseen hospitals does not follow the line]]

- **It changes** with pretraining: fine-tuned and zero-shot models follow different trends on some shifts (above), and the weight decay used for fine-tuning seems to affect the trend of the fine-tuned models on iWildCam-WILDS.
- **It is not a law of distribution shift.** The source is explicit that the trends are a property of particular shift–model pairs: some corruptions of CIFAR-10-C show it and others do not, and the domain-adaptation bounds it contrasts with permit any accuracy pair within a wide band, while the observed trend is precise and away from the diagonal.

## What is not understood

- **Which shifts have the property.** The source leaves open which pairs of distributions have the correlation property for empirical risk minimization (its Question 1), and what distinguishes the shifts that show a trend — CIFAR-10.2, CINIC-10, the fog shift — from those that do not — isotropic Gaussian noise, Camelyon17-WILDS. It suggests characterizing shifts by their generation process and leaves this to future work.
- **Which models satisfy it.** For a given shift, which models lie on the line is open (its Question 2). Nearest neighbours follow the trend on several shifts, and robustness interventions do not improve over empirical risk minimization baselines on ImageNet-V2, ObjectNet and FMoW-WILDS, but a model that interpolates between a model on the trend and a random classifier lies above it; no non-contrived violation is known.
- **Why the line is where it is.** The Gaussian model gives the slope $\alpha/\gamma$ of the trend in its setting, but nothing connects $\alpha$ and $\gamma$ to a real shift, and the deviation bound is proved only for linear classifiers on Gaussian inputs. The source's own summary: its theory "sheds some light on when to expect linear trends and what leads to departures", but a theory that would precisely explain the difference between the shifts that show a trend and those that do not is left to future work.
- **What the trend implies for robustness.** If the correlation property holds, selecting the best model under the shift reduces to selecting it on the in-distribution test set, and a robustness claim must lift a model above the line; the source draws these implications conditionally, and more research is needed to understand their extent.